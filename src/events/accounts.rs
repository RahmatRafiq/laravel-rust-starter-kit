use laravel::event::Event;

#[derive(Event)]
pub struct UserCreated {
    pub actor_id: u64,
    pub user_id: u64,
    pub name: String,
    pub email: String,
    pub verified: bool,
}

#[derive(Event)]
pub struct UserDeleted {
    pub actor_id: u64,
    pub user_id: u64,
    pub name: String,
    pub email: String,
}

#[derive(Event)]
pub struct RolesAssigned {
    pub actor_id: u64,
    pub user_id: u64,
    pub email: String,
    pub previous: Vec<String>,
    pub roles: Vec<String>,
}

#[derive(Event)]
pub struct ImpersonationStarted {
    pub impersonator_id: u64,
    pub impersonator_email: String,
    pub target_id: u64,
    pub target_email: String,
}

/// `reason` is `None` for a deliberate stop, otherwise why the impersonation was cut short.
#[derive(Event)]
pub struct ImpersonationStopped {
    pub impersonator_id: Option<u64>,
    pub impersonator_email: Option<String>,
    pub target_id: Option<u64>,
    pub target_email: Option<String>,
    pub reason: Option<String>,
}

/// `changed` holds field names only, so the audit trail never copies their values.
#[derive(Event)]
pub struct UserUpdated {
    pub actor_id: u64,
    pub user_id: u64,
    pub email: String,
    pub changed: Vec<String>,
}

#[derive(Event)]
pub struct EmailChanged {
    pub actor_id: u64,
    pub user_id: u64,
    pub name: String,
    pub old_email: String,
    pub new_email: String,
}

/// A user deleting their own account, dispatched while the row still exists.
#[derive(Event)]
pub struct AccountDeleted {
    pub user_id: u64,
    pub email: String,
}
