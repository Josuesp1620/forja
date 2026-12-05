//! HTTP server: the JSON API of `docs/03-api.md` and the web client files.

mod api_error;
mod audit_recorder;
mod endpoints;
mod forja_server;
mod language_activation;
mod request_scope;
mod requests;
mod serialization;
mod server_messages;
mod server_state;
mod session_cookie;

pub use api_error::ApiError;
pub use forja_server::ForjaServer;
pub use server_messages::ServerMessages;
pub use server_state::ServerState;
