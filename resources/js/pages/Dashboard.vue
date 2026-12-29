<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { ActivityItem, DashboardSummary, SavingsAccount } from '@/types';

const props = defineProps<{
    summary: DashboardSummary;
    savings: SavingsAccount[];
    recentActivity: ActivityItem[];
}>();

// Display currency toggle (Base / Display / Secondary)
type CurrencyMode = 'base' | 'display' | 'secondary';
const currencyMode = ref<CurrencyMode>('base');

// What-If Simulator controls
const includeOptional = ref(true);
const includeDebt = ref(true);
const extraMonthlyInput = ref(0); // in whole base currency units

const activeCurrency = computed(() => {
    if (currencyMode.value === 'display') return props.summary.display_currency;
    if (currencyMode.value === 'secondary') return props.summary.secondary_currency;
    return props.summary.base_currency;
});

const currencyMultiplier = computed(() => {
    if (currencyMode.value === 'display') return Number.parseFloat(props.summary.base_to_display_rate) || 1;
    if (currencyMode.value === 'secondary') return Number.parseFloat(props.summary.base_to_secondary_rate) || 1;
    return 1;
});

function fmt(baseMinor: number): string {
    const converted = Math.round(baseMinor * currencyMultiplier.value);
    return formatMinor(converted, activeCurrency.value);
}

// Live client-side What-If recalculation
const simMonthlySurplusMinor = computed(
    () => props.summary.monthly_surplus_minor + Math.round(extraMonthlyInput.value * 100),
);

const simDebtMinor = computed(() => (includeDebt.value ? props.summary.debt_minor : 0));

const simWaterfall = computed(() => {
    const filtered = props.summary.waterfall.filter((item) =>
        includeOptional.value ? true : item.priority === 'must_have',
    );

    let remainingSavings = Math.max(0, props.summary.total_saved_minor - simDebtMinor.value);
    let cumulativeShortfall = Math.max(0, simDebtMinor.value - props.summary.total_saved_minor);
    const surplus = simMonthlySurplusMinor.value;

    return filtered.map((item) => {
        const funded = Math.min(remainingSavings, item.total_base_minor);
        remainingSavings = Math.max(0, remainingSavings - funded);
        const shortfall = Math.max(0, item.total_base_minor - funded);
        cumulativeShortfall += shortfall;

        const fundingPercent =
            item.total_base_minor <= 0 ? 100 : Math.min(100, Math.round((funded * 100) / item.total_base_minor));
        const etaMonths =
            shortfall === 0
                ? 0
                : surplus > 0
                  ? Math.round((cumulativeShortfall / surplus) * 10) / 10
                  : null;

        return {
            ...item,
            funded_minor: funded,
            funding_percent: fundingPercent,
            eta_months: etaMonths,
        };
    });
});

const simTotalNeededMinor = computed(() => {
    const wishlistTotal = includeOptional.value
        ? props.summary.total_wishlist_minor
        : props.summary.must_have_minor;
    return wishlistTotal + simDebtMinor.value;
});

const simRemainingMinor = computed(() => Math.max(0, simTotalNeededMinor.value - props.summary.total_saved_minor));

const simMonthsToGoal = computed(() => {
    if (simRemainingMinor.value === 0) return 0;
    if (simMonthlySurplusMinor.value <= 0) return null;
    return Math.round((simRemainingMinor.value / simMonthlySurplusMinor.value) * 100) / 100;
});

// Debt quick-edit modal
const debtModalOpen = ref(false);
const debtInput = ref(minorToInput(props.summary.debt_minor));
const debtForm = useForm({ debt_minor: props.summary.debt_minor });

function openDebtModal() {
    debtInput.value = minorToInput(props.summary.debt_minor);
    debtModalOpen.value = true;
}

function saveDebt() {
    debtForm.debt_minor = parseToMinor(debtInput.value);
    debtForm.patch('/household/debt', {
        onSuccess: () => {
            debtModalOpen.value = false;
        },
    });
}
</script>

<template>
    <AppLayout title="Dashboard">
        <Head title="Dashboard" />

        <template #actions>
            <div class="inline-flex rounded-lg border border-default p-0.5 bg-elevated/60">
                <UButton
                    size="xs"
                    :variant="currencyMode === 'base' ? 'solid' : 'ghost'"
                    :color="currencyMode === 'base' ? 'primary' : 'neutral'"
                    @click="currencyMode = 'base'"
                >
                    {{ props.summary.base_currency }}
                </UButton>
                <UButton
                    size="xs"
                    :variant="currencyMode === 'display' ? 'solid' : 'ghost'"
                    :color="currencyMode === 'display' ? 'primary' : 'neutral'"
                    @click="currencyMode = 'display'"
                >
                    {{ props.summary.display_currency }}
                </UButton>
                <UButton
                    size="xs"
                    :variant="currencyMode === 'secondary' ? 'solid' : 'ghost'"
                    :color="currencyMode === 'secondary' ? 'primary' : 'neutral'"
                    @click="currencyMode = 'secondary'"
                >
                    {{ props.summary.secondary_currency }}
                </UButton>
            </div>
        </template>

        <!-- Top KPI Strip -->
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
            <UCard>
                <div class="flex items-center justify-between text-xs text-muted">
                    <span>Total Saved</span>
                    <UIcon name="i-lucide-piggy-bank" class="size-4 text-primary" />
                </div>
                <p class="mt-2 text-2xl font-semibold tabular-nums">{{ fmt(props.summary.total_saved_minor) }}</p>
                <p class="mt-1 text-xs text-muted">
                    Across {{ props.savings.length }} account{{ props.savings.length === 1 ? '' : 's' }}
                </p>
            </UCard>

            <UCard>
                <div class="flex items-center justify-between text-xs text-muted">
                    <span>Remaining to Save</span>
                    <UIcon name="i-lucide-target" class="size-4 text-amber-500" />
                </div>
                <p class="mt-2 text-2xl font-semibold tabular-nums">{{ fmt(simRemainingMinor) }}</p>
                <p class="mt-1 text-xs text-muted">
                    of {{ fmt(simTotalNeededMinor) }} needed
                </p>
            </UCard>

            <UCard>
                <div class="flex items-center justify-between text-xs text-muted">
                    <span>Monthly Surplus</span>
                    <UIcon name="i-lucide-trending-up" class="size-4 text-emerald-500" />
                </div>
                <p
                    class="mt-2 text-2xl font-semibold tabular-nums"
                    :class="simMonthlySurplusMinor < 0 ? 'text-error' : ''"
                >
                    {{ fmt(simMonthlySurplusMinor) }}
                </p>
                <p class="mt-1 text-xs text-muted">
                    {{ fmt(props.summary.monthly_income_minor) }} in · {{ fmt(props.summary.monthly_expenses_minor) }} out
                </p>
            </UCard>

            <UCard>
                <div class="flex items-center justify-between text-xs text-muted">
                    <span>Months to Goal</span>
                    <UIcon name="i-lucide-calendar-clock" class="size-4 text-primary" />
                </div>
                <p class="mt-2 text-2xl font-semibold tabular-nums">
                    <template v-if="simMonthsToGoal === 0">Funded!</template>
                    <template v-else-if="simMonthsToGoal !== null">{{ simMonthsToGoal }} mo</template>
                    <template v-else>—</template>
                </p>
                <p class="mt-1 text-xs text-muted">
                    Must-have: {{ fmt(props.summary.must_have_minor) }} ({{ props.summary.must_have_count }})
                </p>
            </UCard>
        </div>

        <!-- What-If Simulator Bar -->
        <UCard>
            <div class="flex flex-wrap items-center justify-between gap-4">
                <div class="flex flex-wrap items-center gap-5">
                    <USwitch v-model="includeOptional" label="Include Optional" />
                    <USwitch v-model="includeDebt" label="Include Debt / Credit" />
                    <UButton size="xs" variant="subtle" color="neutral" icon="i-lucide-pencil" @click="openDebtModal">
                        Debt: {{ fmt(props.summary.debt_minor) }}
                    </UButton>
                </div>

                <div class="flex items-center gap-3 min-w-60">
                    <span class="text-xs text-muted whitespace-nowrap">
                        What-if extra/mo:
                        <strong class="text-default">+{{ extraMonthlyInput }} {{ props.summary.base_currency }}</strong>
                    </span>
                    <input
                        v-model.number="extraMonthlyInput"
                        type="range"
                        min="0"
                        max="3000"
                        step="100"
                        class="w-32 accent-emerald-500"
                    />
                </div>
            </div>
        </UCard>

        <!-- Waterfall Queue + Recent Activity -->
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
            <UCard class="lg:col-span-2">
                <template #header>
                    <div class="flex items-center justify-between">
                        <div>
                            <h2 class="font-semibold">Waterfall Purchasing Queue</h2>
                            <p class="text-xs text-muted">
                                Savings flow top-down through Must-Have items first, then Optional
                            </p>
                        </div>
                        <UButton as-child size="xs" variant="soft" color="primary">
                            <Link href="/wishlist">Manage Wishlist</Link>
                        </UButton>
                    </div>
                </template>

                <div v-if="simWaterfall.length === 0" class="py-10 text-center text-sm text-muted">
                    No planned wishlist items yet.
                    <Link href="/wishlist" class="text-primary font-medium hover:underline">Add your first item</Link>
                </div>

                <div v-else class="divide-y divide-default">
                    <div v-for="item in simWaterfall" :key="item.id" class="py-3 first:pt-0 last:pb-0 space-y-2">
                        <div class="flex items-start justify-between gap-3">
                            <div class="min-w-0">
                                <div class="flex items-center gap-2 flex-wrap">
                                    <a
                                        v-if="item.url"
                                        :href="item.url"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="font-medium text-sm hover:text-primary hover:underline truncate"
                                    >
                                        {{ item.name }}
                                    </a>
                                    <span v-else class="font-medium text-sm truncate">{{ item.name }}</span>

                                    <UBadge
                                        size="xs"
                                        :color="item.priority === 'must_have' ? 'primary' : 'neutral'"
                                        variant="subtle"
                                    >
                                        {{ item.group_name }}
                                    </UBadge>
                                    <span v-if="item.quantity > 1" class="text-xs text-muted">×{{ item.quantity }}</span>
                                </div>
                            </div>

                            <div class="text-right shrink-0">
                                <p class="text-sm font-semibold tabular-nums">{{ fmt(item.total_base_minor) }}</p>
                                <UBadge
                                    size="xs"
                                    :color="item.funding_percent === 100 ? 'success' : 'neutral'"
                                    variant="soft"
                                >
                                    <template v-if="item.funding_percent === 100">Funded now</template>
                                    <template v-else-if="item.eta_months !== null">~{{ item.eta_months }} mo</template>
                                    <template v-else>No surplus</template>
                                </UBadge>
                            </div>
                        </div>

                        <UProgress
                            :model-value="item.funding_percent"
                            :color="item.funding_percent === 100 ? 'success' : 'primary'"
                            size="xs"
                        />
                    </div>
                </div>
            </UCard>

            <!-- Recent Activity -->
            <UCard>
                <template #header>
                    <h2 class="font-semibold">Household Activity</h2>
                </template>

                <div v-if="props.recentActivity.length === 0" class="py-8 text-center text-sm text-muted">
                    No activity yet. Changes made by household members will appear here.
                </div>

                <ul v-else class="space-y-3">
                    <li v-for="entry in props.recentActivity" :key="entry.id" class="text-sm">
                        <p class="font-medium leading-snug">{{ entry.summary }}</p>
                        <p class="text-xs text-muted mt-0.5">{{ entry.user_name }}</p>
                    </li>
                </ul>
            </UCard>
        </div>

        <!-- Edit Debt Modal -->
        <UModal v-model:open="debtModalOpen" title="Update Debt / Credit">
            <template #body>
                <form class="space-y-4" @submit.prevent="saveDebt">
                    <UFormField :label="`Amount (${props.summary.base_currency})`" name="debt_minor">
                        <UInput v-model="debtInput" type="number" step="0.01" min="0" class="w-full" />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" @click="debtModalOpen = false">Cancel</UButton>
                        <UButton type="submit" color="primary" :loading="debtForm.processing">Save</UButton>
                    </div>
                </form>
            </template>
        </UModal>
    </AppLayout>
</template>
