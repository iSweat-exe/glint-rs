// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Finding an app by its exe, for its icon.

use crate::installed::INSTALLED;

/// Where the app with this exe (lowercase file name) is, as in `App::path`.
pub fn path_of(exe: &str) -> Option<String> {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    // Apps Start does not list by this exe.
    let known = match exe {
        "claude.exe" => return Some(r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude".into()),
        "codex.exe" => return Some(r"shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App".into()),
        "openconsole.exe" => {
            return Some(r"shell:AppsFolder\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into());
        }
        "explorer.exe" | "regedit.exe" | "notepad.exe" => format!(r"{}\{exe}", env("WINDIR")),
        "taskmgr.exe" => format!(r"{}\System32\{exe}", env("WINDIR")),
        "glint.exe" => format!(r"{}\Glint\{exe}", env("LOCALAPPDATA")),
        "wallpaper64.exe" => format!(
            r"{}\Steam\steamapps\common\wallpaper_engine\{exe}",
            env("ProgramFiles(x86)")
        ),
        _ => String::new(),
    };
    if std::path::Path::new(&known).is_file() {
        return Some(known);
    }
    INSTALLED
        .get()?
        .iter()
        .find(|a| a.matches.iter().any(|m| m == exe))
        .map(|a| a.path.clone())
}
