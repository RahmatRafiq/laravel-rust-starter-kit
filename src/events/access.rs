use laravel::event::Event;
use serde_json::Value;

#[derive(Event)]
pub struct RolePermissionsChanged {
    pub actor_id: u64,
    pub role_id: u64,
    pub role: String,
    pub previous: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Event)]
pub struct SeverityRulesChanged {
    pub actor_id: u64,
    pub changes: Value,
    pub reset_to_defaults: bool,
}
