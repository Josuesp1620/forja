use std::future::Future;
use std::pin::Pin;
use std::time::SystemTime;

use crate::OrmError;

/// The future returned by an attachment store.
pub type AttachmentFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, OrmError>> + Send + 'a>>;

/// Where binary and image contents live, addressed by their SHA-256
/// (`ContentHash`): the database column only keeps that reference. Equal
/// contents are stored once. Disk today (`DiskAttachmentStore`), S3 later.
pub trait AttachmentStore: Send + Sync {
    /// Stores the content (if it is not there yet) and returns its reference.
    fn store<'a>(&'a self, content: &'a [u8]) -> AttachmentFuture<'a, String>;

    /// Loads the content of a reference returned by `store`.
    fn load<'a>(&'a self, reference: &'a str) -> AttachmentFuture<'a, Vec<u8>>;

    /// Every stored reference with the time it was last written, for the
    /// garbage collector.
    fn references(&self) -> AttachmentFuture<'_, Vec<(String, SystemTime)>>;

    /// Deletes a content; nothing happens when it is not there.
    fn remove<'a>(&'a self, reference: &'a str) -> AttachmentFuture<'a, ()>;
}
