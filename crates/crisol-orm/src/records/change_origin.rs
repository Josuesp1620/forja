/// What caused a change being propagated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeOrigin {
    /// New records: their computed values were prepared before the INSERT and
    /// nothing references them yet.
    Create,
    Write,
    Unlink,
}
