use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{HouseholdMember, User};
use crate::services::household::{resolve_current_household, user_households};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let (current_household, households, members) = if let Some(ref u) = user {
            let session = request.session()?;
            let current = resolve_current_household(session, u).await?;
            let all = user_households(u).await?;
            let member_rows = HouseholdMember::query()
                .filter(HouseholdMember::household_id.eq(current.id))
                .with(HouseholdMember::user)
                .get()
                .await?;
            let member_dtos: Vec<serde_json::Value> = member_rows
                .iter()
                .map(|m| {
                    json!({
                        "id": m.user.id,
                        "name": m.user.name,
                        "email": m.user.email,
                        "avatar_url": m.user.avatar_url,
                        "role": m.role,
                    })
                })
                .collect();
            (Some(current), all, member_dtos)
        } else {
            (None, Vec::new(), Vec::new())
        };

        let user_dto = user.as_ref().map(|u| {
            json!({
                "id": u.id,
                "name": u.name,
                "username": u.username,
                "email": u.email,
                "avatar_url": u.avatar_url,
                "has_two_factor": u.has_two_factor(),
            })
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({
                "user": user_dto,
                "currentHousehold": current_household,
                "households": households,
                "members": members,
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
