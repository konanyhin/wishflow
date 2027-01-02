use std::str::FromStr;

use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{
    AccountType, ActivityLog, CashflowFrequency, CashflowItem, CashflowKind, ExchangeRate, Household, HouseholdMember,
    HouseholdRole, SavingsAccount, User, WishlistGroup, WishlistItem, WishlistItemDependency, WishlistPriority,
    WishlistStatus,
};
use crate::services::household::generate_invite_code;

pub const DEMO_EMAIL: &str = "test@example.com";
pub const DEMO_PASSWORD: &str = "password";

/// Returns true only when `DEMO_MODE` is explicitly enabled (`true` or `1`).
pub fn is_demo_mode() -> bool {
    std::env::var("DEMO_MODE")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
}

/// Reset interval (in hours) shown in the demo banner.
pub fn demo_reset_hours() -> u32 {
    std::env::var("DEMO_RESET_HOURS")
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|&h| h >= 1)
        .unwrap_or(2)
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

/// Populate demo users, households, exchange rates, savings, cash flow, wishlists,
/// dependencies, and activity logs. Idempotent: returns early if `test@example.com` exists.
pub async fn seed_demo_data() -> laravel::Result<()> {
    if User::query().filter(User::email.eq(DEMO_EMAIL)).exists().await? {
        return Ok(());
    }

    // -------------------------------------------------------------------------
    // 1. Users (all use password "password")
    // -------------------------------------------------------------------------
    let alex = create!(User {
        name: "Alex Mercer",
        username: Some("alex".to_string()),
        email: DEMO_EMAIL,
        email_verified_at: Some(laravel::now()),
        password: DEMO_PASSWORD,
    })
    .await?;

    let maya = create!(User {
        name: "Maya Lin",
        username: Some("maya".to_string()),
        email: "maya@example.com",
        email_verified_at: Some(laravel::now()),
        password: DEMO_PASSWORD,
    })
    .await?;

    let sam = create!(User {
        name: "Sam Rivera",
        username: Some("sam".to_string()),
        email: "sam@example.com",
        email_verified_at: Some(laravel::now()),
        password: DEMO_PASSWORD,
    })
    .await?;

    // -------------------------------------------------------------------------
    // 2. Household 1: "Home Sweet Home" (Owner: Alex, Member: Maya)
    // -------------------------------------------------------------------------
    let home = create!(Household {
        name: "Home Sweet Home",
        base_currency: "USD",
        display_currency: "EUR",
        secondary_currency: "PLN",
        debt_minor: 45_000,
        invite_code: generate_invite_code(),
    })
    .await?;

    create!(HouseholdMember {
        household_id: home.id,
        user_id: alex.id,
        role: HouseholdRole::Owner,
    })
    .await?;
    create!(HouseholdMember {
        household_id: home.id,
        user_id: maya.id,
        role: HouseholdRole::Member,
    })
    .await?;

    for (base, quote, rate, is_manual) in [
        ("EUR", "USD", "1.086957", false),
        ("PLN", "USD", "0.246914", false),
        ("GBP", "USD", "1.265823", true),
    ] {
        create!(ExchangeRate {
            household_id: home.id,
            base_currency: base,
            quote_currency: quote,
            rate: dec(rate),
            is_manual,
            fetched_at: laravel::now(),
        })
        .await?;
    }

    for (name, currency, balance_minor, account_type, include_in_total) in [
        ("Main Checking", "USD", 385_000, AccountType::Bank, true),
        ("Emergency Reserve", "EUR", 240_000, AccountType::Bank, true),
        ("Travel Cash Jar", "PLN", 185_000, AccountType::Cash, true),
        ("Coin Piggybank", "USD", 27_500, AccountType::Piggybank, true),
        ("Index ETF Portfolio", "USD", 620_000, AccountType::Investment, false),
    ] {
        create!(SavingsAccount {
            household_id: home.id,
            name,
            currency,
            balance_minor,
            account_type,
            include_in_total,
        })
        .await?;
    }

    for (name, amount_minor, currency, frequency, category, notes) in [
        (
            "Primary Salary",
            580_000,
            "USD",
            CashflowFrequency::Monthly,
            Some("Salary"),
            Some("Net monthly paycheck"),
        ),
        (
            "Design Consulting",
            95_000,
            "EUR",
            CashflowFrequency::Monthly,
            Some("Freelance"),
            Some("Retainer client"),
        ),
    ] {
        create!(CashflowItem {
            household_id: home.id,
            created_by_id: alex.id,
            kind: CashflowKind::Income,
            name,
            amount_minor,
            currency,
            frequency,
            category: category.map(str::to_string),
            is_active: true,
            notes: notes.map(str::to_string),
        })
        .await?;
    }

    for (name, amount_minor, currency, frequency, category, is_active, notes) in [
        (
            "Apartment Rent",
            210_000,
            "USD",
            CashflowFrequency::Monthly,
            Some("Housing"),
            true,
            Some("Due on the 1st"),
        ),
        (
            "Groceries",
            14_500,
            "USD",
            CashflowFrequency::Weekly,
            Some("Food"),
            true,
            None,
        ),
        (
            "Electricity & Water",
            11_000,
            "USD",
            CashflowFrequency::Monthly,
            Some("Utilities"),
            true,
            None,
        ),
        (
            "High-Speed Fiber",
            6_500,
            "USD",
            CashflowFrequency::Monthly,
            Some("Utilities"),
            true,
            None,
        ),
        (
            "Transit Pass",
            5_800,
            "EUR",
            CashflowFrequency::Monthly,
            Some("Transport"),
            true,
            None,
        ),
        (
            "Spotify Duo",
            1_699,
            "USD",
            CashflowFrequency::Monthly,
            Some("Subscriptions"),
            true,
            None,
        ),
        (
            "Cloud Storage & Backup",
            11_988,
            "USD",
            CashflowFrequency::Yearly,
            Some("Subscriptions"),
            true,
            Some("Annual plan"),
        ),
        (
            "Gym Membership",
            4_900,
            "USD",
            CashflowFrequency::Monthly,
            Some("Health"),
            false,
            Some("Paused for winter"),
        ),
        (
            "Miscellaneous Buffer",
            20_000,
            "USD",
            CashflowFrequency::Monthly,
            None,
            true,
            None,
        ),
    ] {
        create!(CashflowItem {
            household_id: home.id,
            created_by_id: alex.id,
            kind: CashflowKind::Expense,
            name,
            amount_minor,
            currency,
            frequency,
            category: category.map(str::to_string),
            is_active,
            notes: notes.map(str::to_string),
        })
        .await?;
    }

    let office_group = create!(WishlistGroup {
        household_id: home.id,
        name: "Home Office Upgrade",
        priority: WishlistPriority::MustHave,
        target_date: Some(Date::constant(2027, 3, 1)),
        position: 0,
    })
    .await?;

    let living_group = create!(WishlistGroup {
        household_id: home.id,
        name: "Living Room Refresh",
        priority: WishlistPriority::Optional,
        target_date: Some(Date::constant(2027, 6, 15)),
        position: 1,
    })
    .await?;

    let gear_group = create!(WishlistGroup {
        household_id: home.id,
        name: "Everyday Gear & Gifts",
        priority: WishlistPriority::Optional,
        target_date: None,
        position: 2,
    })
    .await?;

    let desk = create!(WishlistItem {
        household_id: home.id,
        group_id: office_group.id,
        added_by_id: alex.id,
        assigned_to_id: Some(alex.id),
        name: "Standing Desk Frame",
        quantity: 1,
        unit_price_minor: 59_900,
        currency: "USD",
        url: Some("https://example.com/standing-desk".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 0,
        notes: Some("Dual-motor walnut top, 160x80cm".to_string()),
    })
    .await?;

    let monitor = create!(WishlistItem {
        household_id: home.id,
        group_id: office_group.id,
        added_by_id: alex.id,
        assigned_to_id: Some(alex.id),
        name: "27\" 4K USB-C Monitor",
        quantity: 2,
        unit_price_minor: 47_900,
        currency: "USD",
        url: Some("https://example.com/4k-monitor".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 1,
        notes: Some("90W power delivery, matte IPS panel".to_string()),
    })
    .await?;

    let drawer = create!(WishlistItem {
        household_id: home.id,
        group_id: office_group.id,
        added_by_id: alex.id,
        assigned_to_id: Some(alex.id),
        name: "Clamp-On Desk Drawer",
        quantity: 1,
        unit_price_minor: 4_900,
        currency: "USD",
        url: Some("https://example.com/desk-drawer".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 3,
    })
    .await?;

    create!(WishlistItem {
        household_id: home.id,
        group_id: office_group.id,
        added_by_id: maya.id,
        assigned_to_id: Some(maya.id),
        name: "Ergonomic Mesh Chair",
        quantity: 1,
        unit_price_minor: 42_000,
        currency: "EUR",
        status: WishlistStatus::Purchased,
        is_public: false,
        position: 2,
        purchased_at: Some(laravel::now()),
    })
    .await?;

    let tv = create!(WishlistItem {
        household_id: home.id,
        group_id: living_group.id,
        added_by_id: alex.id,
        assigned_to_id: Some(maya.id),
        name: "65\" OLED TV",
        quantity: 1,
        unit_price_minor: 149_900,
        currency: "USD",
        url: Some("https://example.com/oled-tv".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 0,
        notes: Some("Wait for seasonal sale".to_string()),
    })
    .await?;

    let soundbar = create!(WishlistItem {
        household_id: home.id,
        group_id: living_group.id,
        added_by_id: maya.id,
        assigned_to_id: Some(alex.id),
        name: "Dolby Atmos Soundbar",
        quantity: 1,
        unit_price_minor: 39_900,
        currency: "USD",
        url: Some("https://example.com/soundbar".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 1,
        notes: Some("eARC compatible".to_string()),
    })
    .await?;

    create!(WishlistItem {
        household_id: home.id,
        group_id: living_group.id,
        added_by_id: maya.id,
        assigned_to_id: None,
        name: "Smart Floor Lamp",
        quantity: 2,
        unit_price_minor: 12_900,
        currency: "USD",
        status: WishlistStatus::Planned,
        is_public: false,
        position: 2,
    })
    .await?;

    create!(WishlistItem {
        household_id: home.id,
        group_id: gear_group.id,
        added_by_id: alex.id,
        assigned_to_id: Some(alex.id),
        name: "Espresso Burr Grinder",
        quantity: 1,
        unit_price_minor: 28_900,
        currency: "EUR",
        url: Some("https://example.com/burr-grinder".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 0,
        notes: Some("Single-dose, low retention".to_string()),
    })
    .await?;

    create!(WishlistItem {
        household_id: home.id,
        group_id: gear_group.id,
        added_by_id: maya.id,
        assigned_to_id: Some(maya.id),
        name: "Noise-Cancelling Headphones",
        quantity: 1,
        unit_price_minor: 32_900,
        currency: "USD",
        url: Some("https://example.com/anc-headphones".to_string()),
        status: WishlistStatus::Planned,
        is_public: true,
        position: 1,
    })
    .await?;

    create!(WishlistItem {
        household_id: home.id,
        group_id: gear_group.id,
        added_by_id: alex.id,
        assigned_to_id: None,
        name: "Mechanical Keycap Set",
        quantity: 1,
        unit_price_minor: 6_500,
        currency: "USD",
        status: WishlistStatus::Archived,
        is_public: false,
        position: 2,
    })
    .await?;

    create!(WishlistItemDependency {
        household_id: home.id,
        item_id: monitor.id,
        required_item_id: desk.id,
    })
    .await?;
    create!(WishlistItemDependency {
        household_id: home.id,
        item_id: drawer.id,
        required_item_id: desk.id,
    })
    .await?;
    create!(WishlistItemDependency {
        household_id: home.id,
        item_id: soundbar.id,
        required_item_id: tv.id,
    })
    .await?;

    for (user_id, action, summary) in [
        (alex.id, "household.created", "Created household Home Sweet Home"),
        (maya.id, "member.joined", "Maya Lin joined the household"),
        (alex.id, "savings.updated", "Updated Main Checking balance to $3,850.00"),
        (
            alex.id,
            "wishlist.added",
            "Added Standing Desk Frame to Home Office Upgrade",
        ),
        (
            alex.id,
            "wishlist.added",
            "Added 27\" 4K USB-C Monitor (requires Standing Desk Frame)",
        ),
        (
            maya.id,
            "wishlist.purchased",
            "Marked Ergonomic Mesh Chair as purchased",
        ),
        (
            maya.id,
            "wishlist.added",
            "Added Dolby Atmos Soundbar to Living Room Refresh",
        ),
    ] {
        create!(ActivityLog {
            household_id: home.id,
            user_id,
            action,
            summary,
        })
        .await?;
    }

    // -------------------------------------------------------------------------
    // 3. Household 2: "Japan Trip 2027" (Owner: Alex, Members: Maya, Sam)
    // -------------------------------------------------------------------------
    let trip = create!(Household {
        name: "Japan Trip 2027",
        base_currency: "EUR",
        display_currency: "JPY",
        secondary_currency: "USD",
        debt_minor: 0,
        invite_code: generate_invite_code(),
    })
    .await?;

    create!(HouseholdMember {
        household_id: trip.id,
        user_id: alex.id,
        role: HouseholdRole::Owner,
    })
    .await?;
    create!(HouseholdMember {
        household_id: trip.id,
        user_id: maya.id,
        role: HouseholdRole::Member,
    })
    .await?;
    create!(HouseholdMember {
        household_id: trip.id,
        user_id: sam.id,
        role: HouseholdRole::Member,
    })
    .await?;

    for (base, quote, rate) in [("JPY", "EUR", "0.005974"), ("USD", "EUR", "0.920000")] {
        create!(ExchangeRate {
            household_id: trip.id,
            base_currency: base,
            quote_currency: quote,
            rate: dec(rate),
            is_manual: false,
            fetched_at: laravel::now(),
        })
        .await?;
    }

    create!(SavingsAccount {
        household_id: trip.id,
        name: "Shared Trip Pot",
        currency: "EUR",
        balance_minor: 195_000,
        account_type: AccountType::Piggybank,
        include_in_total: true,
    })
    .await?;

    create!(CashflowItem {
        household_id: trip.id,
        created_by_id: alex.id,
        kind: CashflowKind::Income,
        name: "Monthly Group Contribution",
        amount_minor: 45_000,
        currency: "EUR",
        frequency: CashflowFrequency::Monthly,
        category: Some("Savings".to_string()),
        is_active: true,
    })
    .await?;

    let flights_group = create!(WishlistGroup {
        household_id: trip.id,
        name: "Flights & Rail",
        priority: WishlistPriority::MustHave,
        target_date: Some(Date::constant(2027, 10, 1)),
        position: 0,
    })
    .await?;

    create!(WishlistItem {
        household_id: trip.id,
        group_id: flights_group.id,
        added_by_id: alex.id,
        assigned_to_id: Some(sam.id),
        name: "Round-Trip Flights to Tokyo",
        quantity: 3,
        unit_price_minor: 92_000,
        currency: "EUR",
        status: WishlistStatus::Planned,
        is_public: false,
        position: 0,
    })
    .await?;

    create!(WishlistItem {
        household_id: trip.id,
        group_id: flights_group.id,
        added_by_id: sam.id,
        assigned_to_id: Some(maya.id),
        name: "JR Pass (14 Days)",
        quantity: 3,
        unit_price_minor: 8_000_000,
        currency: "JPY",
        status: WishlistStatus::Planned,
        is_public: false,
        position: 1,
    })
    .await?;

    create!(ActivityLog {
        household_id: trip.id,
        user_id: alex.id,
        action: "household.created",
        summary: "Created household Japan Trip 2027",
    })
    .await?;

    // -------------------------------------------------------------------------
    // 4. Household 3: "Maya's Studio" (Owner: Maya, Member: Alex)
    // -------------------------------------------------------------------------
    let studio = create!(Household {
        name: "Maya's Studio",
        base_currency: "GBP",
        display_currency: "EUR",
        secondary_currency: "USD",
        debt_minor: 0,
        invite_code: generate_invite_code(),
    })
    .await?;

    create!(HouseholdMember {
        household_id: studio.id,
        user_id: maya.id,
        role: HouseholdRole::Owner,
    })
    .await?;
    create!(HouseholdMember {
        household_id: studio.id,
        user_id: alex.id,
        role: HouseholdRole::Member,
    })
    .await?;

    for (base, quote, rate) in [("EUR", "GBP", "0.858696"), ("USD", "GBP", "0.790000")] {
        create!(ExchangeRate {
            household_id: studio.id,
            base_currency: base,
            quote_currency: quote,
            rate: dec(rate),
            is_manual: false,
            fetched_at: laravel::now(),
        })
        .await?;
    }

    create!(SavingsAccount {
        household_id: studio.id,
        name: "Studio Reserve",
        currency: "GBP",
        balance_minor: 120_000,
        account_type: AccountType::Bank,
        include_in_total: true,
    })
    .await?;

    let studio_group = create!(WishlistGroup {
        household_id: studio.id,
        name: "Camera & Lighting",
        priority: WishlistPriority::MustHave,
        target_date: None,
        position: 0,
    })
    .await?;

    create!(WishlistItem {
        household_id: studio.id,
        group_id: studio_group.id,
        added_by_id: maya.id,
        assigned_to_id: Some(maya.id),
        name: "Mirrorless Camera Body",
        quantity: 1,
        unit_price_minor: 149_900,
        currency: "GBP",
        status: WishlistStatus::Planned,
        is_public: true,
        position: 0,
    })
    .await?;

    create!(ActivityLog {
        household_id: studio.id,
        user_id: maya.id,
        action: "household.created",
        summary: "Created household Maya's Studio",
    })
    .await?;

    Ok(())
}

/// Wipes all domain tables and re-seeds demo data.
///
/// Hard-guarded by `is_demo_mode()` so it can never run against a non-demo database.
/// Returns `Ok(true)` if reset ran, or `Ok(false)` if skipped because `DEMO_MODE` is disabled.
pub async fn reset_demo_database() -> laravel::Result<bool> {
    if !is_demo_mode() {
        return Ok(false);
    }

    WishlistItemDependency::query().delete().await?;
    WishlistItem::query().delete().await?;
    WishlistGroup::query().delete().await?;
    CashflowItem::query().delete().await?;
    SavingsAccount::query().delete().await?;
    ExchangeRate::query().delete().await?;
    ActivityLog::query().delete().await?;
    HouseholdMember::query().delete().await?;
    Household::query().delete().await?;
    User::query().delete().await?;

    seed_demo_data().await?;
    Ok(true)
}

/// Scheduled wrapper that resets the demo database only when `DEMO_MODE=true`.
pub async fn scheduled_demo_reset() -> laravel::Result<()> {
    if is_demo_mode() {
        let _ = reset_demo_database().await?;
    }
    Ok(())
}
