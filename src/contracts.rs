use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

#[derive(Debug)]
pub struct RootPolicy {
    executable_root: PathBuf,
    read_roots: Vec<PathBuf>,
    write_roots: Vec<PathBuf>,
}

impl RootPolicy {
    pub fn new(
        executable_root: &Path,
        read_roots: &[PathBuf],
        write_roots: &[PathBuf],
    ) -> Result<Self, String> {
        let executable_root = canonical_dir(executable_root, "executable root")?;
        let read_roots = canonical_roots(read_roots, "read root")?;
        let write_roots = canonical_roots(write_roots, "write root")?;
        if read_roots.is_empty() || write_roots.is_empty() {
            return Err("at least one read root and one write root are required".into());
        }
        for read in &read_roots {
            for write in &write_roots {
                if read.starts_with(write) || write.starts_with(read) {
                    return Err("read and write roots must not overlap".into());
                }
            }
        }
        Ok(Self {
            executable_root,
            read_roots,
            write_roots,
        })
    }

    pub fn executable(&self, name: &str) -> Result<PathBuf, String> {
        if !matches!(name, "invader-info" | "invader-build") {
            return Err("unexpected Invader executable identity".into());
        }
        let path = self.executable_root.join(name);
        let canonical = path
            .canonicalize()
            .map_err(|_| format!("required executable {name} is unavailable"))?;
        if canonical.parent() != Some(self.executable_root.as_path()) || !canonical.is_file() {
            return Err(format!(
                "required executable {name} is not a regular file in the executable root"
            ));
        }
        Ok(canonical)
    }

    pub fn read_file(&self, path: &Path) -> Result<PathBuf, String> {
        let canonical = path
            .canonicalize()
            .map_err(|_| "input path does not exist".to_string())?;
        if !canonical.is_file()
            || !self
                .read_roots
                .iter()
                .any(|root| canonical.starts_with(root))
        {
            return Err("input must be a regular file beneath a configured read root".into());
        }
        Ok(canonical)
    }

    pub fn read_directory(&self, path: &Path) -> Result<PathBuf, String> {
        let canonical = path
            .canonicalize()
            .map_err(|_| "input directory does not exist".to_string())?;
        if !canonical.is_dir()
            || !self
                .read_roots
                .iter()
                .any(|root| canonical.starts_with(root))
        {
            return Err("input must be a directory beneath a configured read root".into());
        }
        Ok(canonical)
    }

    pub fn write_path(&self, path: &Path) -> Result<PathBuf, String> {
        if path.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err("output path must not contain parent traversal".into());
        }
        let parent = path
            .parent()
            .ok_or_else(|| "output path requires a parent directory".to_string())?;
        let canonical_parent = canonical_dir(parent, "output parent")?;
        if !self
            .write_roots
            .iter()
            .any(|root| canonical_parent.starts_with(root))
        {
            return Err("output must be beneath a configured write root".into());
        }
        let name = path
            .file_name()
            .ok_or_else(|| "output path requires a file name".to_string())?;
        let normalized = canonical_parent.join(name);
        if normalized.exists() {
            return Err(
                "output already exists; source and existing outputs are never overwritten".into(),
            );
        }
        Ok(normalized)
    }
}

fn canonical_roots(paths: &[PathBuf], label: &str) -> Result<Vec<PathBuf>, String> {
    paths
        .iter()
        .map(|path| canonical_dir(path, label))
        .collect()
}

fn canonical_dir(path: &Path, label: &str) -> Result<PathBuf, String> {
    let canonical = path
        .canonicalize()
        .map_err(|_| format!("{label} does not exist"))?;
    if !canonical.is_dir() {
        return Err(format!("{label} is not a directory"));
    }
    Ok(canonical)
}

#[derive(Debug, Clone, Serialize)]
pub struct ConfigSnapshot {
    pub invader_bin_dir: PathBuf,
    pub read_roots: Vec<PathBuf>,
    pub write_roots: Vec<PathBuf>,
}

impl ConfigSnapshot {
    pub fn policy(&self) -> Result<RootPolicy, String> {
        RootPolicy::new(&self.invader_bin_dir, &self.read_roots, &self.write_roots)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbeRequest {}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapInspectRequest {
    pub map_path: PathBuf,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum CacheEngine {
    Xbox,
    Pc,
    Mcc,
}

impl CacheEngine {
    pub fn invader_target(self) -> &'static str {
        match self {
            Self::Xbox => "xbox-ntsc",
            Self::Pc => "gbx-retail",
            Self::Mcc => "mcc-cea",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildPlanRequest {
    pub scenario_path: PathBuf,
    pub tags_directory: PathBuf,
    pub output_path: PathBuf,
    pub engine: CacheEngine,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;
    use tempfile::tempdir;

    #[test]
    fn rejects_overlapping_roots_and_symlink_escape() {
        let tmp = tempdir().unwrap();
        let bin = tmp.path().join("bin");
        let read = tmp.path().join("read");
        let write = tmp.path().join("write");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&read).unwrap();
        fs::create_dir_all(&write).unwrap();
        assert!(RootPolicy::new(&bin, std::slice::from_ref(&read), &[read.join("out")]).is_err());
        let outside = tmp.path().join("outside.map");
        fs::write(&outside, b"x").unwrap();
        symlink(&outside, read.join("escape.map")).unwrap();
        let policy = RootPolicy::new(&bin, &[read], &[write]).unwrap();
        assert!(policy
            .read_file(&tmp.path().join("read/escape.map"))
            .is_err());
    }

    #[test]
    fn cache_engines_map_to_explicit_invader_targets() {
        assert_eq!(CacheEngine::Xbox.invader_target(), "xbox-ntsc");
        assert_eq!(CacheEngine::Pc.invader_target(), "gbx-retail");
        assert_eq!(CacheEngine::Mcc.invader_target(), "mcc-cea");
    }

    #[test]
    fn rejects_unexpected_and_escaping_executables() {
        let tmp = tempdir().unwrap();
        let bin = tmp.path().join("bin");
        let read = tmp.path().join("read");
        let write = tmp.path().join("write");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&read).unwrap();
        fs::create_dir_all(&write).unwrap();
        let outside = tmp.path().join("invader-info-real");
        fs::write(&outside, b"synthetic").unwrap();
        symlink(&outside, bin.join("invader-info")).unwrap();
        let policy = RootPolicy::new(&bin, &[read], &[write]).unwrap();
        assert!(policy.executable("arbitrary-tool").is_err());
        assert!(policy.executable("invader-info").is_err());
    }

    #[test]
    fn rejects_unknown_fields() {
        assert!(serde_json::from_value::<MapInspectRequest>(
            serde_json::json!({"map_path":"a", "argv":[]})
        )
        .is_err());
    }
}
