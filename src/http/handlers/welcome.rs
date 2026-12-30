use laravel::inertia::{self, Page, props};

use crate::models::User;

pub async fn index() -> laravel::Result<Page> {
    let is_first_run = User::query().count().await? == 0;
    Ok(inertia::render("Welcome", props! { isFirstRun => is_first_run }))
}
