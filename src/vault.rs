use anyhow::Result;
use std::path::PathBuf;

pub struct Vault { pub path: PathBuf, pub name: String }

impl Vault {
    pub fn open(path: PathBuf, name: &str) -> Result<Vault> {
        Ok(Vault { path, name: name.to_string() })
    }
}
