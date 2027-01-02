export interface AuthUser {
    id: number;
    name: string;
    username: string | null;
    email: string;
    avatar_url: string | null;
    gravatar_url: string;
    has_two_factor: boolean;
}

export interface Household {
    id: string;
    name: string;
    base_currency: string;
    display_currency: string;
    secondary_currency: string;
    debt_minor: number;
    invite_code: string;
}

export interface HouseholdMember {
    id: number;
    name: string;
    email: string;
    avatar_url: string | null;
    gravatar_url: string;
    role: 'owner' | 'member';
}

export interface SharedAuth {
    user: AuthUser | null;
    currentHousehold: Household | null;
    households: Household[];
    members: HouseholdMember[];
    currencies?: string[];
    availableCurrencies?: string[];
}

export interface DemoConfig {
    enabled: boolean;
    resetHours: number | null;
    email: string | null;
    password: string | null;
}

export interface ExchangeRate {
    id: number;
    household_id: string;
    base_currency: string;
    quote_currency: string;
    rate: string;
    is_manual: boolean;
    fetched_at: string;
}

export interface WaterfallItem {
    id: string;
    group_id: string;
    group_name: string;
    priority: 'must_have' | 'optional';
    required_by: string | null;
    name: string;
    quantity: number;
    unit_price_minor: number;
    currency: string;
    total_base_minor: number;
    funded_minor: number;
    funding_percent: number;
    eta_months: number | null;
    url: string | null;
    image_url: string | null;
    status: 'planned' | 'purchased' | 'archived';
    assigned_to_id: number | null;
}

export interface DashboardSummary {
    base_currency: string;
    display_currency: string;
    secondary_currency: string;
    must_have_count: number;
    must_have_minor: number;
    optional_count: number;
    optional_minor: number;
    total_wishlist_minor: number;
    debt_minor: number;
    total_needed_minor: number;
    total_saved_minor: number;
    remaining_minor: number;
    monthly_income_minor: number;
    monthly_expenses_minor: number;
    monthly_surplus_minor: number;
    months_to_goal: number | null;
    base_to_display_rate: string;
    base_to_secondary_rate: string;
    waterfall: WaterfallItem[];
}

export interface WishlistGroup {
    id: string;
    household_id: string;
    name: string;
    priority: 'must_have' | 'optional';
    target_date: string | null;
    position: number;
}

export interface WishlistItemDependencyRef {
    id: string;
    name: string;
    status: 'planned' | 'purchased' | 'archived';
}

export interface WishlistItem {
    id: string;
    group_id: string;
    name: string;
    quantity: number;
    unit_price_minor: number;
    currency: string;
    total_base_minor: number;
    url: string | null;
    image_url: string | null;
    status: 'planned' | 'purchased' | 'archived';
    is_public: boolean;
    position: number;
    notes: string | null;
    purchased_at: string | null;
    added_by_id: number;
    added_by_name: string;
    assigned_to_id: number | null;
    assigned_to_name: string | null;
    required_item_ids: string[];
    required_items: WishlistItemDependencyRef[];
}

export interface PublicItemDependencyRef {
    id: string;
    name: string;
    is_public: boolean;
}

export interface PublicWishlistItem {
    id: string;
    name: string;
    quantity: number;
    unit_price_minor: number;
    total_base_minor: number;
    base_currency: string;
    currency: string;
    url: string | null;
    image_url: string | null;
    notes: string | null;
    required_items: PublicItemDependencyRef[];
}

export interface CashflowItem {
    id: string;
    kind: 'income' | 'expense';
    name: string;
    amount_minor: number;
    currency: string;
    frequency: 'monthly' | 'yearly' | 'weekly';
    category: string | null;
    is_active: boolean;
    notes: string | null;
    monthly_base_minor: number;
    pct_of_income: number;
}

export interface SavingsAccount {
    id: string;
    name: string;
    currency: string;
    balance_minor: number;
    account_type: 'bank' | 'cash' | 'piggybank' | 'investment';
    include_in_total: boolean;
    base_minor?: number;
    display_minor?: number;
}

export interface ActivityItem {
    id: number;
    action: string;
    summary: string;
    user_id: number;
    user_name: string;
    created_at: string;
}

export interface ToastMessage {
    title: string;
    description?: string;
    color?: 'primary' | 'secondary' | 'success' | 'info' | 'warning' | 'error' | 'neutral';
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: {
            toast?: ToastMessage;
            status?: string;
            resetLink?: string;
        };
    }
}
