use laravel::cache;
use laravel::hash::{self, Password, PasswordHash};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::passwords;
use crate::models::User;

/// The server and the console command are separate processes, so they share links through the database.
const STORE: &str = "database";

fn cache_key(user_id: u64) -> String {
    format!("password_reset:{user_id}")
}

/// Create a link that lets the user choose a new password once, within 24 hours.
/// It replaces any earlier link. Only its hash is stored.
pub async fn create_reset_link(user: &User) -> laravel::Result<String> {
    let token = laravel::str::random(40);
    let token_hash = hash::make(&Password::from(token.as_str())).await?;
    cache::store(STORE)?
        .put(&cache_key(user.id), token_hash.into_string(), 24.hours())
        .await?;

    Ok(route!(passwords::show_reset_password, user = user.id, token = token)?)
}

pub async fn find_user_by_link(user_id: u64, token: &str) -> laravel::Result<Option<User>> {
    let Some(stored) = cache::store(STORE)?.get::<String>(&cache_key(user_id)).await? else {
        return Ok(None);
    };
    if !hash::check(&Password::from(token), &PasswordHash::from(stored)).await {
        return Ok(None);
    }
    User::first_where(User::id.eq(user_id)).await
}

/// Change the password if the link still works. Returns whether it did.
pub async fn reset_with_link(user_id: u64, token: &str, password: &Password) -> laravel::Result<bool> {
    let Some(mut user) = find_user_by_link(user_id, token).await? else {
        return Ok(false);
    };
    // Of two simultaneous requests, only the one that removes the link may use it.
    if !cache::store(STORE)?.forget(&cache_key(user_id)).await? {
        return Ok(false);
    }
    update!(user { password: password }).await?;
    Ok(true)
}
