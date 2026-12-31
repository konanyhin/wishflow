use laravel::db::seeder;

use crate::services::demo::seed_demo_data;

/// Non-default comprehensive demo seeder for preview & demo environments.
///
/// Idempotent: safely skips if `test@example.com` already exists.
/// Run with: `wishflow db:seed demo --force`
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    seed_demo_data().await
}
