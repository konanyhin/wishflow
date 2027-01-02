use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    archived_items, auth, cashflow, dashboard, gravatars, passwords, savings, settings, welcome, wishlist,
};

pub fn routes(route: &mut Router) {
    // Guest-only routes
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/", welcome::index);
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(20).bucket("login"));
        route.get("/register", auth::show_register);
        route
            .post("/register", auth::register)
            .middleware(Throttle::per_minute(10).bucket("register"));
        route.get("/forgot-password", passwords::show_forgot_password);
        route.get("/reset-password/{user}/{token}", passwords::show_reset_password);
        route
            .post("/reset-password/{user}/{token}", passwords::reset_password)
            .middleware(Throttle::per_minute(10).bucket("reset-password"));
        route.get("/two-factor-challenge", auth::show_two_factor_challenge);
        route
            .post("/two-factor-challenge", auth::two_factor_challenge)
            .middleware(Throttle::per_minute(10).bucket("two-factor"));
    });

    // Public guest wishlist
    route.get("/u/{username}", wishlist::public_show);

    // Authenticated household routes
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        // Dashboard
        route.get("/dashboard", dashboard::index);
        route.patch("/household/debt", dashboard::update_debt);

        // Wishlist groups & items
        route.get("/wishlist", wishlist::index);
        route.post("/wishlist/groups", wishlist::store_group);
        route.post("/wishlist/groups/reorder", wishlist::reorder_groups);
        route.put("/wishlist/groups/{id}", wishlist::update_group);
        route.delete("/wishlist/groups/{id}", wishlist::destroy_group);
        route.post("/wishlist/items", wishlist::store_item);
        route.put("/wishlist/items/{id}", wishlist::update_item);
        route.post("/wishlist/items/{id}/toggle", wishlist::toggle_purchased);
        route.post("/wishlist/items/{id}/public", wishlist::toggle_public);
        route.post("/wishlist/items/{id}/archive", archived_items::store);
        route.delete("/wishlist/items/{id}/archive", archived_items::destroy);
        route.post("/wishlist/items/{id}/reorder", wishlist::reorder_item);
        route.delete("/wishlist/items/{id}", wishlist::destroy_item);
        route
            .post("/wishlist/fetch-meta", wishlist::fetch_url_meta)
            .middleware(Throttle::per_minute(20).bucket("fetch-meta"));

        // Cash flow (recurring incomes & expenses)
        route.get("/cashflow", cashflow::index);
        route.post("/cashflow", cashflow::store);
        route.put("/cashflow/{id}", cashflow::update_item);
        route.delete("/cashflow/{id}", cashflow::destroy);

        // Savings accounts
        route.get("/savings", savings::index);
        route.post("/savings", savings::store);
        route.put("/savings/{id}", savings::update_account);
        route.post("/savings/{id}/adjust", savings::adjust_balance);
        route.delete("/savings/{id}", savings::destroy);

        // Profile pictures
        route.get("/users/{id}/gravatar", gravatars::show);

        // Settings, household management, FX rates & 2FA
        route.get("/settings", settings::index);
        route.put("/settings/profile", settings::update_profile);
        route.put("/settings/password", settings::update_password);
        route.put("/settings/public-profile", settings::update_public_profile);
        route.put("/settings/household", settings::update_household);
        route.post("/settings/household/invite/regenerate", settings::regenerate_invite);
        route.post("/settings/households", settings::create_household);
        route.post("/settings/households/switch", settings::switch_household);
        route.delete("/settings/households/{id}", settings::destroy_household);
        route.delete("/settings/households/{id}/membership", settings::leave_household);
        route.put("/settings/households/{id}/owner", settings::transfer_ownership);
        route.delete("/settings/members/{id}", settings::remove_member);
        route
            .post("/settings/members/{id}/reset-link", settings::create_member_reset_link)
            .middleware(Throttle::per_minute(10).bucket("reset-link"));
        route.post("/settings/currencies", settings::add_currency);
        route.post("/settings/rates", settings::upsert_rate);
        route
            .post("/settings/rates/refresh", settings::refresh_rates)
            .middleware(Throttle::per_minute(6).bucket("rates-refresh"));
        route.delete("/settings/rates/{id}", settings::destroy_rate);
        route.post("/settings/two-factor", settings::enable_two_factor);
        route.post("/settings/two-factor/confirm", settings::confirm_two_factor);
        route.delete("/settings/two-factor", settings::disable_two_factor);
    });

    route.fallback(async || laravel::abort(404));
}
