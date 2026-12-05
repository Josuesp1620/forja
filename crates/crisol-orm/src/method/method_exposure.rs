/// Who may call a model method from outside the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodExposure {
    /// Only callable from Rust code.
    Private,
    /// Callable from the API, the web client and AI agents; reads only.
    Read,
    /// Callable from the API and the web client; AI agents get a proposal to approve.
    Write,
}
