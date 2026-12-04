use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    head::merge(Head::new().exact_title("Laravel for Rust Starter Kit").description(
        "A community starter kit for Laravel for Rust with authentication, email verification, \
             roles and permissions, user management, and a posts CRUD demo on Inertia, React, and Tailwind.",
    ));

    inertia::render("Welcome", props! { laravelVersion => laravel::VERSION })
}
