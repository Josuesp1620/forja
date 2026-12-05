/// A server message to translate, declared where the code uses it:
/// `CodeTerm::new("base", "None", file!())`. Exported as a `code:` entry of
/// the module's `.po` files and read at runtime from them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeTerm {
    pub module: &'static str,
    pub source: &'static str,
    /// Source file, relative to the repository root.
    pub path: &'static str,
}

impl CodeTerm {
    pub const fn new(module: &'static str, source: &'static str, path: &'static str) -> Self {
        Self {
            module,
            source,
            path,
        }
    }
}
