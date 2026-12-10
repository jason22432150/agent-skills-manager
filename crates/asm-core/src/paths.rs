//! Application-owned, write-once-per-command manual root registry.
use crate::AgentKind;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const MAX_BYTES: u64 = 1_048_576;
const MAX_ROOTS: usize = 256;
static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualPathRecord {
    pub agent: AgentKind,
    pub path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    schema_version: u32,
    roots: Vec<ManualPathRecord>,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn validate(record: &ManualPathRecord) -> io::Result<()> {
    if !record.path.is_absolute()
        || record.path.parent().is_none()
        || record
            .path
            .components()
            .any(|part| part == Component::ParentDir)
        || record.path.to_string_lossy().len() > 4096
    {
        return Err(invalid(
            "Manual root requires a bounded absolute directory path",
        ));
    }
    Ok(())
}

fn validate_roots(roots: &[ManualPathRecord]) -> io::Result<()> {
    if roots.len() > MAX_ROOTS {
        return Err(invalid("Too many manual roots"));
    }
    for (index, record) in roots.iter().enumerate() {
        validate(record)?;
        if roots[..index].contains(record) {
            return Err(invalid("Duplicate manual root"));
        }
    }
    Ok(())
}

/// Missing config is empty. Invalid, symlinked or oversized config fails closed.
pub fn load_manual_paths(config_path: &Path) -> io::Result<Vec<ManualPathRecord>> {
    let metadata = match fs::symlink_metadata(config_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_BYTES {
        return Err(invalid("Registry is not a regular bounded file"));
    }
    let contents = fs::read(config_path)?;
    if contents.len() as u64 > MAX_BYTES {
        return Err(invalid("Registry exceeds size limit"));
    }
    let registry: Registry =
        serde_json::from_slice(&contents).map_err(|error| invalid(&error.to_string()))?;
    if registry.schema_version != 1 {
        return Err(invalid("Unsupported registry schema version"));
    }
    validate_roots(&registry.roots)?;
    Ok(registry.roots)
}

/// Only modifies the application's registry, never an Agent skill directory.
pub fn add_manual_path(config_path: &Path, record: ManualPathRecord) -> io::Result<bool> {
    validate(&record)?;
    let mut roots = load_manual_paths(config_path)?;
    if roots.contains(&record) {
        return Ok(false);
    }
    roots.push(record);
    validate_roots(&roots)?;
    save_registry(config_path, &roots)?;
    Ok(true)
}

fn save_registry(config_path: &Path, roots: &[ManualPathRecord]) -> io::Result<()> {
    let parent = config_path
        .parent()
        .ok_or_else(|| invalid("Registry requires a parent directory"))?;
    let created = match fs::symlink_metadata(parent) {
        Ok(metadata) => {
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err(invalid("Registry directory is not a regular directory"));
            }
            false
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(parent)?;
            true
        }
        Err(error) => return Err(error),
    };
    let parent_metadata = fs::symlink_metadata(parent)?;
    if !parent_metadata.is_dir() || parent_metadata.file_type().is_symlink() {
        return Err(invalid("Registry directory changed unexpectedly"));
    }
    #[cfg(unix)]
    if created {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    let _ = created;

    // Never follow an existing symlink when replacing the registry.
    match fs::symlink_metadata(config_path) {
        Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
            return Err(invalid("Unsafe existing registry file"));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let encoded = serde_json::to_vec_pretty(&Registry {
        schema_version: 1,
        roots: roots.to_vec(),
    })
    .map_err(|error| invalid(&error.to_string()))?;
    let temp = parent.join(format!(
        ".paths-{}-{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp)?;
        file.write_all(&encoded)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, config_path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            loop {
                let path = std::env::temp_dir().join(format!(
                    "asm-paths-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("{error}"),
                }
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn record(root: PathBuf) -> ManualPathRecord {
        ManualPathRecord {
            agent: AgentKind::Cursor,
            path: root,
        }
    }

    #[test]
    fn persists_only_application_owned_config() {
        let fixture = Fixture::new();
        let config = fixture.0.join("app/paths.json");
        let skill_root = fixture.0.join("skills/one");
        assert!(load_manual_paths(&config).unwrap().is_empty());
        assert!(add_manual_path(&config, record(skill_root.clone())).unwrap());
        assert!(!add_manual_path(&config, record(skill_root.clone())).unwrap());
        assert_eq!(
            load_manual_paths(&config).unwrap(),
            vec![record(skill_root.clone())]
        );
        assert!(!skill_root.exists());
        let bytes = fs::read(&config).unwrap();
        assert!(String::from_utf8(bytes)
            .unwrap()
            .contains("\"schema_version\": 1"));
    }

    #[test]
    fn corrupted_and_unsafe_paths_fail_closed() {
        let fixture = Fixture::new();
        let config = fixture.0.join("paths.json");
        fs::write(&config, b"{broken").unwrap();
        let original = fs::read(&config).unwrap();
        assert!(add_manual_path(&config, record(fixture.0.join("good"))).is_err());
        assert_eq!(fs::read(&config).unwrap(), original);
        assert!(add_manual_path(&config, record(PathBuf::from("relative"))).is_err());
        assert!(add_manual_path(&config, record(fixture.0.join("../outside"))).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_registry_is_never_followed() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let outside = fixture.0.join("outside.json");
        fs::write(&outside, b"keep").unwrap();
        let registry = fixture.0.join("paths.json");
        symlink(&outside, &registry).unwrap();
        assert!(add_manual_path(&registry, record(fixture.0.join("skills"))).is_err());
        assert_eq!(fs::read(&outside).unwrap(), b"keep");
    }
}
