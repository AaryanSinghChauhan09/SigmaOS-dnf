//! SigmaOS dnf — DNF package manager wrapper.
//!
//! Delegates to the system's dnf while tracking installations
//! in the SigmaOS state database.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DnfError {
    #[error("Command failed: {0}")]
    CommandFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("DNF not found: is this a Fedora system?")]
    DnfNotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: Option<String>,
    pub release: Option<String>,
    pub installed: bool,
    pub installed_at: Option<DateTime<Utc>>,
}

pub struct DnfManager {
    pub packages: HashMap<String, Package>,
    pub state_path: PathBuf,
}

impl DnfManager {
    pub fn new(state_path: PathBuf) -> Result<Self, DnfError> {
        let mut packages = HashMap::new();
        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                packages: Vec<Package>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for pkg in p.packages {
                    packages.insert(pkg.name.clone(), pkg);
                }
            }
        }
        Ok(Self {
            packages,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), DnfError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            packages: Vec<&'a Package>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            packages: self.packages.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn check_dnf_available(&self) -> Result<(), DnfError> {
        let result = Command::new("which").arg("dnf").output()?;
        if !result.status.success() {
            return Err(DnfError::DnfNotFound);
        }
        Ok(())
    }

    pub fn install(&mut self, packages: &[String]) -> Result<(), DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf")
            .arg("install")
            .arg("-y")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf install failed".to_string()));
        }
        for pkg in packages {
            self.packages.insert(
                pkg.clone(),
                Package {
                    name: pkg.clone(),
                    version: None,
                    release: None,
                    installed: true,
                    installed_at: Some(Utc::now()),
                },
            );
        }
        Ok(())
    }

    pub fn remove(&mut self, packages: &[String]) -> Result<(), DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf")
            .arg("remove")
            .arg("-y")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf remove failed".to_string()));
        }
        for pkg in packages {
            if let Some(p) = self.packages.get_mut(pkg) {
                p.installed = false;
                p.installed_at = None;
            }
        }
        Ok(())
    }

    pub fn update(&self) -> Result<(), DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("update").arg("-y").output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf update failed".to_string()));
        }
        Ok(())
    }

    pub fn upgrade(&self) -> Result<(), DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("upgrade").arg("-y").output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf upgrade failed".to_string()));
        }
        Ok(())
    }

    pub fn search(&self, query: &str) -> Result<String, DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("search").arg(query).output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf search failed".to_string()));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    pub fn info(&self, package: &str) -> Result<String, DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("info").arg(package).output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf info failed".to_string()));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    pub fn list(&self, query: Option<&str>) -> Result<String, DnfError> {
        self.check_dnf_available()?;
        let result = if let Some(q) = query {
            Command::new("dnf").arg("list").arg(q).output()?
        } else {
            Command::new("dnf").arg("list").arg("installed").output()?
        };
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf list failed".to_string()));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    pub fn files(&self, package: &str) -> Result<String, DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf")
            .arg("repoquery")
            .arg("-l")
            .arg(package)
            .output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf repoquery failed".to_string()));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    pub fn clean(&self) -> Result<(), DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("clean").arg("all").output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf clean failed".to_string()));
        }
        Ok(())
    }

    pub fn autoremove(&self) -> Result<(), DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("autoremove").arg("-y").output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf autoremove failed".to_string()));
        }
        Ok(())
    }

    pub fn history(&self) -> Result<String, DnfError> {
        self.check_dnf_available()?;
        let result = Command::new("dnf").arg("history").output()?;
        if !result.status.success() {
            return Err(DnfError::CommandFailed("dnf history failed".to_string()));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("dnf.json");
        let mgr = DnfManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("dnf.json");
        let mut mgr = DnfManager::new(path.clone()).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                release: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.save().unwrap();
        let loaded = DnfManager::new(path).unwrap();
        assert_eq!(loaded.packages.len(), 1);
    }

    #[test]
    fn test_package_structure() {
        let pkg = Package {
            name: "test-package".to_string(),
            version: Some("1.0.0".to_string()),
            release: Some("1".to_string()),
            installed: true,
            installed_at: Some(Utc::now()),
        };
        assert_eq!(pkg.name, "test-package");
        assert_eq!(pkg.version, Some("1.0.0".to_string()));
        assert!(pkg.installed);
        assert!(pkg.installed_at.is_some());
    }

    #[test]
    fn test_package_not_installed() {
        let pkg = Package {
            name: "test-package".to_string(),
            version: None,
            release: None,
            installed: false,
            installed_at: None,
        };
        assert!(!pkg.installed);
        assert!(pkg.installed_at.is_none());
    }

    #[test]
    fn test_error_display() {
        let err = DnfError::DnfNotFound;
        assert!(err.to_string().contains("DNF not found"));
    }

    #[test]
    fn test_save_creates_directories() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nested/dir/dnf.json");
        let mgr = DnfManager::new(path.clone()).unwrap();
        mgr.save().unwrap();
        assert!(path.exists());
    }

    #[test]
    fn test_load_nonexistent_file() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nonexistent.json");
        let mgr = DnfManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }
}
