/// A content in the attachment store with what `ir.attachment` keeps about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredContent {
    /// The content reference: its SHA-256 (`ContentHash`).
    pub checksum: String,
    pub file_size: i64,
    /// Detected from the content (`MimeSniffer`).
    pub mimetype: String,
}
