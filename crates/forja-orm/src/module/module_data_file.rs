/// A data file shipped by a module (views, menus, records), loaded in the
/// order the manifest lists them when the module is installed or updated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDataFile {
    pub path: String,
    pub content: String,
}

impl ModuleDataFile {
    pub fn new(path: &str, content: &str) -> Self {
        Self {
            path: path.to_owned(),
            content: content.to_owned(),
        }
    }
}
