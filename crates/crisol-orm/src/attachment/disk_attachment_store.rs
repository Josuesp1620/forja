use std::path::{Path, PathBuf};

use crisol_core::CrisolError;

use super::{AttachmentFuture, AttachmentStore, ContentHash};
use crate::OrmError;

/// Stores contents as files named by their SHA-256 under a directory,
/// fanned out by the first two hex digits: `<directory>/ab/abcd...`.
/// Files are written to a temporary name and renamed, so a reader never
/// sees half a file; a content already present is not written again.
pub struct DiskAttachmentStore {
    directory: PathBuf,
}

impl DiskAttachmentStore {
    pub const FAN_OUT_DIGITS: usize = 2;
    pub const TEMPORARY_SUFFIX: &'static str = ".partial";

    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    fn path_of(&self, reference: &str) -> Result<PathBuf, OrmError> {
        if !ContentHash::is_valid(reference) {
            return Err(CrisolError::Validation(format!(
                "`{reference}` is not a content reference"
            ))
            .into());
        }
        Ok(self
            .directory
            .join(&reference[..Self::FAN_OUT_DIGITS])
            .join(reference))
    }

    fn io_error(action: &str, path: &Path, error: std::io::Error) -> OrmError {
        OrmError::Attachment(format!("cannot {action} `{}`: {error}", path.display()))
    }
}

impl AttachmentStore for DiskAttachmentStore {
    fn store<'a>(&'a self, content: &'a [u8]) -> AttachmentFuture<'a, String> {
        Box::pin(async move {
            let reference = ContentHash::of(content);
            let path = self.path_of(&reference)?;
            if tokio::fs::try_exists(&path).await.unwrap_or(false) {
                return Ok(reference);
            }
            if let Some(parent) = path.parent() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(|error| Self::io_error("create", parent, error))?;
            }
            let temporary = path.with_extension(Self::TEMPORARY_SUFFIX.trim_start_matches('.'));
            tokio::fs::write(&temporary, content)
                .await
                .map_err(|error| Self::io_error("write", &temporary, error))?;
            tokio::fs::rename(&temporary, &path)
                .await
                .map_err(|error| Self::io_error("rename", &temporary, error))?;
            Ok(reference)
        })
    }

    fn load<'a>(&'a self, reference: &'a str) -> AttachmentFuture<'a, Vec<u8>> {
        Box::pin(async move {
            let path = self.path_of(reference)?;
            tokio::fs::read(&path)
                .await
                .map_err(|error| Self::io_error("read", &path, error))
        })
    }
}
