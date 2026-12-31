use laravel::console::{Console, command};

use crate::services::demo::{is_demo_mode, reset_demo_database};

/// Wipe and re-seed the demo database (only runs when DEMO_MODE=true).
#[command("demo:reset")]
async fn demo_reset(console: &mut Console) -> laravel::Result<()> {
    if !is_demo_mode() {
        console.line("Refusing to reset database: DEMO_MODE is not enabled.");
        return Ok(());
    }

    reset_demo_database().await?;
    console.line("Demo database reset and re-seeded.");
    Ok(())
}
