// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The installer's flow with nothing graphical in it: the screens, the kind of
//! install (new, update...) and the command line. The window only draws it.

use std::cmp::Ordering;
use std::path::PathBuf;

/// What this run does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Install,
    Uninstall,
}

/// The screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    /// Welcome (install) or confirmation (uninstall).
    Welcome,
    Options,
    Progress,
    Done,
    Error,
}

impl Step {
    pub const ALL: [Step; 5] = [
        Step::Welcome,
        Step::Options,
        Step::Progress,
        Step::Done,
        Step::Error,
    ];

    /// The name `--step` takes (development: opens a screen directly).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::Options => "options",
            Self::Progress => "progress",
            Self::Done => "done",
            Self::Error => "error",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    /// The side rail's step this screen lights. An error stays on the step
    /// that failed; there are no options to uninstall.
    pub const fn rail_index(self, mode: Mode) -> usize {
        match (mode, self) {
            (_, Self::Welcome) => 0,
            (Mode::Install, Self::Options) => 1,
            (Mode::Install, Self::Progress | Self::Error) => 2,
            (Mode::Install, Self::Done) => 3,
            (Mode::Uninstall, Self::Options) => 0,
            (Mode::Uninstall, Self::Progress | Self::Error) => 1,
            (Mode::Uninstall, Self::Done) => 2,
        }
    }
}

/// How many steps the rail has.
pub const fn rail_len(mode: Mode) -> usize {
    match mode {
        Mode::Install => 4,
        Mode::Uninstall => 3,
    }
}

/// A version, as far as ordering goes: `1.2.3`, `1.2.3-beta.2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    numbers: [u64; 3],
    /// What follows the dash: a version with one is before the plain one.
    pre: Option<String>,
}

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().trim_start_matches(['v', 'V']);
        // Build metadata (`+7`) does not count.
        let text = text.split('+').next()?;
        let (core, pre) = match text.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (text, None),
        };
        let mut numbers = [0u64; 3];
        let mut parts = core.split('.');
        for n in &mut numbers {
            *n = parts.next()?.parse().ok()?;
        }
        if parts.next().is_some() || pre.as_deref() == Some("") {
            return None;
        }
        Some(Self { numbers, pre })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers
            .cmp(&other.numbers)
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => pre_order(a, b),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `alpha.3` against `beta.1`, `beta.2` against `beta.10`: part by part, the
/// numbers as numbers.
fn pre_order(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.split('.'), b.split('.'));
    loop {
        match (a.next(), b.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let o = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    _ => x.cmp(y),
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
        }
    }
}

/// What the install is, given what is already on the PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Fresh,
    Update,
    Reinstall,
    Downgrade,
}

impl Kind {
    /// `installed`: the version found; `bundled`: the installer's. A version
    /// that cannot be read counts as a fresh install: what is not understood
    /// is not compared.
    pub fn classify(installed: Option<&str>, bundled: &str) -> Self {
        let Some(installed) = installed else {
            return Self::Fresh;
        };
        match (Version::parse(installed), Version::parse(bundled)) {
            (Some(old), Some(new)) => match new.cmp(&old) {
                Ordering::Greater => Self::Update,
                Ordering::Equal => Self::Reinstall,
                Ordering::Less => Self::Downgrade,
            },
            _ => Self::Fresh,
        }
    }
}

/// How the installer shows itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    /// The window, with its questions.
    Full,
    /// `/P`: the window with its progress, no question.
    Passive,
    /// `/S`: no window.
    Silent,
}

/// The command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub mode: Mode,
    pub display: Display,
    /// A folder imposed (`--dir`, `/D=`).
    pub dir: Option<PathBuf>,
    /// A language imposed (`--lang fr`).
    pub lang: Option<String>,
    /// A screen to open (development).
    pub step: Option<Step>,
    /// Start Glint when the install is done (`/R`, what the updater sends).
    pub launch: bool,
    /// An update (`/UPDATE`): the settings stay as they are.
    pub update: bool,
    /// Uninstalling: the user's data goes too (`--purge`).
    pub purge: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            mode: Mode::Install,
            display: Display::Full,
            dir: None,
            lang: None,
            step: None,
            launch: false,
            update: false,
            purge: false,
        }
    }
}

impl Args {
    /// The arguments (without the program's name). The options exist as
    /// `--option` and, for those of Windows installers, as `/O`. The updater
    /// of Glint sends `/P /R /UPDATE`.
    pub fn parse<I>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut out = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            // `--name=value` and `/D=value`.
            let (flag, inline) = match arg.split_once('=') {
                Some((f, v)) => (f.to_ascii_lowercase(), Some(v.to_owned())),
                None => (arg.to_ascii_lowercase(), None),
            };
            let mut value = |name: &str| -> Result<String, String> {
                inline
                    .clone()
                    .or_else(|| args.next())
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| format!("{name} needs a value"))
            };
            match flag.as_str() {
                "--uninstall" | "/uninstall" | "--remove" => out.mode = Mode::Uninstall,
                "--silent" | "/s" | "/silent" | "--quiet" => out.display = Display::Silent,
                "--passive" | "/p" | "/passive" => {
                    // Silent wins over passive, whatever the order.
                    if out.display != Display::Silent {
                        out.display = Display::Passive;
                    }
                }
                "--launch" | "/r" => out.launch = true,
                "--update" | "/update" => out.update = true,
                "--purge" => out.purge = true,
                "--dir" | "/d" => out.dir = Some(PathBuf::from(value("--dir")?)),
                "--lang" => out.lang = Some(value("--lang")?),
                "--step" => {
                    let name = value("--step")?;
                    out.step = Some(
                        Step::from_name(&name)
                            .ok_or_else(|| format!("no such screen: \"{name}\""))?,
                    );
                }
                _ => return Err(format!("unknown argument: \"{arg}\"")),
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(list: &[&str]) -> Result<Args, String> {
        Args::parse(list.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn step_names_round_trip() {
        for step in Step::ALL {
            assert_eq!(Step::from_name(step.name()), Some(step));
        }
        assert_eq!(Step::from_name("nope"), None);
        assert_eq!(Step::from_name("Welcome"), None);
    }

    #[test]
    fn every_rail_index_exists() {
        for mode in [Mode::Install, Mode::Uninstall] {
            for step in Step::ALL {
                assert!(step.rail_index(mode) < rail_len(mode), "{mode:?} {step:?}");
            }
            assert_eq!(Step::Done.rail_index(mode), rail_len(mode) - 1);
        }
        assert_eq!(
            Step::Error.rail_index(Mode::Install),
            Step::Progress.rail_index(Mode::Install)
        );
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        let v = |s: &str| Version::parse(s).unwrap();
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("1.0.0-rc.1"));
        assert!(v("1.0.0-rc.1") > v("1.0.0-beta.9"));
        assert!(v("1.0.0-beta.10") > v("1.0.0-beta.2"));
        assert_eq!(v("v1.2.3+build7"), v("1.2.3"));
        assert!(Version::parse("1.2").is_none());
        assert!(Version::parse("1.2.3.4").is_none());
        assert!(Version::parse("x.y.z").is_none());
        assert!(Version::parse("1.2.3-").is_none());
    }

    #[test]
    fn classifies_what_is_already_installed() {
        assert_eq!(Kind::classify(None, "0.4.0"), Kind::Fresh);
        assert_eq!(Kind::classify(Some("0.3.9"), "0.4.0"), Kind::Update);
        assert_eq!(Kind::classify(Some("0.4.0"), "0.4.0"), Kind::Reinstall);
        assert_eq!(Kind::classify(Some("0.5.0"), "0.4.0"), Kind::Downgrade);
        assert_eq!(Kind::classify(Some("0.4.0-beta.2"), "0.4.0"), Kind::Update);
        assert_eq!(
            Kind::classify(Some("0.4.0"), "0.4.0-beta.2"),
            Kind::Downgrade
        );
        assert_eq!(Kind::classify(Some("what"), "0.4.0"), Kind::Fresh);
        assert_eq!(Kind::classify(Some(""), "0.4.0"), Kind::Fresh);
    }

    #[test]
    fn no_arguments_is_a_normal_install() {
        assert_eq!(parse(&[]), Ok(Args::default()));
    }

    #[test]
    fn the_updater_arguments_are_understood() {
        // glint-update runs: setup /P /R /UPDATE
        let a = parse(&["/P", "/R", "/UPDATE"]).unwrap();
        assert_eq!(a.display, Display::Passive);
        assert!(a.launch && a.update);
    }

    #[test]
    fn silent_wins_over_passive_in_any_order() {
        assert_eq!(parse(&["/S"]).unwrap().display, Display::Silent);
        assert_eq!(parse(&["--silent", "/P"]).unwrap().display, Display::Silent);
        assert_eq!(parse(&["/P", "--silent"]).unwrap().display, Display::Silent);
    }

    #[test]
    fn reads_modes_and_values() {
        assert_eq!(parse(&["--uninstall"]).unwrap().mode, Mode::Uninstall);
        assert!(!parse(&["--uninstall"]).unwrap().purge);
        assert!(parse(&["--uninstall", "--purge"]).unwrap().purge);
        assert_eq!(
            parse(&["--dir", r"D:\Apps\Glint"]).unwrap().dir,
            Some(PathBuf::from(r"D:\Apps\Glint"))
        );
        assert_eq!(
            parse(&[r"/D=E:\x y"]).unwrap().dir,
            Some(PathBuf::from(r"E:\x y"))
        );
        assert_eq!(parse(&["--lang=fr"]).unwrap().lang.as_deref(), Some("fr"));
        assert_eq!(
            parse(&["--step", "options"]).unwrap().step,
            Some(Step::Options)
        );
        assert_eq!(parse(&["--SILENT"]).unwrap().display, Display::Silent);
        assert_eq!(
            parse(&["--DIR=C:\\Mixed\\Case"]).unwrap().dir,
            Some(PathBuf::from("C:\\Mixed\\Case"))
        );
    }

    #[test]
    fn bad_input_is_refused_not_guessed() {
        assert!(parse(&["--dir"]).unwrap_err().contains("--dir"));
        assert!(parse(&["--dir="]).is_err());
        assert!(
            parse(&["--step", "nowhere"])
                .unwrap_err()
                .contains("nowhere")
        );
        assert!(parse(&["--whatever"]).unwrap_err().contains("--whatever"));
        assert!(parse(&["file.txt"]).is_err());
    }
}
