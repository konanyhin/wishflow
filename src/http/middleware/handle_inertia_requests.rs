use std::collections::BTreeSet;

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{ExchangeRate, HouseholdMember, User};
use crate::services::finance::available_currencies;
use crate::services::household::{ChosenHousehold, resolve_current_household, user_households};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let (current_household, households, members, household_currencies, all_currencies) = if let Some(ref u) = user {
            let current = resolve_current_household(&ChosenHousehold::from_request(request), u).await?;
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
                        "gravatar_url": m.user.gravatar_url(),
                        "role": m.role,
                    })
                })
                .collect();

            let rate_rows = ExchangeRate::query()
                .filter(ExchangeRate::household_id.eq(current.id))
                .get()
                .await?;
            let mut extra_codes: BTreeSet<String> = BTreeSet::new();
            for code in [&current.display_currency, &current.secondary_currency] {
                if !code.eq_ignore_ascii_case(&current.base_currency) {
                    extra_codes.insert(code.to_ascii_uppercase());
                }
            }
            for r in &rate_rows {
                for code in [&r.base_currency, &r.quote_currency] {
                    if !code.eq_ignore_ascii_case(&current.base_currency) {
                        extra_codes.insert(code.to_ascii_uppercase());
                    }
                }
            }
            let mut h_currencies = vec![current.base_currency.to_ascii_uppercase()];
            h_currencies.extend(extra_codes);

            let catalog = available_currencies().await;
            (Some(current), all, member_dtos, h_currencies, catalog)
        } else {
            (None, Vec::new(), Vec::new(), Vec::new(), Vec::new())
        };

        let user_dto = user.as_ref().map(|u| {
            json!({
                "id": u.id,
                "name": u.name,
                "username": u.username,
                "email": u.email,
                "avatar_url": u.avatar_url,
                "gravatar_url": u.gravatar_url(),
                "has_two_factor": u.has_two_factor(),
            })
        });

        let demo_enabled = crate::services::demo::is_demo_mode();
        let demo = if demo_enabled {
            json!({
                "enabled": true,
                "resetHours": crate::services::demo::demo_reset_hours(),
                "email": crate::services::demo::DEMO_EMAIL,
                "password": crate::services::demo::DEMO_PASSWORD,
            })
        } else {
            json!({
                "enabled": false,
                "resetHours": null,
                "email": null,
                "password": null,
            })
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            demo => demo,
            auth => json!({
                "user": user_dto,
                "currentHousehold": current_household,
                "households": households,
                "members": members,
                "currencies": household_currencies,
                "availableCurrencies": all_currencies,
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
