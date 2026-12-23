use laravel::event::Event;

/// A login through the sign-in form. The framework's `LoggedIn` also fires for
/// impersonation, registration and remember cookies, so it can't stand in for this.
#[derive(Event)]
pub struct LoginSucceeded {
    pub user_id: u64,
    pub email: String,
    pub remember: bool,
}

/// A submission of the forgot-password form, whether or not the email has an account. The
/// framework's `PasswordResetLinkSent` also fires for invitations, so it can't stand in for this.
#[derive(Event)]
pub struct PasswordResetRequested {
    pub email: String,
}

#[derive(Event)]
pub struct PasswordChanged {
    pub user_id: u64,
    pub name: String,
    pub email: String,
}
