use laravel::event::{Event, listener};
use laravel::mail;

use crate::events::accounts::EmailChanged;
use crate::events::auth::PasswordChanged;
use crate::mail::{EmailChangedNotice, PasswordChangedNotice};

#[listener]
pub async fn notify_password_changed(event: Event<PasswordChanged>) {
    let notice = PasswordChangedNotice {
        name: event.name.clone(),
    };

    if let Err(error) = mail::to(&event.email).queue(notice).await {
        laravel::report(error);
    }
}

#[listener]
pub async fn notify_email_changed(event: Event<EmailChanged>) {
    let notice = EmailChangedNotice {
        name: event.name.clone(),
        new_email: event.new_email.clone(),
    };

    // The old address, because whoever changed it may control the new one.
    if let Err(error) = mail::to(&event.old_email).queue(notice).await {
        laravel::report(error);
    }
}
