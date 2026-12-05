/// The `Content-Disposition` header of a served file (RFC 6266): an ASCII
/// `filename` every browser reads and the exact UTF-8 name in `filename*`.
pub struct ContentDisposition;

impl ContentDisposition {
    pub const INLINE: &'static str = "inline";
    pub const ATTACHMENT: &'static str = "attachment";

    pub fn header(disposition: &str, file_name: &str) -> String {
        let ascii: String = file_name
            .chars()
            .map(|character| {
                if character.is_ascii_graphic() && !matches!(character, '"' | '\\' | ';' | ',')
                    || character == ' '
                {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        format!(
            "{disposition}; filename=\"{ascii}\"; filename*=UTF-8''{}",
            Self::percent_encode(file_name)
        )
    }

    /// RFC 5987 `attr-char`s stay, every other byte becomes `%XX`.
    fn percent_encode(text: &str) -> String {
        text.bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
                    (byte as char).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect()
    }
}
