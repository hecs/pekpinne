//! `pekpinne install` puts a downloaded binary where the desktop finds it,
//! and `pekpinne uninstall` removes it again.

use std::io;
use std::path::{Path, PathBuf};

const DESKTOP_ENTRY: &str = include_str!("../resources/pekpinne.desktop");
const ICON: &[u8] = include_bytes!("../resources/pekpinne.svg");

/// Copies the running binary to `~/.local/bin` and adds the launcher entry
/// and icon. Returns the lines to tell the user.
pub fn install() -> io::Result<Vec<String>> {
    let (bin, data) = folders()?;

    let installed = install_into(&std::env::current_exe()?, &bin, &data)?;
    let mut lines = vec![format!("Installed {}", installed.display())];
    lines.push("Pekpinne is now in your app launcher.".to_string());
    let on_path = std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir == bin));
    if !on_path {
        lines.push(format!(
            "{} is not on your PATH, so use the full path in a terminal or shortcut.",
            bin.display()
        ));
    }
    Ok(lines)
}

/// Removes what [`install`] added. Settings are kept.
pub fn uninstall() -> io::Result<Vec<String>> {
    let (bin, data) = folders()?;
    let mut lines: Vec<String> = uninstall_from(&bin, &data)?
        .iter()
        .map(|path| format!("Removed {}", path.display()))
        .collect();
    if lines.is_empty() {
        lines.push("Pekpinne is not installed.".to_string());
    } else {
        lines.push("Your settings in ~/.config/pekpinne were kept.".to_string());
    }
    Ok(lines)
}

/// `~/.local/bin` and the user's data folder.
fn folders() -> io::Result<(PathBuf, PathBuf)> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("HOME is not set"))?;
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"));
    Ok((home.join(".local/bin"), data))
}

/// The files an install consists of.
fn installed_files(bin: &Path, data: &Path) -> [PathBuf; 3] {
    [
        bin.join("pekpinne"),
        data.join("applications/pekpinne.desktop"),
        data.join("icons/hicolor/scalable/apps/pekpinne.svg"),
    ]
}

/// Returns the files that were there and are now removed.
fn uninstall_from(bin: &Path, data: &Path) -> io::Result<Vec<PathBuf>> {
    let mut removed = Vec::new();
    for path in installed_files(bin, data) {
        match std::fs::remove_file(&path) {
            Ok(()) => removed.push(path),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(removed)
}

fn install_into(exe: &Path, bin: &Path, data: &Path) -> io::Result<PathBuf> {
    let [target, entry_path, icon_path] = installed_files(bin, data);
    if exe != target {
        std::fs::create_dir_all(bin)?;
        // Copy beside the target and rename, which also works while an older
        // copy is running.
        let fresh = bin.join("pekpinne.new");
        std::fs::copy(exe, &fresh)?;
        std::fs::rename(&fresh, &target)?;
    }

    for path in [&entry_path, &icon_path] {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
    }
    // The launcher may not have ~/.local/bin on its PATH, so name the file.
    let entry = DESKTOP_ENTRY.replace("Exec=pekpinne", &format!("Exec={}", target.display()));
    std::fs::write(entry_path, entry)?;
    std::fs::write(icon_path, ICON)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_the_binary_the_launcher_entry_and_the_icon() {
        let root = std::env::temp_dir().join(format!("pekpinne-test-{}", std::process::id()));
        let (bin, data) = (root.join("bin"), root.join("share"));
        std::fs::create_dir_all(&root).unwrap();
        let exe = root.join("download");
        std::fs::write(&exe, b"binary").unwrap();

        let target = install_into(&exe, &bin, &data).unwrap();
        // Installing again, from the installed copy, changes nothing.
        install_into(&target, &bin, &data).unwrap();

        assert_eq!(std::fs::read(&target).unwrap(), b"binary");
        let entry = std::fs::read_to_string(data.join("applications/pekpinne.desktop")).unwrap();
        assert!(entry.contains(&format!("Exec={}\n", target.display())));
        assert!(
            data.join("icons/hicolor/scalable/apps/pekpinne.svg")
                .exists()
        );

        assert_eq!(uninstall_from(&bin, &data).unwrap().len(), 3);
        assert!(!target.exists());
        assert!(uninstall_from(&bin, &data).unwrap().is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
