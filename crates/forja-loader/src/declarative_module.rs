use std::path::Path;

use forja_core::ModuleManifest;
use forja_orm::{Module, ModuleDataFile, RegistryBuilder};
use forja_views::{DataFileParser, DeclaredModel};

use crate::{DeclaredModelConverter, LoaderError, ManifestFile};

/// A module made only of files: `manifest.toml` plus XML data files that may
/// declare models and fields (`<model>`), views and records. No compilation.
#[derive(Debug, Clone)]
pub struct DeclarativeModule {
    manifest: ModuleManifest,
    data_files: Vec<ModuleDataFile>,
    declared_models: Vec<DeclaredModel>,
}

impl DeclarativeModule {
    pub fn load(directory: &Path) -> Result<Self, LoaderError> {
        let manifest_path = directory.join(ManifestFile::FILE_NAME);
        let manifest_file = ManifestFile::parse(
            &manifest_path.display().to_string(),
            &Self::read(&manifest_path)?,
        )?;
        let mut data_files = Vec::with_capacity(manifest_file.data.len());
        let mut declared_models = Vec::new();
        for relative in &manifest_file.data {
            let path = directory.join(relative);
            let content = Self::read(&path)?;
            declared_models.extend(DataFileParser::parse(&content)?.models);
            data_files.push(ModuleDataFile::new(relative, &content));
        }
        Ok(Self {
            manifest: manifest_file.manifest(),
            data_files,
            declared_models,
        })
    }

    fn read(path: &Path) -> Result<String, LoaderError> {
        std::fs::read_to_string(path).map_err(|error| LoaderError::File {
            path: path.display().to_string(),
            reason: error.to_string(),
        })
    }
}

impl Module for DeclarativeModule {
    fn manifest(&self) -> ModuleManifest {
        self.manifest.clone()
    }

    /// Declarations were validated by the parser; a conversion error here
    /// (unknown type, missing comodel) is reported by the registry build.
    fn register(&self, registry: &mut RegistryBuilder) {
        for declared in &self.declared_models {
            if declared.is_extension {
                match DeclaredModelConverter::extension(declared) {
                    Ok(extension) => registry.extend(extension),
                    Err(error) => registry.report_error(error),
                }
            } else {
                match DeclaredModelConverter::definition(declared) {
                    Ok(definition) => registry.model(definition),
                    Err(error) => registry.report_error(error),
                }
            }
        }
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        self.data_files.clone()
    }
}
