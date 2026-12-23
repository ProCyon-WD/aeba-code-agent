use core_contracts::SessionId;
use std::sync::Arc;

/// The settings writer supplies the previous and saved session values.
pub struct ThinkingNotifications(pub Arc<dyn Fn(&SessionId, bool, bool) + Send + Sync>);

impl cordis_rs::Service for ThinkingNotifications {
    const NAME: &'static str = "codeagent.model.thinking-notifications";
}
