//! Puts Corvio or Corvio DJ in the Start menu, for this user only. No administrator rights
//! and no installer: the program is one file, so it copies itself.

use std::io::{Error, Result};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

/// Keeps a console window from flashing up.
const NO_WINDOW: u32 = 0x0800_0000;

pub fn shortcut(dj: bool) -> Option<PathBuf> {
    let menu = PathBuf::from(std::env::var_os("APPDATA")?);
    Some(
        menu.join("Microsoft/Windows/Start Menu/Programs")
            .join(format!("{}.lnk", crate::name(dj))),
    )
}

fn copy(dj: bool) -> Option<PathBuf> {
    let programs = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(
        programs
            .join("Programs/Corvio")
            .join(format!("{}.exe", crate::name(dj))),
    )
}

pub fn add(dj: bool) -> Result<()> {
    let missing = || Error::other("no user folder");
    let (link, to) = (
        shortcut(dj).ok_or_else(missing)?,
        copy(dj).ok_or_else(missing)?,
    );
    let from = std::env::current_exe()?;
    if !same(&from, &to) {
        std::fs::create_dir_all(to.parent().ok_or_else(missing)?)?;
        std::fs::copy(&from, &to)?;
    }
    // Paths go in as variables, so no character in them can be a command.
    let script = "$s = (New-Object -ComObject WScript.Shell).CreateShortcut($env:CORVIO_LINK); \
                  $s.TargetPath = $env:CORVIO_EXE; $s.Save()";
    let done = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("CORVIO_LINK", tidy(&link))
        .env("CORVIO_EXE", tidy(&to))
        .creation_flags(NO_WINDOW)
        .status()?;
    if done.success() && link.exists() {
        Ok(())
    } else {
        Err(Error::other("Windows did not make the shortcut"))
    }
}

/// Take the shortcut away, and the copy unless it is the one running.
pub fn remove(dj: bool) -> Result<()> {
    if let Some(link) = shortcut(dj) {
        std::fs::remove_file(link)?;
    }
    if let Some(to) = copy(dj).filter(|to| to.exists()) {
        if !std::env::current_exe().is_ok_and(|from| same(&from, &to)) {
            std::fs::remove_file(to)?;
        }
    }
    Ok(())
}

/// Where the other of the two programs is: beside this one, or in the Start
/// menu.
pub fn other(dj: bool) -> Option<PathBuf> {
    let here = std::env::current_exe().ok();
    let here = here.as_ref().and_then(|e| e.parent());
    let built = if dj { "corvio-dj.exe" } else { "corvio.exe" };
    let beside = [&format!("{}.exe", crate::name(dj)), built].map(|n| Some(here?.join(n)));
    let all = beside.into_iter().chain([copy(dj)]).flatten();
    all.into_iter().find(|p| p.is_file())
}

fn same(a: &std::path::Path, b: &std::path::Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

fn tidy(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('/', "\\")
}
