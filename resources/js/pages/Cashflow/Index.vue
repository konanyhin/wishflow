<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { CashflowItem, SharedAuth } from '@/types';

const props = defineProps<{
    items: CashflowItem[];
    totalIncomeMinor: number;
    totalExpenseMinor: number;
    monthlySurplusMinor: number;
}>();

const page = usePage();
const baseCurrency = computed(() => (page.props.auth as SharedAuth).currentHousehold?.base_currency ?? 'PLN');

const incomes = computed(() => props.items.filter((i) => i.kind === 'income'));
const expenses = computed(() => props.items.filter((i) => i.kind === 'expense'));

const modalOpen = ref(false);
const editingId = ref<string | null>(null);
const amountInput = ref('');

const form = useForm({
    kind: 'expense' as 'income' | 'expense',
    name: '',
    amount_minor: 0,
    currency: 'PLN',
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
    amountInput.value = minorToInput(item.amount_minor);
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

function remove(item: CashflowItem) {
    if (confirm(`Delete "${item.name}"?`)) {
        router.delete(`/cashflow/${item.id}`);
    }
}

const currencyOptions = CURRENCIES.map((c) => ({ label: c, value: c }));
const frequencyOptions = [
    { label: 'Monthly', value: 'monthly' },
    { label: 'Weekly', value: 'weekly' },
    { label: 'Yearly', value: 'yearly' },
];
</script>

<template>
    <AppLayout title="Cash Flow">
        <Head title="Cash Flow" />

        <template #actions>
            <UButton
                size="sm"
                variant="outline"
                color="neutral"
                icon="i-lucide-plus"
                label="Add Income"
                @click="openCreate('income')"
            />
            <UButton
                size="sm"
                variant="soft"
                color="neutral"
                icon="i-lucide-plus"
                label="Add Expense"
                @click="openCreate('expense')"
            />
        </template>

        <!-- Summary Strip -->
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
            <UCard>
                <p class="text-sm text-muted">Monthly Income</p>
                <p class="mt-2 text-2xl font-semibold tracking-tight text-success tabular-nums">
                    {{ formatMinor(props.totalIncomeMinor, baseCurrency) }}
                </p>
            </UCard>
            <UCard>
                <p class="text-sm text-muted">Monthly Expenses</p>
                <p class="mt-2 text-2xl font-semibold tracking-tight text-highlighted tabular-nums">
                    {{ formatMinor(props.totalExpenseMinor, baseCurrency) }}
                </p>
            </UCard>
            <UCard>
                <p class="text-sm text-muted">Monthly Surplus</p>
                <p
                    class="mt-2 text-2xl font-semibold tracking-tight tabular-nums"
                    :class="props.monthlySurplusMinor < 0 ? 'text-error' : 'text-primary'"
                >
                    {{ formatMinor(props.monthlySurplusMinor, baseCurrency) }}
                </p>
            </UCard>
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-start">
            <!-- Incomes -->
            <UCard>
                <template #header>
                    <div class="flex items-center justify-between gap-3 min-h-11">
                        <div>
                            <h2 class="text-base font-semibold text-highlighted leading-snug">Recurring Income</h2>
                            <p class="text-xs text-muted mt-0.5">Regular household earnings normalized per month</p>
                        </div>
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-plus"
                            aria-label="Add income"
                            @click="openCreate('income')"
                        />
                    </div>
                </template>

                <UEmpty
                    v-if="incomes.length === 0"
                    icon="i-lucide-wallet"
                    title="No income sources yet"
                    description="Add salaries or recurring income to calculate your monthly surplus."
                    :actions="[
                        {
                            label: 'Add income',
                            icon: 'i-lucide-plus',
                            variant: 'soft',
                            onClick: () => openCreate('income'),
                        },
                    ]"
                />

                <div v-else class="divide-y divide-default">
                    <div
                        v-for="item in incomes"
                        :key="item.id"
                        class="py-3.5 first:pt-0 last:pb-0 flex items-center justify-between gap-2"
                    >
                        <div class="min-w-0">
                            <p
                                class="font-medium text-sm truncate"
                                :class="!item.is_active ? 'line-through text-muted' : 'text-highlighted'"
                            >
                                {{ item.name }}
                            </p>
                            <p class="text-xs text-muted mt-0.5">
                                {{ formatMinor(item.amount_minor, item.currency) }} / {{ item.frequency }}
                            </p>
                        </div>
                        <div class="flex items-center gap-1 shrink-0">
                            <span class="text-sm font-semibold text-highlighted tabular-nums mr-2">
                                {{ formatMinor(item.monthly_base_minor, baseCurrency) }}
                            </span>
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-pencil"
                                aria-label="Edit income"
                                @click="openEdit(item)"
                            />
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="error"
                                icon="i-lucide-trash-2"
                                aria-label="Delete income"
                                @click="remove(item)"
                            />
                        </div>
                    </div>
                </div>
            </UCard>

            <!-- Expenses -->
            <UCard>
                <template #header>
                    <div class="flex items-center justify-between gap-3 min-h-11">
                        <div>
                            <h2 class="text-base font-semibold text-highlighted leading-snug">Recurring Expenses</h2>
                            <p class="text-xs text-muted mt-0.5">Fixed monthly bills and share of household income</p>
                        </div>
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-plus"
                            aria-label="Add expense"
                            @click="openCreate('expense')"
                        />
                    </div>
                </template>

                <UEmpty
                    v-if="expenses.length === 0"
                    icon="i-lucide-receipt"
                    title="No recurring expenses yet"
                    description="Add rent, utilities, and subscriptions to see what remains for savings."
                    :actions="[
                        {
                            label: 'Add expense',
                            icon: 'i-lucide-plus',
                            variant: 'soft',
                            onClick: () => openCreate('expense'),
                        },
                    ]"
                />

                <div v-else class="divide-y divide-default">
                    <div v-for="item in expenses" :key="item.id" class="py-3.5 first:pt-0 last:pb-0 space-y-2">
                        <div class="flex items-center justify-between gap-2">
                            <div class="min-w-0">
                                <div class="flex items-center gap-2">
                                    <p
                                        class="font-medium text-sm truncate"
                                        :class="!item.is_active ? 'line-through text-muted' : 'text-highlighted'"
                                    >
                                        {{ item.name }}
                                    </p>
                                    <UBadge v-if="item.category" size="xs" color="neutral" variant="soft">
                                        {{ item.category }}
                                    </UBadge>
                                </div>
                                <p class="text-xs text-muted mt-0.5">
                                    {{ formatMinor(item.amount_minor, item.currency) }} / {{ item.frequency }} ·
                                    {{ item.pct_of_income }}% of income
                                </p>
                            </div>
                            <div class="flex items-center gap-1 shrink-0">
                                <span class="text-sm font-semibold text-highlighted tabular-nums mr-2">
                                    {{ formatMinor(item.monthly_base_minor, baseCurrency) }}
                                </span>
                                <UButton
                                    size="xs"
                                    variant="ghost"
                                    color="neutral"
                                    icon="i-lucide-pencil"
                                    aria-label="Edit expense"
                                    @click="openEdit(item)"
                                />
                                <UButton
                                    size="xs"
                                    variant="ghost"
                                    color="error"
                                    icon="i-lucide-trash-2"
                                    aria-label="Delete expense"
                                    @click="remove(item)"
                                />
                            </div>
                        </div>
                        <UProgress :model-value="Math.min(100, item.pct_of_income)" size="xs" color="neutral" />
                    </div>
                </div>
            </UCard>
        </div>

        <!-- Add/Edit Modal -->
        <UModal v-model:open="modalOpen" :title="editingId ? 'Edit Cash Flow Entry' : 'New Cash Flow Entry'">
            <template #body>
                <form class="space-y-4" @submit.prevent="save">
                    <UFormField label="Name" name="name" :error="form.errors.name">
                        <UInput v-model="form.name" placeholder="e.g. Salary, Rent, Internet" class="w-full" required />
                    </UFormField>

                    <div class="grid grid-cols-3 gap-3">
                        <UFormField label="Amount" name="amount_minor">
                            <UInput v-model="amountInput" type="number" step="0.01" min="0" class="w-full" required />
                        </UFormField>
                        <UFormField label="Currency" name="currency">
                            <USelect v-model="form.currency" :items="currencyOptions" class="w-full" />
                        </UFormField>
                        <UFormField label="Frequency" name="frequency">
                            <USelect v-model="form.frequency" :items="frequencyOptions" class="w-full" />
                        </UFormField>
                    </div>

                    <UFormField label="Category (optional)" name="category">
                        <UInput
                            v-model="form.category"
                            placeholder="Housing, Subscriptions, Utilities..."
                            class="w-full"
                        />
                    </UFormField>

                    <USwitch v-model="form.is_active" label="Active (include in monthly surplus)" />

                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="modalOpen = false" />
                        <UButton type="submit" color="primary" :loading="form.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>
    </AppLayout>
</template>
