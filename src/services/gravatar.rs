use laravel::http::client;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

pub struct GravatarImage {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// The picture registered for an email address, or `None` when there is none or Gravatar can't be reached.
pub async fn fetch_gravatar(email: &str) -> Option<GravatarImage> {
    let hash = hex::encode(Sha256::digest(email.trim().to_lowercase()));
    let response = client::get(format!("https://gravatar.com/avatar/{hash}"))
        .query([("s", "192"), ("d", "404"), ("r", "g")])
        .timeout(4.seconds())
        .await
        .ok()?;

    let content_type = response.header("content-type")?.to_string();
    (response.successful() && content_type.starts_with("image/")).then(|| GravatarImage {
        content_type,
        bytes: response.bytes().to_vec(),
    })
}
