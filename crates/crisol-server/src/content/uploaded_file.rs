/// One file of a multipart upload.
pub struct UploadedFile {
    /// The name the browser sent, without any folder.
    pub name: String,
    pub content: Vec<u8>,
}
