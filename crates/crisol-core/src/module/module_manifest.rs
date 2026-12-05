/// Identity and dependencies of a module (the content of `manifest.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleManifest {
    pub name: String,
    pub version: String,
    pub summary: String,
    pub depends: Vec<String>,
    /// Installed automatically once all its dependencies are installed (bridge modules).
    pub auto_install: bool,
}

impl ModuleManifest {
    pub fn new(name: &str, version: &str, summary: &str) -> Self {
        Self {
            name: name.to_owned(),
            version: version.to_owned(),
            summary: summary.to_owned(),
            depends: Vec::new(),
            auto_install: false,
        }
    }

    pub fn depends(mut self, modules: &[&str]) -> Self {
        self.depends = modules.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    pub fn auto_install(mut self) -> Self {
        self.auto_install = true;
        self
    }
}
