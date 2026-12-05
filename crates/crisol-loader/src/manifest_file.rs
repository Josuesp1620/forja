use crisol_core::ModuleManifest;
use serde::Deserialize;

use crate::LoaderError;

/// The `manifest.toml` of a module.
#[derive(Debug, Clone, Deserialize)]
pub struct ManifestFile {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub depends: Vec<String>,
    #[serde(default)]
    pub auto_install: bool,
    /// Data files, relative to the module folder, in load order.
    #[serde(default)]
    pub data: Vec<String>,
}

impl ManifestFile {
    pub const FILE_NAME: &'static str = "manifest.toml";

    pub fn parse(path: &str, content: &str) -> Result<Self, LoaderError> {
        toml::from_str(content).map_err(|error| LoaderError::Manifest {
            path: path.to_owned(),
            reason: error.to_string(),
        })
    }

    pub fn manifest(&self) -> ModuleManifest {
        let depends: Vec<&str> = self.depends.iter().map(String::as_str).collect();
        let manifest =
            ModuleManifest::new(&self.name, &self.version, &self.summary).depends(&depends);
        if self.auto_install {
            manifest.auto_install()
        } else {
            manifest
        }
    }
}
