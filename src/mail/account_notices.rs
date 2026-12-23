use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Your password was changed")]
pub struct PasswordChangedNotice {
    pub name: String,
}

#[derive(Mailable)]
#[mail(subject = "Your email address was changed")]
pub struct EmailChangedNotice {
    pub name: String,
    pub new_email: String,
}
