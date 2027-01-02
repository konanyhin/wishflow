use laravel::auth::Authenticated;
use laravel::http::{Response, StatusCode};
use laravel::prelude::*;

use crate::models::User;
use crate::services::gravatar::fetch_gravatar;
use crate::services::household::{ChosenHousehold, is_household_member, resolve_current_household};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<u64>,
) -> laravel::Result<Response> {
    let household = resolve_current_household(&chosen, &user).await?;
    if !is_household_member(household.id, id).await? {
        return Err(laravel::abort(404));
    }
    let member = User::find_or_fail(id).await?;

    Ok(match fetch_gravatar(&member.email).await {
        Some(image) => image.bytes.into_response().with_headers([
            ("content-type", image.content_type.as_str()),
            ("cache-control", "private, max-age=86400"),
        ]),
        None => StatusCode::NOT_FOUND
            .into_response()
            .with_header("cache-control", "private, max-age=3600"),
    })
}
