use laravel::event::Event;

/// A login through the sign-in form. The framework's `LoggedIn` also fires for
/// impersonation, registration and remember cookies, so it can't stand in for this.
#[derive(Event)]
pub struct LoginSucceeded {
    pub user_id: u64,
    pub email: String,
    pub remember: bool,
}
