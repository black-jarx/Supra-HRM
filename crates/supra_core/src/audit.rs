use serde::{Deserialize, Serialize};

use crate::rbac::Role;

/// Structured audit payload recorded on sensitive mutations and exports.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewAuditEntry {
    pub actor_id: String,
    pub actor_role: Role,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
    pub summary: String,
}

impl NewAuditEntry {
    pub fn new(
        actor_id: impl Into<String>,
        actor_role: Role,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            actor_id: actor_id.into(),
            actor_role,
            action: action.into(),
            entity_type: entity_type.into(),
            entity_id: entity_id.into(),
            before_json: None,
            after_json: None,
            summary: summary.into(),
        }
    }

    pub fn with_snapshots(mut self, before: Option<String>, after: Option<String>) -> Self {
        self.before_json = before;
        self.after_json = after;
        self
    }
}

/// Mask sensitive strings when global compensation redaction is enabled.
pub fn redact_text(value: &str, redacted: bool) -> String {
    if redacted {
        "••••••".to_string()
    } else {
        value.to_string()
    }
}
