// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What installing and uninstalling do to the PC: files, shortcuts, the
//! registry. Nothing here draws; the window and the silent mode both call it.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use glint_i18n::pick;
use glint_platform::shortcut::{self, Folder};
use glint_platform::{process, registry};

use crate::paths::{APP_EXE, ICON, RUN_KEY, RUN_NAME, SHORTCUT, UNINSTALL_KEY, UNINSTALLER};
use crate::payload::Payload;

/// The list of what was installed, in the install folder: the uninstaller
/// removes those files and no other.
const MANIFEST: &str = "files.txt";
/// `CREATE_NO_WINDOW`.
const NO_WINDOW: u32 = 0x0800_0000;

/// What the user chose.
#[derive(Debug, Clone)]
pub struct Options {
    pub dir: PathBuf,
    pub desktop: bool,
    pub start_menu: bool,
    /// Launch at startup; `None` leaves what the PC has (an update).
    pub startup: Option<bool>,
    /// Start Glint when done.
    pub launch: bool,
}

impl Options {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            desktop: true,
            start_menu: true,
            startup: Some(false),
            launch: true,
        }
    }
}

/// Where the install is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Closing,
    Copying,
    Integrating,
    Removing,
}

/// How far it is: `done` bytes of `total` while copying.
#[derive(Debug, Clone, Copy)]
pub struct Progress {
    pub stage: Stage,
    pub done: u64,
    pub total: u64,
}

impl Progress {
    pub fn fraction(&self) -> f32 {
        match self.stage {
            Stage::Closing => 0.02,
            Stage::Copying => 0.05 + 0.85 * ratio(self.done, self.total),
            Stage::Integrating => 0.94,
            Stage::Removing => ratio(self.done, self.total),
        }
    }
}

fn ratio(done: u64, total: u64) -> f32 {
    if total == 0 {
        1.0
    } else {
        (done as f32 / total as f32).clamp(0.0, 1.0)
    }
}

/// What Windows knows of an install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub version: String,
    pub dir: PathBuf,
}

/// The install Windows lists, if any.
pub fn installed() -> Option<Installed> {
    // Some installers write the folder between quotes.
    let dir = registry::string(UNINSTALL_KEY, "InstallLocation")?;
    let dir = dir.trim().trim_matches('"').trim().to_string();
    let version = registry::string(UNINSTALL_KEY, "DisplayVersion").unwrap_or_default();
    (!dir.is_empty()).then(|| Installed {
        version,
        dir: PathBuf::from(dir),
    })
}

/// Puts the desktop back and ends Glint: killed while it keeps the taskbar
/// hidden, it would leave it so. `--restore-taskbar` puts it back from the
/// marker and exits at once.
pub fn stop_glint(dir: &Path) {
    let exe = dir.join(APP_EXE);
    if exe.is_file() {
        let _ = Command::new(&exe)
            .arg("--restore-taskbar")
            .no_window()
            .status();
    }
    process::terminate_named(APP_EXE);
    // The exe may stay locked a moment after the process is gone.
    for _ in 0..20 {
        if !process::is_running(APP_EXE) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// `Command` without a console flash on Windows.
trait Quiet {
    fn no_window(&mut self) -> &mut Self;
}

impl Quiet for Command {
    fn no_window(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(NO_WINDOW)
    }
}

/// A file written whole or not at all: next to its place, then renamed.
fn write_file(
    from: &mut impl Read,
    to: &Path,
    done: &mut u64,
    report: &mut dyn FnMut(u64),
) -> io::Result<()> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    let part = to.with_extension("part");
    let mut out = File::create(&part)?;
    let mut buf = vec![0u8; 128 * 1024];
    loop {
        let n = from.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        *done += n as u64;
        report(*done);
    }
    out.flush()?;
    drop(out);
    // The same file already there is left alone: an update that does not
    // change a DLL does not touch it.
    if same_content(&part, to) {
        let _ = fs::remove_file(&part);
        return Ok(());
    }
    let dll = to
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dll"));
    // An antivirus may hold the new file for a moment.
    let mut last = None;
    for _ in 0..30 {
        if dll && to.exists() {
            move_aside(to);
        }
        match fs::rename(&part, to) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = Some(e);
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    let _ = fs::remove_file(&part);
    Err(last.unwrap_or_else(|| io::Error::other("rename")))
}

fn same_content(a: &Path, b: &Path) -> bool {
    let size = |p: &Path| fs::metadata(p).map(|m| m.len()).ok();
    size(a).is_some()
        && size(a) == size(b)
        && matches!((fs::read(a), fs::read(b)), (Ok(x), Ok(y)) if x == y)
}

/// A DLL other programs still have loaded cannot be replaced nor removed, but
/// it can be renamed: out of the way, under a name no earlier one still holds
/// (programs may keep the one of the update before).
fn move_aside(file: &Path) {
    sweep_aside(file);
    for n in 0..100 {
        let old = file.with_extension(format!("{n}.old"));
        if !old.exists() && fs::rename(file, &old).is_ok() {
            return;
        }
    }
}

/// Removes the copies of `file` moved aside before that are let go by now.
fn sweep_aside(file: &Path) {
    let (Some(dir), Some(stem)) = (file.parent(), file.file_stem()) else {
        return;
    };
    let stem = format!("{}.", stem.to_string_lossy());
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&stem) && name.ends_with(".old") {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Writes the payload's files into `dir`; the list of what was written goes
/// next to them. Returns the paths, relative.
pub fn extract(
    payload: &Payload,
    dir: &Path,
    report: &mut dyn FnMut(Progress),
) -> Result<Vec<PathBuf>, String> {
    let total = payload.unpacked_size();
    let mut archive = payload.archive().map_err(|e| e.to_string())?;
    let mut done = 0u64;
    let mut written = Vec::new();
    for entry in payload.entries() {
        let target = dir.join(&entry.path);
        if entry.is_dir {
            fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            continue;
        }
        let mut file = archive.by_index(entry.index).map_err(|e| e.to_string())?;
        let base = done;
        let mut at = base;
        write_file(&mut file, &target, &mut at, &mut |n| {
            report(Progress {
                stage: Stage::Copying,
                done: n,
                total,
            });
        })
        .map_err(|e| held(&target, &e))?;
        done = at;
        written.push(entry.path.clone());
    }
    Ok(written)
}

/// Why `file` could not be written, and what to do when something holds it.
fn held(file: &Path, e: &io::Error) -> String {
    let mut text = format!("{}: {e}", file.display());
    if e.kind() == io::ErrorKind::PermissionDenied {
        text.push('\n');
        text.push_str(pick(
            "Another program is using this file. Restart your PC, then try again.",
            "Un autre programme utilise ce fichier. Redémarrez votre PC, puis réessayez.",
        ));
    }
    text
}

/// The installer's own file, without its payload, as the uninstaller.
fn copy_uninstaller(payload: &Payload, dir: &Path) -> io::Result<()> {
    let mut from = File::open(payload.file())?.take(payload.lean_len());
    let mut done = 0;
    write_file(&mut from, &dir.join(UNINSTALLER), &mut done, &mut |_| {})
}

fn write_manifest(dir: &Path, files: &[PathBuf]) -> io::Result<()> {
    let mut text = String::new();
    for f in files
        .iter()
        .map(|f| f.display().to_string())
        .chain([UNINSTALLER.to_string(), MANIFEST.to_string()])
    {
        text.push_str(&f);
        text.push('\n');
    }
    fs::write(dir.join(MANIFEST), text)
}

fn link(folder: Folder) -> Option<PathBuf> {
    shortcut::folder(folder).map(|d| d.join(SHORTCUT))
}

fn register(dir: &Path, version: &str, size_kb: u32) -> Result<(), String> {
    let exe = dir.join(APP_EXE);
    let uninstaller = dir.join(UNINSTALLER);
    let icon = if dir.join(ICON).is_file() {
        dir.join(ICON)
    } else {
        exe.clone()
    };
    let strings = [
        ("DisplayName", "Glint".to_string()),
        ("DisplayVersion", version.to_string()),
        ("Publisher", "Glint".to_string()),
        ("DisplayIcon", icon.display().to_string()),
        ("InstallLocation", dir.display().to_string()),
        (
            "UninstallString",
            format!("\"{}\" --uninstall", uninstaller.display()),
        ),
        (
            "QuietUninstallString",
            format!("\"{}\" --uninstall --silent", uninstaller.display()),
        ),
    ];
    for (name, value) in strings {
        registry::set_string(UNINSTALL_KEY, name, &value)?;
    }
    registry::set_dword(UNINSTALL_KEY, "NoModify", 1)?;
    registry::set_dword(UNINSTALL_KEY, "NoRepair", 1)?;
    registry::set_dword(UNINSTALL_KEY, "EstimatedSize", size_kb)?;
    Ok(())
}

/// Installs. `payload` is `None` in demonstration mode: the steps are played
/// and nothing is written.
pub fn install(
    payload: Option<&Payload>,
    version: &str,
    opts: &Options,
    report: &mut dyn FnMut(Progress),
) -> Result<(), String> {
    let stage = |stage| Progress {
        stage,
        done: 0,
        total: 1,
    };
    report(stage(Stage::Closing));
    let Some(payload) = payload else {
        return demo(report);
    };
    if !payload.is_intact().map_err(|e| e.to_string())? {
        return Err("the installer is damaged: download it again".into());
    }
    stop_glint(&opts.dir);
    fs::create_dir_all(&opts.dir).map_err(|e| format!("{}: {e}", opts.dir.display()))?;
    let files = extract(payload, &opts.dir, report)?;
    report(stage(Stage::Integrating));
    copy_uninstaller(payload, &opts.dir).map_err(|e| format!("{UNINSTALLER}: {e}"))?;
    write_manifest(&opts.dir, &files).map_err(|e| format!("{MANIFEST}: {e}"))?;
    let size_kb = u32::try_from(payload.unpacked_size() / 1024).unwrap_or(u32::MAX);
    register(&opts.dir, version, size_kb)?;
    integrate(opts);
    Ok(())
}

/// The shortcuts and the launch at startup, as chosen. A shortcut that cannot
/// be written is a pity, not a failed install.
fn integrate(opts: &Options) {
    let exe = opts.dir.join(APP_EXE);
    let icon = if opts.dir.join(ICON).is_file() {
        opts.dir.join(ICON)
    } else {
        exe.clone()
    };
    for (folder, wanted) in [
        (Folder::Desktop, opts.desktop),
        (Folder::Programs, opts.start_menu),
    ] {
        let Some(path) = link(folder) else { continue };
        if wanted {
            let _ = shortcut::create(&path, &exe, &icon, "Glint");
        } else {
            let _ = fs::remove_file(&path);
        }
    }
    match opts.startup {
        Some(true) => {
            let _ = registry::set_string(RUN_KEY, RUN_NAME, &format!("\"{}\"", exe.display()));
        }
        Some(false) => registry::delete(RUN_KEY, RUN_NAME),
        None => {}
    }
}

/// The steps, without touching the PC.
fn demo(report: &mut dyn FnMut(Progress)) -> Result<(), String> {
    for i in 0..=40u64 {
        report(Progress {
            stage: if i < 40 {
                Stage::Copying
            } else {
                Stage::Integrating
            },
            done: i,
            total: 40,
        });
        std::thread::sleep(Duration::from_millis(45));
    }
    Ok(())
}

/// Starts Glint from `dir`.
pub fn launch(dir: &Path) {
    let _ = Command::new(dir.join(APP_EXE)).current_dir(dir).spawn();
}

/// Removes what the manifest lists, the empty folders they leave, and the
/// folder if nothing else is in it: files the user put there stay.
pub fn remove_files(dir: &Path, keep: &str, report: &mut dyn FnMut(Progress)) -> Vec<PathBuf> {
    let list = fs::read_to_string(dir.join(MANIFEST)).unwrap_or_default();
    let mut names: Vec<&str> = list.lines().filter(|l| !l.trim().is_empty()).collect();
    if names.is_empty() {
        names = vec![APP_EXE, ICON, MANIFEST];
    }
    let total = names.len() as u64;
    let mut kept = Vec::new();
    for (i, name) in names.iter().enumerate() {
        // A line of the manifest never leaves the folder.
        let rel = Path::new(name);
        let safe = rel
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
        if !safe {
            continue;
        }
        report(Progress {
            stage: Stage::Removing,
            done: i as u64,
            total,
        });
        let path = dir.join(rel);
        if rel.as_os_str().eq_ignore_ascii_case(keep) {
            kept.push(path);
            continue;
        }
        let dll = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dll"));
        if dll {
            sweep_aside(&path);
        }
        if fs::remove_file(&path).is_err() && dll {
            move_aside(&path);
        }
        // Its folder, if it is empty now (not the install folder itself).
        let mut parent = path.parent();
        while let Some(p) = parent {
            if p == dir || fs::remove_dir(p).is_err() {
                break;
            }
            parent = p.parent();
        }
    }
    kept
}

/// Uninstalls. When it runs from the install folder (it does), its own file
/// is removed by a command that waits for it to end.
pub fn uninstall(dir: &Path, purge: bool, report: &mut dyn FnMut(Progress)) -> Result<(), String> {
    report(Progress {
        stage: Stage::Closing,
        done: 0,
        total: 1,
    });
    stop_glint(dir);
    let exe = dir.join(APP_EXE);
    if exe.is_file() {
        let _ = Command::new(&exe)
            .arg("--claude-uninstall")
            .no_window()
            .status();
    }
    for folder in [Folder::Desktop, Folder::Programs] {
        if let Some(path) = link(folder) {
            let _ = fs::remove_file(path);
        }
    }
    registry::delete(RUN_KEY, RUN_NAME);
    registry::delete_key(UNINSTALL_KEY);
    let me = std::env::current_exe().ok();
    let keep = me
        .as_ref()
        .filter(|m| m.parent().is_some_and(|p| p == dir))
        .and_then(|m| m.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let kept = remove_files(dir, &keep, report);
    if purge {
        for folder in purge_dirs() {
            let _ = fs::remove_dir_all(folder);
        }
    }
    if let Some(me) = kept.first() {
        forget_later(me, dir);
    } else {
        let _ = fs::remove_dir(dir);
    }
    Ok(())
}

/// What `--purge` removes: Glint's settings, and what it measured here.
fn purge_dirs() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    [
        var("APPDATA").map(|d| d.join("Glint")),
        var("LOCALAPPDATA").map(|d| d.join("Glint").join("data")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A running exe cannot delete itself: a command does, once it has ended.
fn forget_later(exe: &Path, dir: &Path) {
    let script = format!(
        "ping -n 3 127.0.0.1 >nul & del /f /q \"{}\" & rmdir \"{}\"",
        exe.display(),
        dir.display()
    );
    let _ = Command::new("cmd")
        .args(["/C", &script])
        .no_window()
        .spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glint-engine-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An installer carrying `files`.
    fn installer(dir: &Path, files: &[(&str, &[u8])]) -> Payload {
        let zip_path = dir.join("p.zip");
        let mut zip = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        for (name, bytes) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        let lean = dir.join("lean.exe");
        fs::write(&lean, b"MZ").unwrap();
        let out = dir.join("setup.exe");
        crate::payload::write_payload(&lean, &zip_path, &out).unwrap();
        Payload::from_file(&out).unwrap().unwrap()
    }

    #[test]
    fn files_are_extracted_with_their_folders() {
        let work = temp("extract");
        let p = installer(&work, &[("glint.exe", b"app"), ("data/a.txt", b"hello")]);
        let dir = work.join("out");
        let mut last = 0.0;
        let written = extract(&p, &dir, &mut |pr| last = pr.fraction()).unwrap();
        assert_eq!(fs::read(dir.join("glint.exe")).unwrap(), b"app");
        assert_eq!(fs::read(dir.join("data").join("a.txt")).unwrap(), b"hello");
        assert_eq!(written.len(), 2);
        assert!(last > 0.9, "{last}");
        // No half-written file stays.
        assert!(!dir.join("glint.part").exists());
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn an_old_file_is_replaced_whole() {
        let work = temp("replace");
        let p = installer(&work, &[("glint.exe", b"new")]);
        let dir = work.join("out");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("glint.exe"), b"old version, longer").unwrap();
        extract(&p, &dir, &mut |_| {}).unwrap();
        assert_eq!(fs::read(dir.join("glint.exe")).unwrap(), b"new");
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn uninstalling_removes_what_was_installed_and_nothing_else() {
        let work = temp("remove");
        let p = installer(&work, &[("glint.exe", b"app"), ("data/a.txt", b"x")]);
        let dir = work.join("out");
        let files = extract(&p, &dir, &mut |_| {}).unwrap();
        copy_uninstaller(&p, &dir).unwrap();
        write_manifest(&dir, &files).unwrap();
        // The user's own file in the same folder.
        fs::write(dir.join("mine.txt"), b"keep").unwrap();
        let kept = remove_files(&dir, UNINSTALLER, &mut |_| {});
        assert!(!dir.join("glint.exe").exists());
        assert!(!dir.join("data").exists(), "an emptied folder goes");
        assert!(!dir.join(MANIFEST).exists());
        assert!(dir.join("mine.txt").exists());
        assert_eq!(kept, vec![dir.join(UNINSTALLER)]);
        assert!(dir.join(UNINSTALLER).exists());
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn the_uninstaller_is_the_installer_without_its_payload() {
        let work = temp("lean");
        let p = installer(&work, &[("glint.exe", b"app")]);
        let dir = work.join("out");
        fs::create_dir_all(&dir).unwrap();
        copy_uninstaller(&p, &dir).unwrap();
        assert_eq!(fs::read(dir.join(UNINSTALLER)).unwrap(), b"MZ");
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn a_manifest_line_cannot_leave_the_folder() {
        let work = temp("escape");
        let dir = work.join("out");
        fs::create_dir_all(&dir).unwrap();
        let outside = work.join("outside.txt");
        fs::write(&outside, b"safe").unwrap();
        fs::write(dir.join(MANIFEST), "..\\outside.txt\nglint.exe\n").unwrap();
        fs::write(dir.join("glint.exe"), b"x").unwrap();
        remove_files(&dir, "", &mut |_| {});
        assert!(outside.exists());
        assert!(!dir.join("glint.exe").exists());
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn progress_runs_from_nothing_to_done() {
        let at = |stage, done, total| Progress { stage, done, total }.fraction();
        assert!(at(Stage::Closing, 0, 1) < at(Stage::Copying, 0, 10));
        assert!(at(Stage::Copying, 0, 10) < at(Stage::Copying, 5, 10));
        assert!(at(Stage::Copying, 10, 10) < at(Stage::Integrating, 0, 1));
        assert!(at(Stage::Integrating, 0, 1) < 1.0);
        assert_eq!(at(Stage::Copying, 5, 0), 0.05 + 0.85);
    }

    #[test]
    fn a_dll_held_by_other_programs_does_not_stop_an_update() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp("aside");
        let dll = dir.join("hook.dll");
        let write = |bytes: &[u8]| {
            write_file(&mut &bytes[..], &dll, &mut 0, &mut |_| {}).unwrap();
        };
        write(b"one");
        write(b"two");
        assert_eq!(fs::read(&dll).unwrap(), b"two");
        assert_eq!(fs::read(dir.join("hook.0.old")).unwrap(), b"one");
        // The same again: nothing moves.
        write(b"two");
        assert_eq!(fs::read(dir.join("hook.0.old")).unwrap(), b"one");
        // A program still holds the one before: it may be read, not replaced.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(dir.join("hook.0.old"))
            .unwrap();
        write(b"three");
        assert_eq!(fs::read(&dll).unwrap(), b"three");
        assert_eq!(fs::read(dir.join("hook.1.old")).unwrap(), b"two");
        drop(held);
        write(b"four");
        assert!(!dir.join("hook.1.old").exists());
        assert!(!dir.join("hook.part").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
