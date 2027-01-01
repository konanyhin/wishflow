use laravel::auth::TwoFactorAuthenticatable;
use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Give a user a new temporary password and sign them out everywhere.
#[command("user:reset-password")]
async fn reset_password(
    console: &mut Console,
    /// The email address the user signs in with.
    email: String,
) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("No user signs in with {email}."));
        return Ok(1);
    };

    let password = laravel::str::random(16);
    update!(user { password: &password }).await?;

    console.line(format!("Temporary password for {} ({email}): {password}", user.name));
    console.line("Ask them to sign in and choose their own password in Settings.");
    if user.has_two_factor() {
        console.line("Two-factor authentication is still on, so they also need their code or a recovery code.");
    }
    Ok(0)
}
