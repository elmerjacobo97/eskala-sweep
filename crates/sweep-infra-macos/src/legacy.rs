use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Folders this tool used while it was called `cmac`: the old one, the new one and the files to carry over.
const FOLDERS: &[(&str, &str, &[&str])] = &[
    (".config/cmac", ".config/sweep", &["ignore", "config.toml"]),
    ("Library/Application Support/cmac", "Library/Application Support/sweep", &["history.jsonl"]),
];

/// Copies the settings and history of `cmac` the first time `sweep` runs, and returns the
/// new folders. The originals stay. A folder that already exists is never touched.
///
/// An unreadable file is an error: going on without the ignore list could remove a path
/// the user protected.
pub fn adopt_cmac_data(home: &Path) -> io::Result<Vec<PathBuf>> {
    let mut adopted = Vec::new();
    for (old, new, files) in FOLDERS {
        let (old, new) = (home.join(old), home.join(new));
        if fs::symlink_metadata(&new).is_ok() {
            continue;
        }
        let present: Vec<_> = files.iter().filter(|f| fs::symlink_metadata(old.join(f)).is_ok()).collect();
        if present.is_empty() {
            continue;
        }
        // Filled aside and renamed at the end, so a failed copy is retried on the next run.
        let staging = new.with_extension(format!("tmp.{}", std::process::id()));
        let filled = fs::create_dir_all(&staging)
            .and_then(|()| present.iter().try_for_each(|f| fs::copy(old.join(f), staging.join(f)).map(|_| ())))
            .and_then(|()| fs::rename(&staging, &new));
        if let Err(e) = filled {
            let _ = fs::remove_dir_all(&staging);
            return Err(e);
        }
        adopted.push(new);
    }
    Ok(adopted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: PathBuf, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn copies_once_and_keeps_the_originals() {
        let home = tempfile::tempdir().unwrap();
        let at = |p: &str| home.path().join(p);
        assert!(adopt_cmac_data(home.path()).unwrap().is_empty());

        write(at(".config/cmac/ignore"), "~/keep\n");
        write(at("Library/Application Support/cmac/history.jsonl"), "{}\n");
        assert_eq!(adopt_cmac_data(home.path()).unwrap().len(), 2);
        assert_eq!(fs::read_to_string(at(".config/sweep/ignore")).unwrap(), "~/keep\n");
        assert_eq!(fs::read_to_string(at("Library/Application Support/sweep/history.jsonl")).unwrap(), "{}\n");
        assert!(at(".config/cmac/ignore").exists());
        assert!(!at(".config/sweep/config.toml").exists());

        write(at(".config/sweep/ignore"), "~/newer\n");
        assert!(adopt_cmac_data(home.path()).unwrap().is_empty());
        assert_eq!(fs::read_to_string(at(".config/sweep/ignore")).unwrap(), "~/newer\n");
    }

    #[test]
    fn an_unreadable_file_is_an_error_and_leaves_nothing_behind() {
        let home = tempfile::tempdir().unwrap();
        let old = home.path().join(".config/cmac");
        fs::create_dir_all(&old).unwrap();
        std::os::unix::fs::symlink(home.path().join("gone"), old.join("ignore")).unwrap();
        assert!(adopt_cmac_data(home.path()).is_err());
        assert_eq!(fs::read_dir(home.path().join(".config")).unwrap().count(), 1);
    }
}
