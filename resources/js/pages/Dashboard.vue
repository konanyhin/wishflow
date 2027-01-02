<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import ActivityFeed from '@/components/ActivityFeed.vue';
import ItemFact from '@/components/ItemFact.vue';
import SectionCard from '@/components/SectionCard.vue';
import ShowMoreButton from '@/components/ShowMoreButton.vue';
import StatCard from '@/components/StatCard.vue';
import TargetStatusBadge from '@/components/TargetStatusBadge.vue';
import WaterfallItemRow from '@/components/WaterfallItemRow.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { amountInputProps, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import { checkTargets, describeTarget, formatTargetDate, localToday, simulateTimeline } from '@/lib/timeline';
import type { ActivityItem, DashboardSummary, SavingsAccount, WishlistGroup } from '@/types';

const props = defineProps<{
    summary: DashboardSummary;
    savings: SavingsAccount[];
    groups: WishlistGroup[];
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

const simOptions = computed(() => ({
    includeOptional: includeOptional.value,
    includeDebt: includeDebt.value,
    extraMonthlyMinor: Math.round(extraMonthlyInput.value * 100),
}));
const simWaterfall = computed(() => simulateTimeline(props.summary, simOptions.value));
const simTargets = computed(() => checkTargets(props.groups, props.summary, simOptions.value, localToday()));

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
const debtInput = ref(minorToInput(props.summary.debt_minor, props.summary.base_currency));
const debtForm = useForm({ debt_minor: props.summary.debt_minor });

function openDebtModal() {
    debtForm.clearErrors();
    debtInput.value = minorToInput(props.summary.debt_minor, props.summary.base_currency);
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
    <AppLayout
        title="Dashboard"
        heading="Financial Overview"
        description="Track savings, monthly surplus, and your wishlist timeline"
    >
        <template #actions>
            <UButton to="/wishlist" icon="i-lucide-plus" label="Add Item" />
        </template>

        <template #controls>
            <UTabs v-model="currencyMode" :items="currencyTabs" :content="false" />
        </template>

        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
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
                            : 'For savings & goals'
                "
                icon="i-lucide-wallet"
                :tone="simMonthlySurplusMinor < 0 ? 'error' : 'success'"
                :highlight="simMonthlySurplusMinor < 0"
            />
            <StatCard
                label="Time to Goal"
                :value="simMonthsToGoal === 0 ? 'Funded' : simMonthsToGoal !== null ? `${simMonthsToGoal} mo` : '—'"
                :subtitle="`Must Have: ${fmt(props.summary.must_have_minor)} (${props.summary.must_have_count})`"
                icon="i-lucide-calendar-clock"
                tone="primary"
            />
        </div>

        <SectionCard
            title="Goal Simulator"
            description="Preview how extra monthly savings or toggling optional goals changes your timeline"
        >
            <template #actions>
                <UButton
                    variant="outline"
                    color="neutral"
                    icon="i-lucide-pencil"
                    :label="`Debt: ${fmt(props.summary.debt_minor)}`"
                    @click="openDebtModal"
                />
            </template>

            <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                <div class="space-y-4">
                    <USwitch
                        v-model="includeOptional"
                        label="Include optional items"
                        description="Count Optional groups in your total goal"
                    />
                    <USwitch
                        v-model="includeDebt"
                        label="Include debt / credit"
                        description="Pay off household debt before goals"
                    />
                </div>

                <div class="space-y-4">
                    <div class="flex items-center justify-between gap-2">
                        <span class="text-sm font-medium text-default">Extra monthly savings</span>
                        <!-- As tall as the Reset button, so the slider does not move when it appears. -->
                        <div class="flex h-7 items-center gap-2">
                            <UButton
                                v-if="extraMonthlyInput > 0"
                                size="sm"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-rotate-ccw"
                                aria-label="Reset extra monthly savings"
                                @click="extraMonthlyInput = 0"
                            />
                            <span class="text-sm font-semibold text-highlighted tabular-nums">
                                +{{ extraMonthlyInput }} {{ props.summary.base_currency }}/mo
                            </span>
                        </div>
                    </div>
                    <USlider
                        v-model="extraMonthlyInput"
                        :min="0"
                        :max="3000"
                        :step="100"
                        aria-label="Extra monthly savings"
                    />
                    <div class="flex items-center justify-between text-xs text-muted tabular-nums">
                        <span>0 {{ props.summary.base_currency }}</span>
                        <span>+3,000 {{ props.summary.base_currency }}/mo</span>
                    </div>
                </div>
            </div>
        </SectionCard>

        <SectionCard
            v-if="simTargets.length > 0"
            title="Target Dates"
            description="Whether each group will be affordable by its date"
        >
            <ul class="divide-y divide-default">
                <li v-for="target in simTargets" :key="target.group.id" class="space-y-1 py-4 first:pt-0 last:pb-0">
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                        <p
                            class="min-w-0 flex-1 basis-40 truncate text-base font-medium text-highlighted"
                            :title="target.group.name"
                        >
                            {{ target.group.name }}
                        </p>
                        <ItemFact icon="i-lucide-calendar" :label="formatTargetDate(target.date)" />
                        <TargetStatusBadge :status="target.status" />
                    </div>
                    <p class="text-sm text-muted tabular-nums">{{ describeTarget(target, fmt) }}</p>
                </li>
            </ul>
        </SectionCard>

        <div class="grid items-start grid-cols-1 gap-6 xl:grid-cols-3">
            <SectionCard
                title="Waterfall Purchasing Queue"
                description="Savings go to Must Have items and anything they require first, then Optional"
                class="xl:col-span-2"
            >
                <template #actions>
                    <UButton
                        to="/wishlist"
                        variant="outline"
                        color="neutral"
                        trailing-icon="i-lucide-arrow-right"
                        label="Manage Wishlist"
                    />
                </template>

                <UEmpty
                    v-if="simWaterfall.length === 0"
                    variant="naked"
                    icon="i-lucide-sparkles"
                    title="Nothing in the queue yet"
                    description="Add items to your wishlist to see how quickly your monthly savings fund each goal."
                    :actions="[{ label: 'Add Item', icon: 'i-lucide-plus', variant: 'soft', to: '/wishlist' }]"
                />

                <template v-else>
                    <div class="divide-y divide-default">
                        <WaterfallItemRow
                            v-for="item in visibleWaterfall"
                            :key="item.id"
                            :item="item"
                            :formatted-total="fmt(item.total_base_minor)"
                        />
                    </div>

                    <ShowMoreButton v-model="showAllWaterfall" :hidden-count="hiddenWaterfallCount" />
                </template>
            </SectionCard>

            <SectionCard title="Household Activity" description="Recent updates from your household">
                <ActivityFeed :entries="props.recentActivity" />
            </SectionCard>
        </div>

        <UModal
            v-model:open="debtModalOpen"
            title="Edit Debt / Credit"
            description="Debt is added to your goal total while 'Include debt / credit' is on."
        >
            <template #body>
                <form id="debt-form" class="space-y-4" @submit.prevent="saveDebt">
                    <UFormField
                        :label="`Amount Owed (${props.summary.base_currency})`"
                        name="debt_minor"
                        :error="debtForm.errors.debt_minor"
                    >
                        <UInput
                            v-model="debtInput"
                            type="number"
                            v-bind="amountInputProps(props.summary.base_currency, props.summary.debt_minor)"
                            min="0"
                            class="w-full"
                        />
                    </UFormField>
                </form>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="debtModalOpen = false" />
                <UButton type="submit" form="debt-form" :loading="debtForm.processing" label="Save" />
            </template>
        </UModal>
    </AppLayout>
</template>
