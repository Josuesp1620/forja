use serde::Serialize;

/// Who is calling: the user, their companies and their groups (implied included).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UserContext {
    pub user_id: i64,
    pub name: String,
    pub login: String,
    pub lang: String,
    /// The user's IANA timezone (`America/Lima`), when they chose one.
    pub tz: Option<String>,
    /// The `auth.session` the user logged in with; none for API keys.
    pub session_id: Option<i64>,
    pub company_id: i64,
    pub company_ids: Vec<i64>,
    pub group_ids: Vec<i64>,
    /// External identifiers of the groups, e.g. `base.group_system`.
    pub group_xml_ids: Vec<String>,
}

impl UserContext {
    pub fn has_group(&self, xml_id: &str) -> bool {
        self.group_xml_ids.iter().any(|group| group == xml_id)
    }
}
