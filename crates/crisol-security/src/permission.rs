/// An operation on a model, as granted by `ir.model.access`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Read,
    Write,
    Create,
    Unlink,
}

impl Permission {
    pub fn column(self) -> &'static str {
        match self {
            Permission::Read => "perm_read",
            Permission::Write => "perm_write",
            Permission::Create => "perm_create",
            Permission::Unlink => "perm_unlink",
        }
    }

    pub fn verb(self) -> &'static str {
        match self {
            Permission::Read => "read",
            Permission::Write => "modify",
            Permission::Create => "create",
            Permission::Unlink => "delete",
        }
    }
}
