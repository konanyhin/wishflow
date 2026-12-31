<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import ActivityFeed from '@/components/ActivityFeed.vue';
import SegmentedTabs from '@/components/SegmentedTabs.vue';
import StatCard from '@/components/StatCard.vue';
import WaterfallItemRow from '@/components/WaterfallItemRow.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { ActivityItem, DashboardSummary, SavingsAccount } from '@/types';

const props = defineProps<{
    summary: DashboardSummary;
    savings: SavingsAccount[];
    recentActivity: ActivityItem[];
}>();

type CurrencyMode = 'base' | 'display' | 'secondary';
const currencyMode = ref<CurrencyMode>('base');

// What-If Simulator controls
const includeOptional = ref(true);
const includeDebt = ref(true);
const extraMonthlyInput = ref(0);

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
            shortfall === 0 ? 0 : surplus > 0 ? Math.round((cumulativeShortfall / surplus) * 10) / 10 : null;

        return {
            ...item,
            funded_minor: funded,
            funding_percent: fundingPercent,
            eta_months: etaMonths,
        };
    });
});

const simTotalNeededMinor = computed(() => {
    const wishlistTotal = includeOptional.value ? props.summary.total_wishlist_minor : props.summary.must_have_minor;
    return wishlistTotal + simDebtMinor.value;
});

const simRemainingMinor = computed(() => Math.max(0, simTotalNeededMinor.value - props.summary.total_saved_minor));

const simMonthsToGoal = computed(() => {
    if (simRemainingMinor.value === 0) return 0;
    if (simMonthlySurplusMinor.value <= 0) return null;
    return Math.round((simRemainingMinor.value / simMonthlySurplusMinor.value) * 100) / 100;
});

const debtModalOpen = ref(false);
const debtInput = ref(minorToInput(props.summary.debt_minor));
const debtForm = useForm({ debt_minor: props.summary.debt_minor });

function openDebtModal() {
    debtForm.clearErrors();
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
const currencyTabs = computed(() => [
    { label: props.summary.base_currency, value: 'base' },
    { label: props.summary.display_currency, value: 'display' },
    { label: props.summary.secondary_currency, value: 'secondary' },
]);

const WATERFALL_LIMIT = 5;
const showAllWaterfall = ref(false);
const visibleWaterfall = computed(() =>
    showAllWaterfall.value ? simWaterfall.value : simWaterfall.value.slice(0, WATERFALL_LIMIT),
);
const hiddenWaterfallCount = computed(() => Math.max(0, simWaterfall.value.length - WATERFALL_LIMIT));
</script>

<template>
    <AppLayout title="Dashboard">
        <Head title="Dashboard" />

        <template #actions>
            <UButton to="/wishlist" size="md" color="primary" icon="i-lucide-plus" label="Add Wish" />
        </template>

        <!-- Currency Switcher Bar -->
        <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
                <h2 class="text-lg sm:text-xl font-semibold text-highlighted tracking-tight">Financial Overview</h2>
                <p class="text-sm text-muted mt-0.5">Track savings, monthly surplus, and your wishlist timeline</p>
            </div>
            <SegmentedTabs
                :model-value="currencyMode"
                :items="currencyTabs"
                size="md"
                @update:model-value="(val) => (currencyMode = val as 'base' | 'display' | 'secondary')"
            />
        </div>

        <!-- Top KPI Strip -->
        <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
            <StatCard
                label="Total Saved"
                :value="fmt(props.summary.total_saved_minor)"
                :subtitle="`Across ${props.savings.length} account${props.savings.length === 1 ? '' : 's'}`"
                icon="i-lucide-piggy-bank"
                tone="primary"
            />
            <StatCard
                label="Remaining to Save"
                :value="fmt(simRemainingMinor)"
                :subtitle="`of ${fmt(simTotalNeededMinor)} total goal`"
                icon="i-lucide-target"
                tone="warning"
            />
            <StatCard
                label="Monthly Surplus"
                :value="fmt(simMonthlySurplusMinor)"
                :subtitle="
                    simMonthlySurplusMinor < 0
                        ? 'Expenses exceed recurring income'
                        : simMonthlySurplusMinor === 0
                          ? 'Income matches recurring expenses'
                          : extraMonthlyInput > 0
                            ? 'Includes simulated extra savings'
                            : 'Available for savings & goals'
                "
                icon="i-lucide-trending-up"
                :tone="simMonthlySurplusMinor < 0 ? 'error' : 'success'"
                :value-class="simMonthlySurplusMinor < 0 ? 'text-error' : 'text-highlighted'"
            />
            <StatCard
                label="Time to Goal"
                :value="simMonthsToGoal === 0 ? 'Funded' : simMonthsToGoal !== null ? `${simMonthsToGoal} mo` : '—'"
                :subtitle="`Must-have: ${fmt(props.summary.must_have_minor)} (${props.summary.must_have_count})`"
                icon="i-lucide-calendar-clock"
                tone="primary"
            />
        </div>

        <!-- What-If Goal Simulator -->
        <UCard>
            <template #header>
                <div class="flex items-center justify-between gap-3 flex-wrap">
                    <div>
                        <h3 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">Goal Simulator</h3>
                        <p class="text-sm text-muted mt-0.5">
                            Preview how extra monthly savings or toggling optional goals changes your timeline
                        </p>
                    </div>
                    <UButton
                        size="sm"
                        variant="outline"
                        color="neutral"
                        icon="i-lucide-pencil"
                        :label="`Debt: ${fmt(props.summary.debt_minor)}`"
                        @click="openDebtModal"
                    />
                </div>
            </template>

            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-center">
                <div class="flex flex-col sm:flex-row sm:flex-wrap gap-4 sm:gap-6">
                    <USwitch
                        v-model="includeOptional"
                        size="md"
                        label="Include optional items"
                        description="Count Optional groups in your total goal"
                    />
                    <USwitch
                        v-model="includeDebt"
                        size="md"
                        label="Include debt / credit"
                        description="Pay off household debt before goals"
                    />
                </div>

                <div class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <span class="text-sm font-medium text-default whitespace-nowrap">Extra monthly savings</span>
                        <div class="flex items-center gap-1.5 ml-auto shrink-0">
                            <UBadge
                                size="md"
                                color="primary"
                                variant="subtle"
                                class="tabular-nums font-semibold whitespace-nowrap"
                            >
                                +{{ extraMonthlyInput }} {{ props.summary.base_currency }}/mo
                            </UBadge>
                            <UButton
                                v-if="extraMonthlyInput > 0"
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-rotate-ccw"
                                label="Reset"
                                @click="extraMonthlyInput = 0"
                            />
                        </div>
                    </div>
                    <USlider
                        v-model="extraMonthlyInput"
                        :min="0"
                        :max="3000"
                        :step="100"
                        color="primary"
                        size="md"
                        class="w-full"
                    />
                    <div class="flex items-center justify-between text-xs text-muted tabular-nums">
                        <span>0 {{ props.summary.base_currency }}</span>
                        <span>+3,000 {{ props.summary.base_currency }}/mo</span>
                    </div>
                </div>
            </div>
        </UCard>

        <!-- Waterfall Queue + Recent Activity -->
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6 items-start">
            <UCard class="lg:col-span-2">
                <template #header>
                    <div class="flex items-center justify-between gap-3 flex-wrap">
                        <div>
                            <h3 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Waterfall Purchasing Queue
                            </h3>
                            <p class="text-sm text-muted mt-0.5">
                                Savings flow through Must-Have items first, then Optional
                            </p>
                        </div>
                        <UButton
                            to="/wishlist"
                            size="sm"
                            variant="soft"
                            color="neutral"
                            trailing-icon="i-lucide-arrow-right"
                            label="Manage Wishlist"
                        />
                    </div>
                </template>

                <UEmpty
                    v-if="simWaterfall.length === 0"
                    variant="naked"
                    icon="i-lucide-sparkles"
                    title="Your wishlist is empty"
                    description="Add items to your wishlist to see how quickly your monthly savings fund each goal."
                    :actions="[{ label: 'Add your first wish', icon: 'i-lucide-plus', to: '/wishlist' }]"
                />

                <div v-else>
                    <div class="divide-y divide-default">
                        <WaterfallItemRow
                            v-for="item in visibleWaterfall"
                            :key="item.id"
                            :item="item"
                            :formatted-total="fmt(item.total_base_minor)"
                        />
                    </div>

                    <div v-if="hiddenWaterfallCount > 0" class="pt-3 mt-3 border-t border-default flex justify-center">
                        <UButton
                            variant="ghost"
                            color="neutral"
                            size="sm"
                            :trailing-icon="showAllWaterfall ? 'i-lucide-chevron-up' : 'i-lucide-chevron-down'"
                            :label="
                                showAllWaterfall
                                    ? 'Show less'
                                    : `Show ${hiddenWaterfallCount} more item${hiddenWaterfallCount === 1 ? '' : 's'}`
                            "
                            @click="showAllWaterfall = !showAllWaterfall"
                        />
                    </div>
                </div>
            </UCard>

            <!-- Recent Activity -->
            <UCard>
                <template #header>
                    <div>
                        <h3 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                            Household Activity
                        </h3>
                        <p class="text-sm text-muted mt-0.5">Recent updates from your household</p>
                    </div>
                </template>

                <ActivityFeed :entries="props.recentActivity" />
            </UCard>
        </div>

        <!-- Edit Debt Modal -->
        <UModal v-model:open="debtModalOpen" title="Update Debt / Credit">
            <template #body>
                <form class="space-y-4" @submit.prevent="saveDebt">
                    <UFormField
                        :label="`Amount (${props.summary.base_currency})`"
                        description="Enter a positive amount for debt owed. It is added to your goal total when 'Include debt / credit' is enabled."
                        name="debt_minor"
                    >
                        <UInput
                            v-model="debtInput"
                            type="number"
                            step="0.01"
                            min="0"
                            size="md"
                            placeholder="0.00"
                            class="w-full"
                        />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton
                            variant="ghost"
                            color="neutral"
                            size="md"
                            label="Cancel"
                            @click="debtModalOpen = false"
                        />
                        <UButton type="submit" color="primary" size="md" :loading="debtForm.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>
    </AppLayout>
</template>
