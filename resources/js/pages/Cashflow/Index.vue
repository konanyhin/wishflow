<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
import CashflowItemRow from '@/components/CashflowItemRow.vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import StatCard from '@/components/StatCard.vue';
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
const auth = computed(() => page.props.auth as SharedAuth);
const baseCurrency = computed(() => auth.value.currentHousehold?.base_currency ?? 'USD');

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

const mobileAddMenuItems = computed<DropdownMenuItem[][]>(() => [
    [
        { label: 'Add Income', icon: 'i-lucide-trending-up', onSelect: () => openCreate('income') },
        { label: 'Add Expense', icon: 'i-lucide-receipt', onSelect: () => openCreate('expense') },
    ],
]);
</script>

<template>
    <AppLayout title="Cash Flow">
        <Head title="Cash Flow" />

        <template #actions>
            <div class="hidden sm:flex items-center gap-2">
                <UButton
                    size="md"
                    variant="outline"
                    color="neutral"
                    icon="i-lucide-plus"
                    label="Add Income"
                    @click="openCreate('income')"
                />
                <UButton
                    size="md"
                    color="primary"
                    icon="i-lucide-plus"
                    label="Add Expense"
                    @click="openCreate('expense')"
                />
            </div>
            <div class="sm:hidden">
                <UDropdownMenu :items="mobileAddMenuItems">
                    <UButton size="md" color="primary" icon="i-lucide-plus" label="Add" />
                </UDropdownMenu>
            </div>
        </template>

        <!-- Summary Strip -->
        <div class="grid grid-cols-1 lg:grid-cols-3 gap-4">
            <StatCard
                label="Monthly Income"
                :value="formatMinor(props.totalIncomeMinor, baseCurrency)"
                :subtitle="`${incomes.length} active source${incomes.length === 1 ? '' : 's'}`"
                icon="i-lucide-trending-up"
                tone="success"
                value-class="text-success"
            />
            <StatCard
                label="Monthly Expenses"
                :value="formatMinor(props.totalExpenseMinor, baseCurrency)"
                :subtitle="`${expenses.length} recurring bill${expenses.length === 1 ? '' : 's'}`"
                icon="i-lucide-receipt"
                tone="neutral"
            />
            <StatCard
                label="Monthly Surplus"
                :value="formatMinor(props.monthlySurplusMinor, baseCurrency)"
                subtitle="Available for savings & goals"
                icon="i-lucide-wallet"
                :tone="props.monthlySurplusMinor < 0 ? 'error' : 'primary'"
                :value-class="props.monthlySurplusMinor < 0 ? 'text-error' : 'text-primary'"
            />
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-start">
            <!-- Incomes -->
            <UCard>
                <template #header>
                    <div class="flex items-center justify-between gap-3">
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Recurring Income
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Regular household earnings normalized per month</p>
                        </div>
                        <UButton
                            size="sm"
                            variant="soft"
                            color="neutral"
                            icon="i-lucide-plus"
                            aria-label="Add income"
                            @click="openCreate('income')"
                        />
                    </div>
                </template>

                <UEmpty
                    variant="naked"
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
                    <CashflowItemRow
                        v-for="item in incomes"
                        :key="item.id"
                        :item="item"
                        :base-currency="baseCurrency"
                        @edit="openEdit"
                        @delete="remove"
                    />
                </div>
            </UCard>

            <!-- Expenses -->
            <UCard>
                <template #header>
                    <div class="flex items-center justify-between gap-3">
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Recurring Expenses
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Fixed monthly bills and share of household income</p>
                        </div>
                        <UButton
                            size="sm"
                            variant="soft"
                            color="neutral"
                            icon="i-lucide-plus"
                            aria-label="Add expense"
                            @click="openCreate('expense')"
                        />
                    </div>
                </template>

                <UEmpty
                    variant="naked"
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
                    <CashflowItemRow
                        v-for="item in expenses"
                        :key="item.id"
                        :item="item"
                        :base-currency="baseCurrency"
                        show-progress
                        @edit="openEdit"
                        @delete="remove"
                    />
                </div>
            </UCard>
        </div>

        <!-- Add/Edit Slideover -->
        <USlideover
            v-model:open="modalOpen"
            inset
            :title="editingId ? 'Edit Cash Flow Entry' : form.kind === 'income' ? 'Add Income' : 'Add Expense'"
            description="Recurring entries are normalized to monthly equivalents for your surplus calculation."
        >
            <template #body>
                <form id="cashflow-form" class="space-y-5" @submit.prevent="save">
                    <UFormField label="Name" name="name" :error="form.errors.name">
                        <UInput
                            v-model="form.name"
                            size="md"
                            :placeholder="
                                form.kind === 'income'
                                    ? 'e.g. Salary, Freelance, Bonus'
                                    : 'e.g. Rent, Internet, Spotify'
                            "
                            class="w-full"
                            required
                        />
                    </UFormField>

                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                        <UFormField label="Amount" name="amount_minor">
                            <UInput
                                v-model="amountInput"
                                type="number"
                                step="0.01"
                                min="0"
                                size="md"
                                placeholder="0.00"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField label="Currency" name="currency">
                            <USelect v-model="form.currency" :items="currencyOptions" size="md" class="w-full" />
                        </UFormField>
                        <UFormField label="Frequency" name="frequency">
                            <USelect v-model="form.frequency" :items="frequencyOptions" size="md" class="w-full" />
                        </UFormField>
                    </div>

                    <UFormField label="Category (optional)" name="category">
                        <UInput
                            v-model="form.category"
                            size="md"
                            :placeholder="
                                form.kind === 'income'
                                    ? 'e.g. Salary, Freelance, Dividends...'
                                    : 'e.g. Housing, Subscriptions, Utilities...'
                            "
                            class="w-full"
                        />
                    </UFormField>

                    <USwitch v-model="form.is_active" size="md" label="Active (include in monthly surplus)" />
                </form>
            </template>
            <template #footer>
                <div class="flex justify-end gap-2 w-full">
                    <UButton variant="ghost" color="neutral" size="md" label="Cancel" @click="modalOpen = false" />
                    <UButton
                        type="submit"
                        form="cashflow-form"
                        color="primary"
                        size="md"
                        :loading="form.processing"
                        label="Save"
                    />
                </div>
            </template>
        </USlideover>
        <ConfirmModal
            v-model:open="deleteModalOpen"
            title="Delete Cash Flow Item"
            :description="`Are you sure you want to delete &quot;${deleteTarget?.name ?? ''}&quot;? This action cannot be undone.`"
            confirm-label="Delete"
            :loading="deletingItem"
            @confirm="confirmDelete"
        />
    </AppLayout>
</template>
