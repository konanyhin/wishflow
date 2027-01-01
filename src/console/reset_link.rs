use laravel::console::{Console, command};

use crate::models::User;
use crate::services::password_reset::create_reset_link;

/// Create a link that lets a user choose a new password.
#[command("user:reset-link")]
async fn reset_link(
    console: &mut Console,
    /// The email address the user signs in with.
    email: String,
) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("No user signs in with {email}."));
        return Ok(1);
    };

    let link = create_reset_link(&user).await?;
    console.line(format!("Send this link to {}. It works once, for 24 hours:", user.name));
    console.line(link);
    Ok(0)
}
