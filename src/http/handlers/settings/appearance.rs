use laravel::inertia::{self, Page};

pub async fn edit() -> Page {
    inertia::render("settings/Appearance", ())
}
