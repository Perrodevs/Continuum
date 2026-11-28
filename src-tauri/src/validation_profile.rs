use std::path::{Path, PathBuf};

pub const IDENTIFIER: &str = "dev.posho.continuum.voicevalidation";
pub const MARKER: &str = ".continuum-voice-validation";
pub const MEMORY_IDENTIFIER: &str = "dev.posho.continuum.memoryvalidation";
pub const PRESENCE_IDENTIFIER: &str = "dev.posho.continuum.presencevalidation";
pub const NATIVE_IDENTIFIER: &str = "dev.posho.continuum.nativevalidation";
pub const SETUP_IDENTIFIER: &str = "dev.posho.continuum.setupvalidation";
pub const FINAL_IDENTIFIER: &str = "dev.posho.continuum.finalvalidation";
const RELEASE_IDENTIFIER: &str = "dev.posho.continuum.releasevalidation";
const PRODUCTION: &str = "dev.posho.continuum";

pub fn credential_service(identifier: &str, original: &Path, effective: &Path) -> String {
    if identifier == PRODUCTION && original == effective {
        "dev.posho.continuum.github".into()
    } else {
        let id = crate::integrity::digest(effective.as_os_str().as_encoded_bytes());
        format!("{identifier}.github.profile.{id}")
    }
}

// Call before the instance lock, recovery, migrations, or background diagnostics.
pub fn check(
    identifier: &str,
    platform_root: &Path,
    resolved: &Path,
    requested: bool,
) -> crate::db::Result<Option<PathBuf>> {
    let (marker, marker_contents): (&str, &[u8]) = match identifier {
        IDENTIFIER => (MARKER, b"continuum-voice-validation-v1\n"),
        MEMORY_IDENTIFIER => (
            ".continuum-memory-validation",
            b"continuum-memory-validation-v1\n",
        ),
        PRESENCE_IDENTIFIER => (
            ".continuum-presence-validation",
            b"continuum-presence-validation-v1\n",
        ),
        NATIVE_IDENTIFIER => (
            ".continuum-native-validation",
            b"continuum-native-validation-v1\n",
        ),
        SETUP_IDENTIFIER => (
            ".continuum-setup-validation",
            b"continuum-setup-validation-v1\n",
        ),
        FINAL_IDENTIFIER => (
            ".continuum-final-validation",
            b"continuum-final-validation-v1\n",
        ),
        RELEASE_IDENTIFIER => (
            ".continuum-release-validation",
            b"continuum-release-validation-v1\n",
        ),
        _ => {
            return if requested {
                Err("Validation requires its separate application identifier.".into())
            } else {
                Ok(None)
            };
        }
    };
    let dedicated = platform_root.join(identifier);
    if platform_root.join(PRODUCTION) == resolved
        || resolved != dedicated
        || !platform_root.is_absolute()
    {
        return Err("Validation profile resolved outside its dedicated directory.".into());
    }
    let metadata = dedicated
        .symlink_metadata()
        .map_err(|_| "Prepare the disposable validation profile first.")?;
    if !metadata.is_dir() {
        return Err("Validation profile must be a real directory.".into());
    }
    let base = platform_root
        .canonicalize()
        .map_err(|_| "Cannot verify validation data root.")?;
    let actual = dedicated
        .canonicalize()
        .map_err(|_| "Cannot verify validation profile.")?;
    if actual != base.join(identifier) {
        return Err("Validation profile did not resolve to its own canonical directory.".into());
    }
    for name in [
        marker,
        "continuum.sqlite3",
        "continuum.sqlite3-journal",
        "continuum.sqlite3-shm",
        "continuum.sqlite3-wal",
        "instance.lock",
        "backups",
        "tokenizers",
    ] {
        match actual.join(name).symlink_metadata() {
            Ok(meta) if matches!(name, "backups" | "tokenizers") && meta.is_dir() => {}
            Ok(meta)
                if !matches!(name, "backups" | "tokenizers")
                    && meta.is_file()
                    && single_link(&meta) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && name != marker => {}
            _ => {
                return Err(
                    "Validation profile contains an unsafe file or lacks its marker.".into(),
                )
            }
        }
    }
    if std::fs::read(actual.join(marker)).is_ok_and(|bytes| bytes == marker_contents) {
        Ok(Some(actual))
    } else {
        Err("Validation profile marker does not match.".into())
    }
}

fn single_link(meta: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.nlink() == 1
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        false
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn copied_profile_does_not_share_the_production_credential_audience() {
        let original = Path::new("/fixture/production");
        let temporary = Path::new("/fixture/disposable");
        assert_eq!(
            credential_service(PRODUCTION, original, original),
            "dev.posho.continuum.github"
        );
        let validation = credential_service(FINAL_IDENTIFIER, original, temporary);
        assert_eq!(
            validation,
            credential_service(FINAL_IDENTIFIER, original, temporary)
        );
        assert_ne!(
            validation,
            credential_service(PRODUCTION, original, temporary)
        );
        assert_ne!(
            validation,
            credential_service(FINAL_IDENTIFIER, original, original)
        );
    }

    #[test]
    fn rejects_normal_directory_identifier_links_and_unprepared_validation() {
        let temp = tempfile::tempdir().unwrap();
        let normal = temp.path().join(PRODUCTION);
        let validation = temp.path().join(IDENTIFIER);
        std::fs::create_dir(&normal).unwrap();
        std::fs::write(normal.join("continuum.sqlite3"), b"untouched").unwrap();
        assert!(check(PRODUCTION, temp.path(), &normal, true).is_err());
        assert!(check(IDENTIFIER, temp.path(), &normal, false).is_err());
        assert!(check(IDENTIFIER, temp.path(), &validation, false).is_err());
        std::os::unix::fs::symlink(&normal, &validation).unwrap();
        assert!(check(IDENTIFIER, temp.path(), &validation, false).is_err());
        std::fs::remove_file(&validation).unwrap();
        std::fs::create_dir(&validation).unwrap();
        std::fs::write(validation.join(MARKER), b"continuum-voice-validation-v1\n").unwrap();
        assert_eq!(
            check(IDENTIFIER, temp.path(), &validation, false).unwrap(),
            Some(validation.canonicalize().unwrap())
        );
        std::fs::hard_link(
            normal.join("continuum.sqlite3"),
            validation.join("continuum.sqlite3"),
        )
        .unwrap();
        assert!(check(IDENTIFIER, temp.path(), &validation, false).is_err());
        assert_eq!(
            std::fs::read(normal.join("continuum.sqlite3")).unwrap(),
            b"untouched"
        );
    }
}
