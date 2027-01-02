<script setup lang="ts">
import { router, useForm, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import CashflowItemRow from '@/components/CashflowItemRow.vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import SectionCard from '@/components/SectionCard.vue';
import StatCard from '@/components/StatCard.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, amountInputProps, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { CashflowItem, SharedAuth } from '@/types';

const props = defineProps<{
    items: CashflowItem[];
    totalIncomeMinor: number;
    totalExpenseMinor: number;
    monthlySurplusMinor: number;
}>();

const page = usePage();
const auth = computed(() => page.props.auth as SharedAuth);
const baseCurrency = computed(() => auth.value.currentHousehold?.base_currency ?? 'USD');

const incomes = computed(() =>
    props.items.filter((i) => i.kind === 'income').sort((a, b) => b.monthly_base_minor - a.monthly_base_minor),
);
const expenses = computed(() => props.items.filter((i) => i.kind === 'expense'));

// Expense filtering & sorting
type ExpenseSort = 'amount_desc' | 'amount_asc' | 'name_asc' | 'name_desc';
type ExpenseStatusFilter = 'all' | 'active' | 'paused';

const expenseSearch = ref('');
const expenseCategory = ref<string>('__all__');
const expenseStatus = ref<ExpenseStatusFilter>('all');
const expenseSort = ref<ExpenseSort>('amount_desc');

const expenseSortOptions = [
    { label: 'Highest first', value: 'amount_desc' },
    { label: 'Lowest first', value: 'amount_asc' },
    { label: 'Name: A → Z', value: 'name_asc' },
    { label: 'Name: Z → A', value: 'name_desc' },
];

const expenseStatusOptions = [
    { label: 'All statuses', value: 'all' },
    { label: 'Active only', value: 'active' },
    { label: 'Paused only', value: 'paused' },
];

const hasPausedExpenses = computed(() => expenses.value.some((e) => !e.is_active));

const expenseCategoryPills = computed(() => {
    const totals = new Map<string, { label: string; count: number; totalMinor: number }>();
    let uncategorizedCount = 0;
    let uncategorizedTotal = 0;

    for (const item of expenses.value) {
        const cat = item.category?.trim();
        if (cat) {
            const existing = totals.get(cat);
            if (existing) {
                existing.count += 1;
                existing.totalMinor += item.monthly_base_minor;
            } else {
                totals.set(cat, { label: cat, count: 1, totalMinor: item.monthly_base_minor });
            }
        } else {
            uncategorizedCount += 1;
            uncategorizedTotal += item.monthly_base_minor;
        }
    }

    const sortedCategories = Array.from(totals.entries())
        .sort((a, b) => b[1].totalMinor - a[1].totalMinor)
        .map(([value, meta]) => ({ value, label: meta.label, count: meta.count }));

    const pills: { value: string; label: string; count: number }[] = [
        { value: '__all__', label: 'All', count: expenses.value.length },
        ...sortedCategories,
    ];

    if (uncategorizedCount > 0 && sortedCategories.length > 0) {
        pills.push({ value: '__uncategorized__', label: 'Uncategorized', count: uncategorizedCount });
    }

    return pills;
});

const hasActiveExpenseFilter = computed(
    () => expenseSearch.value.trim().length > 0 || expenseCategory.value !== '__all__' || expenseStatus.value !== 'all',
);

const filteredExpenses = computed(() => {
    const query = expenseSearch.value.trim().toLowerCase();

    return expenses.value
        .filter((item) => {
            if (expenseCategory.value === '__uncategorized__') {
                if (item.category?.trim()) return false;
            } else if (expenseCategory.value !== '__all__') {
                if ((item.category?.trim() ?? '') !== expenseCategory.value) return false;
            }

            if (expenseStatus.value === 'active' && !item.is_active) return false;
            if (expenseStatus.value === 'paused' && item.is_active) return false;

            if (query) {
                const haystack = `${item.name} ${item.category ?? ''} ${item.notes ?? ''}`.toLowerCase();
                if (!haystack.includes(query)) return false;
            }

            return true;
        })
        .sort((a, b) => {
            switch (expenseSort.value) {
                case 'amount_asc':
                    return a.monthly_base_minor - b.monthly_base_minor;
                case 'name_asc':
                    return a.name.localeCompare(b.name);
                case 'name_desc':
                    return b.name.localeCompare(a.name);
                default:
                    return b.monthly_base_minor - a.monthly_base_minor;
            }
        });
});

const filteredExpenseTotalMinor = computed(() =>
    filteredExpenses.value.reduce((sum, item) => sum + (item.is_active ? item.monthly_base_minor : 0), 0),
);

function resetExpenseFilters() {
    expenseSearch.value = '';
    expenseCategory.value = '__all__';
    expenseStatus.value = 'all';
}

const modalOpen = ref(false);
const editingId = ref<string | null>(null);
const amountInput = ref('');

const form = useForm({
    kind: 'expense' as 'income' | 'expense',
    name: '',
    amount_minor: 0,
    currency: 'USD',
    frequency: 'monthly' as 'monthly' | 'yearly' | 'weekly',
    category: '',
    is_active: true,
    notes: '',
});

function resetForm(kind: 'income' | 'expense' = 'expense') {
    editingId.value = null;
    form.clearErrors();
    form.kind = kind;
    form.name = '';
    form.amount_minor = 0;
    form.currency = baseCurrency.value;
    form.frequency = 'monthly';
    form.category = '';
    form.is_active = true;
    form.notes = '';
    amountInput.value = '';
}

function openCreate(kind: 'income' | 'expense') {
    resetForm(kind);
    modalOpen.value = true;
}

function openEdit(item: CashflowItem) {
    editingId.value = item.id;
    form.clearErrors();
    form.kind = item.kind;
    form.name = item.name;
    form.amount_minor = item.amount_minor;
    form.currency = item.currency;
    form.frequency = item.frequency;
    form.category = item.category ?? '';
    form.is_active = item.is_active;
    form.notes = item.notes ?? '';
    amountInput.value = minorToInput(item.amount_minor, item.currency);
    modalOpen.value = true;
}

function save() {
    const payload = {
        ...form.data(),
        amount_minor: parseToMinor(amountInput.value),
        category: form.category.trim() || null,
        notes: form.notes.trim() || null,
    };

    if (editingId.value) {
        form.transform(() => payload).put(`/cashflow/${editingId.value}`, {
            onSuccess: () => {
                modalOpen.value = false;
                resetForm();
            },
        });
    } else {
        form.transform(() => payload).post('/cashflow', {
            onSuccess: () => {
                modalOpen.value = false;
                resetForm();
            },
        });
    }
}

const deleteTarget = ref<CashflowItem | null>(null);
const deletingItem = ref(false);
const deleteModalOpen = computed({
    get: () => deleteTarget.value !== null,
    set: (open: boolean) => {
        if (!open) deleteTarget.value = null;
    },
});

function remove(item: CashflowItem) {
    deleteTarget.value = item;
}

function confirmDelete() {
    if (!deleteTarget.value) return;
    deletingItem.value = true;
    router.delete(`/cashflow/${deleteTarget.value.id}`, {
        preserveScroll: true,
        onFinish: () => {
            deletingItem.value = false;
            deleteTarget.value = null;
        },
    });
}

const currencyOptions = computed(() =>
    (auth.value.currencies?.length ? auth.value.currencies : CURRENCIES).map((c) => ({ label: c, value: c })),
);
const frequencyOptions = [
    { label: 'Monthly', value: 'monthly' },
    { label: 'Weekly', value: 'weekly' },
    { label: 'Yearly', value: 'yearly' },
];
</script>

<template>
    <AppLayout
        title="Cash Flow"
        heading="Monthly Cash Flow"
        description="See what comes in, what goes out, and what is left each month"
    >
        <template #actions>
            <UButton
                variant="outline"
                color="neutral"
                icon="i-lucide-trending-up"
                label="Add Income"
                aria-label="Add Income"
                class="max-sm:px-2"
                :ui="{ label: 'max-sm:hidden' }"
                @click="openCreate('income')"
            />
            <!-- Without the icon, the title and both actions fit on the narrowest phones. -->
            <UButton
                icon="i-lucide-plus"
                label="Add Expense"
                class="max-[22.5rem]:px-2"
                :ui="{ leadingIcon: 'max-[22.5rem]:hidden' }"
                @click="openCreate('expense')"
            />
        </template>

        <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
            <StatCard
                label="Monthly Income"
                :value="formatMinor(props.totalIncomeMinor, baseCurrency)"
                :subtitle="`${incomes.length} source${incomes.length === 1 ? '' : 's'}`"
                icon="i-lucide-trending-up"
                tone="success"
            />
            <StatCard
                label="Monthly Expenses"
                :value="formatMinor(props.totalExpenseMinor, baseCurrency)"
                :subtitle="`${expenses.length} recurring bill${expenses.length === 1 ? '' : 's'}`"
                icon="i-lucide-receipt"
            />
            <StatCard
                label="Monthly Surplus"
                :value="formatMinor(props.monthlySurplusMinor, baseCurrency)"
                :subtitle="props.monthlySurplusMinor < 0 ? 'Expenses exceed recurring income' : 'For savings & goals'"
                icon="i-lucide-wallet"
                :tone="props.monthlySurplusMinor < 0 ? 'error' : 'primary'"
                highlight
            />
        </div>

        <SectionCard title="Recurring Income" description="Regular household earnings, as a monthly amount">
            <UEmpty
                v-if="incomes.length === 0"
                variant="naked"
                icon="i-lucide-wallet"
                title="No income yet"
                description="Add salaries or other regular income to calculate your monthly surplus."
                :actions="[
                    {
                        label: 'Add Income',
                        icon: 'i-lucide-plus',
                        variant: 'soft',
                        onClick: () => openCreate('income'),
                    },
                ]"
            />

            <div v-else class="divide-y divide-default">
                <CashflowItemRow
                    v-for="item in incomes"
                    :key="item.id"
                    :item="item"
                    :base-currency="baseCurrency"
                    @edit="openEdit"
                    @delete="remove"
                />
            </div>
        </SectionCard>

        <SectionCard title="Recurring Expenses" description="Regular bills and their share of household income">
            <UEmpty
                v-if="expenses.length === 0"
                variant="naked"
                icon="i-lucide-receipt"
                title="No expenses yet"
                description="Add rent, utilities, and subscriptions to see what remains for savings."
                :actions="[
                    {
                        label: 'Add Expense',
                        icon: 'i-lucide-plus',
                        variant: 'soft',
                        onClick: () => openCreate('expense'),
                    },
                ]"
            />

            <div v-else class="space-y-6">
                <div class="space-y-4">
                    <div class="flex flex-col gap-2 sm:flex-row">
                        <UInput
                            v-model="expenseSearch"
                            icon="i-lucide-search"
                            placeholder="Search expenses..."
                            aria-label="Search expenses"
                            class="min-w-0 flex-1"
                        />
                        <div class="flex flex-wrap gap-2">
                            <USelect
                                v-if="hasPausedExpenses"
                                v-model="expenseStatus"
                                :items="expenseStatusOptions"
                                aria-label="Filter expenses by status"
                                class="min-w-36 flex-1 sm:w-36 sm:flex-none"
                            />
                            <USelect
                                v-model="expenseSort"
                                :items="expenseSortOptions"
                                aria-label="Sort expenses"
                                class="min-w-36 flex-1 sm:w-48 sm:flex-none"
                            />
                        </div>
                    </div>

                    <!-- One scrollable line on phones; the negative margin lets it run to the card's edges. -->
                    <div
                        v-if="expenseCategoryPills.length > 1"
                        data-scroll-x
                        class="-mx-4 flex gap-2 overflow-x-auto px-4 py-1 sm:mx-0 sm:flex-wrap sm:px-0"
                    >
                        <UButton
                            v-for="pill in expenseCategoryPills"
                            :key="pill.value"
                            size="sm"
                            :color="expenseCategory === pill.value ? 'primary' : 'neutral'"
                            :variant="expenseCategory === pill.value ? 'soft' : 'outline'"
                            :aria-pressed="expenseCategory === pill.value"
                            class="shrink-0"
                            @click="expenseCategory = pill.value"
                        >
                            {{ pill.label }}
                            <span class="font-normal tabular-nums">{{ pill.count }}</span>
                        </UButton>
                    </div>

                    <div
                        v-if="hasActiveExpenseFilter"
                        class="flex items-center justify-between gap-2 text-sm text-muted tabular-nums"
                    >
                        <span>
                            {{ filteredExpenses.length }} of {{ expenses.length }} ·
                            {{ formatMinor(filteredExpenseTotalMinor, baseCurrency) }}/mo
                        </span>
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-rotate-ccw"
                            label="Reset"
                            @click="resetExpenseFilters"
                        />
                    </div>
                </div>

                <UEmpty
                    v-if="filteredExpenses.length === 0"
                    variant="naked"
                    icon="i-lucide-search-x"
                    title="No matching expenses"
                    description="Try another search, category, or status."
                />

                <div v-else class="divide-y divide-default">
                    <CashflowItemRow
                        v-for="item in filteredExpenses"
                        :key="item.id"
                        :item="item"
                        :base-currency="baseCurrency"
                        show-progress
                        @edit="openEdit"
                        @delete="remove"
                    />
                </div>
            </div>
        </SectionCard>

        <USlideover
            v-model:open="modalOpen"
            inset
            :title="`${editingId ? 'Edit' : 'Add'} ${form.kind === 'income' ? 'Income' : 'Expense'}`"
            description="Recurring entries are normalized to monthly equivalents for your surplus calculation."
        >
            <template #body>
                <form id="cashflow-form" class="space-y-4" @submit.prevent="save">
                    <UFormField label="Name" name="name" :error="form.errors.name">
                        <UInput
                            v-model="form.name"
                            :placeholder="
                                form.kind === 'income'
                                    ? 'e.g. Salary, Freelance, Bonus'
                                    : 'e.g. Rent, Internet, Spotify'
                            "
                            class="w-full"
                            required
                        />
                    </UFormField>

                    <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <UFormField label="Amount" name="amount_minor" :error="form.errors.amount_minor">
                            <UInput
                                v-model="amountInput"
                                type="number"
                                v-bind="amountInputProps(form.currency, form.amount_minor)"
                                min="0"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField label="Currency" name="currency" :error="form.errors.currency">
                            <USelect v-model="form.currency" :items="currencyOptions" class="w-full" />
                        </UFormField>
                        <UFormField label="Frequency" name="frequency" :error="form.errors.frequency">
                            <USelect v-model="form.frequency" :items="frequencyOptions" class="w-full" />
                        </UFormField>
                    </div>

                    <UFormField label="Category" hint="Optional" name="category" :error="form.errors.category">
                        <UInput
                            v-model="form.category"
                            :placeholder="
                                form.kind === 'income'
                                    ? 'e.g. Salary, Freelance, Dividends'
                                    : 'e.g. Housing, Subscriptions, Utilities'
                            "
                            class="w-full"
                        />
                    </UFormField>

                    <USwitch
                        v-model="form.is_active"
                        label="Active"
                        description="Counts toward your monthly surplus."
                    />
                </form>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="modalOpen = false" />
                <UButton type="submit" form="cashflow-form" :loading="form.processing" label="Save" />
            </template>
        </USlideover>

        <ConfirmModal
            v-model:open="deleteModalOpen"
            :title="`Delete ${deleteTarget?.kind === 'income' ? 'Income' : 'Expense'}`"
            :description="`Are you sure you want to delete &quot;${deleteTarget?.name ?? ''}&quot;? This action cannot be undone.`"
            confirm-label="Delete"
            :loading="deletingItem"
            @confirm="confirmDelete"
        />
    </AppLayout>
</template>
