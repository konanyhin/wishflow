<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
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
</script>

<template>
    <AppLayout title="Dashboard">
        <Head title="Dashboard" />

        <template #actions>
            <UFieldGroup size="sm">
                <UButton
                    :variant="currencyMode === 'base' ? 'soft' : 'outline'"
                    :color="currencyMode === 'base' ? 'primary' : 'neutral'"
                    :label="props.summary.base_currency"
                    @click="currencyMode = 'base'"
                />
                <UButton
                    :variant="currencyMode === 'display' ? 'soft' : 'outline'"
                    :color="currencyMode === 'display' ? 'primary' : 'neutral'"
                    :label="props.summary.display_currency"
                    @click="currencyMode = 'display'"
                />
                <UButton
                    :variant="currencyMode === 'secondary' ? 'soft' : 'outline'"
                    :color="currencyMode === 'secondary' ? 'primary' : 'neutral'"
                    :label="props.summary.secondary_currency"
                    @click="currencyMode = 'secondary'"
                />
            </UFieldGroup>
        </template>

        <!-- Top KPI Strip -->
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
            <UCard>
                <div class="flex items-center justify-between text-sm text-muted">
                    <span>Total Saved</span>
                    <UIcon name="i-lucide-piggy-bank" class="size-4 text-primary" />
                </div>
                <p class="mt-2.5 text-2xl font-semibold tracking-tight text-highlighted tabular-nums">
                    {{ fmt(props.summary.total_saved_minor) }}
                </p>
                <p class="mt-1.5 text-xs text-muted">
                    Across {{ props.savings.length }} account{{ props.savings.length === 1 ? '' : 's' }}
                </p>
            </UCard>

            <UCard>
                <div class="flex items-center justify-between text-sm text-muted">
                    <span>Remaining to Save</span>
                    <UIcon name="i-lucide-target" class="size-4 text-warning" />
                </div>
                <p class="mt-2.5 text-2xl font-semibold tracking-tight text-highlighted tabular-nums">
                    {{ fmt(simRemainingMinor) }}
                </p>
                <p class="mt-1.5 text-xs text-muted">of {{ fmt(simTotalNeededMinor) }} total goal</p>
            </UCard>

            <UCard>
                <div class="flex items-center justify-between text-sm text-muted">
                    <span>Monthly Surplus</span>
                    <UIcon name="i-lucide-trending-up" class="size-4 text-success" />
                </div>
                <p
                    class="mt-2.5 text-2xl font-semibold tracking-tight tabular-nums"
                    :class="simMonthlySurplusMinor < 0 ? 'text-error' : 'text-highlighted'"
                >
                    {{ fmt(simMonthlySurplusMinor) }}
                </p>
                <p class="mt-1.5 text-xs text-muted">
                    {{ fmt(props.summary.monthly_income_minor) }} in ·
                    {{ fmt(props.summary.monthly_expenses_minor) }} out
                </p>
            </UCard>

            <UCard>
                <div class="flex items-center justify-between text-sm text-muted">
                    <span>Time to Goal</span>
                    <UIcon name="i-lucide-calendar-clock" class="size-4 text-primary" />
                </div>
                <p class="mt-2.5 text-2xl font-semibold tracking-tight text-highlighted tabular-nums">
                    <template v-if="simMonthsToGoal === 0">Funded</template>
                    <template v-else-if="simMonthsToGoal !== null">{{ simMonthsToGoal }} mo</template>
                    <template v-else>—</template>
                </p>
                <p class="mt-1.5 text-xs text-muted">
                    Must-have: {{ fmt(props.summary.must_have_minor) }} ({{ props.summary.must_have_count }})
                </p>
            </UCard>
        </div>

        <!-- What-If Simulator Bar -->
        <UCard>
            <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
                <div class="flex flex-wrap items-center gap-5">
                    <USwitch v-model="includeOptional" label="Include optional items" />
                    <USwitch v-model="includeDebt" label="Include debt / credit" />
                    <UButton
                        size="sm"
                        variant="outline"
                        color="neutral"
                        icon="i-lucide-pencil"
                        :label="`Debt: ${fmt(props.summary.debt_minor)}`"
                        @click="openDebtModal"
                    />
                </div>

                <div class="flex items-center gap-4 min-w-64">
                    <span class="text-sm text-muted whitespace-nowrap">
                        Extra/mo:
                        <strong class="font-semibold text-highlighted tabular-nums">
                            +{{ extraMonthlyInput }} {{ props.summary.base_currency }}
                        </strong>
                    </span>
                    <USlider
                        v-model="extraMonthlyInput"
                        :min="0"
                        :max="3000"
                        :step="100"
                        color="primary"
                        size="sm"
                        class="w-36 sm:w-44"
                    />
                </div>
            </div>
        </UCard>

        <!-- Waterfall Queue + Recent Activity -->
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-6 items-start">
            <UCard class="lg:col-span-2">
                <template #header>
                    <div class="flex items-center justify-between gap-3 min-h-11">
                        <div>
                            <h2 class="text-base font-semibold text-highlighted leading-snug">
                                Waterfall Purchasing Queue
                            </h2>
                            <p class="text-xs text-muted mt-0.5">
                                Savings flow through Must-Have items first, then Optional
                            </p>
                        </div>
                        <UButton to="/wishlist" size="sm" variant="soft" color="neutral" label="Manage Wishlist" />
                    </div>
                </template>

                <UEmpty
                    v-if="simWaterfall.length === 0"
                    icon="i-lucide-sparkles"
                    title="Your wishlist is empty"
                    description="Add items to your wishlist to see how quickly your monthly savings fund each goal."
                    :actions="[{ label: 'Add your first wish', icon: 'i-lucide-plus', to: '/wishlist' }]"
                />

                <div v-else class="divide-y divide-default">
                    <div v-for="item in simWaterfall" :key="item.id" class="py-3.5 first:pt-0 last:pb-0 space-y-2.5">
                        <div class="flex items-start justify-between gap-4">
                            <div class="min-w-0">
                                <div class="flex items-center gap-2 flex-wrap">
                                    <a
                                        v-if="item.url"
                                        :href="item.url"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="font-medium text-sm text-highlighted hover:text-primary hover:underline truncate"
                                    >
                                        {{ item.name }}
                                    </a>
                                    <span v-else class="font-medium text-sm text-highlighted truncate">
                                        {{ item.name }}
                                    </span>

                                    <UBadge
                                        size="xs"
                                        :color="item.priority === 'must_have' ? 'primary' : 'neutral'"
                                        variant="subtle"
                                    >
                                        {{ item.group_name }}
                                    </UBadge>
                                    <span v-if="item.quantity > 1" class="text-xs text-muted">
                                        ×{{ item.quantity }}
                                    </span>
                                </div>
                            </div>

                            <div class="text-right shrink-0 flex items-center gap-2.5">
                                <span class="text-sm font-semibold text-highlighted tabular-nums">
                                    {{ fmt(item.total_base_minor) }}
                                </span>
                                <UBadge
                                    size="xs"
                                    :color="item.funding_percent === 100 ? 'success' : 'neutral'"
                                    variant="soft"
                                >
                                    <template v-if="item.funding_percent === 100">Funded</template>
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
                    <div class="flex items-center justify-between gap-3 min-h-11">
                        <div>
                            <h2 class="text-base font-semibold text-highlighted leading-snug">Household Activity</h2>
                            <p class="text-xs text-muted mt-0.5">Recent updates from your household</p>
                        </div>
                    </div>
                </template>

                <UEmpty
                    v-if="props.recentActivity.length === 0"
                    icon="i-lucide-activity"
                    title="No activity yet"
                    description="Updates made by household members will appear here."
                />

                <ul v-else class="divide-y divide-default">
                    <li v-for="entry in props.recentActivity" :key="entry.id" class="py-3 first:pt-0 last:pb-0">
                        <p class="text-sm font-medium text-default leading-snug">{{ entry.summary }}</p>
                        <p class="text-xs text-muted mt-1">{{ entry.user_name }}</p>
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
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="debtModalOpen = false" />
                        <UButton type="submit" color="primary" :loading="debtForm.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>
    </AppLayout>
</template>
