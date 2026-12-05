use axum::http::{HeaderMap, header};
use crisol_security::ClientDescription;

/// The device behind a request, from its headers: the address a reverse
/// proxy forwards (`X-Forwarded-For`, `X-Real-IP`) and the `User-Agent`.
pub struct RequestClient;

impl RequestClient {
    pub const FORWARDED_FOR: &'static str = "x-forwarded-for";
    pub const REAL_IP: &'static str = "x-real-ip";

    pub fn describe(headers: &HeaderMap) -> ClientDescription {
        let header_text = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::trim)
                .filter(|value| !value.is_empty())
        };
        let ip_address = header_text(Self::FORWARDED_FOR)
            .and_then(|addresses| addresses.split(',').next())
            .map(str::trim)
            .or_else(|| header_text(Self::REAL_IP))
            .map(str::to_owned);
        let user_agent = headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        ClientDescription::new(ip_address, user_agent)
    }
}
