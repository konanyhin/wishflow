<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { SavingsAccount, SharedAuth } from '@/types';

const props = defineProps<{
    accounts: SavingsAccount[];
    totalBaseMinor: number;
    totalDisplayMinor: number;
}>();

const page = usePage();
const auth = computed(() => page.props.auth as SharedAuth);
const household = computed(() => auth.value.currentHousehold);
const baseCurrency = computed(() => household.value?.base_currency ?? 'USD');
const displayCurrency = computed(() => household.value?.display_currency ?? 'EUR');

const modalOpen = ref(false);
const editingId = ref<string | null>(null);
const balanceInput = ref('0.00');

const form = useForm({
    name: '',
    currency: 'USD',
    balance_minor: 0,
    account_type: 'bank' as 'bank' | 'cash' | 'piggybank' | 'investment',
    include_in_total: true,
});

function resetForm() {
    editingId.value = null;
    form.clearErrors();
    form.name = '';
    form.currency = baseCurrency.value;
    form.balance_minor = 0;
    form.account_type = 'bank';
    form.include_in_total = true;
    balanceInput.value = '0.00';
}

function openCreate() {
    resetForm();
    modalOpen.value = true;
}

function openEdit(acc: SavingsAccount) {
    editingId.value = acc.id;
    form.clearErrors();
    form.name = acc.name;
    form.currency = acc.currency;
    form.balance_minor = acc.balance_minor;
    form.account_type = acc.account_type;
    form.include_in_total = acc.include_in_total;
    balanceInput.value = minorToInput(acc.balance_minor);
    modalOpen.value = true;
}

function save() {
    const payload = {
        ...form.data(),
        balance_minor: parseToMinor(balanceInput.value),
    };
    if (editingId.value) {
        form.transform(() => payload).put(`/savings/${editingId.value}`, {
            onSuccess: () => {
                modalOpen.value = false;
                resetForm();
            },
        });
    } else {
        form.transform(() => payload).post('/savings', {
            onSuccess: () => {
                modalOpen.value = false;
                resetForm();
            },
        });
    }
}

const adjustModalOpen = ref(false);
const adjustTarget = ref<SavingsAccount | null>(null);
const deltaInput = ref('');

function openAdjust(acc: SavingsAccount) {
    adjustTarget.value = acc;
    deltaInput.value = '';
    adjustModalOpen.value = true;
}

function submitAdjust(sign: 1 | -1) {
    if (!adjustTarget.value) return;
    const minor = Math.abs(parseToMinor(deltaInput.value)) * sign;
    if (minor === 0) return;
    router.post(
        `/savings/${adjustTarget.value.id}/adjust`,
        { delta_minor: minor },
        {
            onSuccess: () => {
                adjustModalOpen.value = false;
                adjustTarget.value = null;
                deltaInput.value = '';
            },
        },
    );
}

const deleteTarget = ref<SavingsAccount | null>(null);
const deletingAccount = ref(false);
const deleteModalOpen = computed({
    get: () => deleteTarget.value !== null,
    set: (open: boolean) => {
        if (!open) deleteTarget.value = null;
    },
});

function remove(acc: SavingsAccount) {
    deleteTarget.value = acc;
}

function confirmDelete() {
    if (!deleteTarget.value) return;
    deletingAccount.value = true;
    router.delete(`/savings/${deleteTarget.value.id}`, {
        preserveScroll: true,
        onFinish: () => {
            deletingAccount.value = false;
            deleteTarget.value = null;
        },
    });
}

const currencyOptions = computed(() =>
    (auth.value.currencies?.length ? auth.value.currencies : CURRENCIES).map((c) => ({ label: c, value: c })),
);
const typeOptions = [
    { label: 'Bank Account', value: 'bank' },
    { label: 'Cash', value: 'cash' },
    { label: 'Piggybank / Pot', value: 'piggybank' },
    { label: 'Investment', value: 'investment' },
];

function accountMenuItems(acc: SavingsAccount): DropdownMenuItem[][] {
    return [
        [
            {
                label: 'Deposit / Withdraw',
                icon: 'i-lucide-arrow-left-right',
                onSelect: () => openAdjust(acc),
            },
            {
                label: 'Edit account',
                icon: 'i-lucide-pencil',
                onSelect: () => openEdit(acc),
            },
        ],
        [
            {
                label: 'Delete account',
                icon: 'i-lucide-trash-2',
                color: 'error',
                onSelect: () => remove(acc),
            },
        ],
    ];
}

function accountTypeLabel(type: SavingsAccount['account_type']): string {
    return typeOptions.find((t) => t.value === type)?.label ?? type;
}
</script>

<template>
    <AppLayout title="Savings">
        <Head title="Savings" />

        <template #actions>
            <UButton size="md" color="primary" icon="i-lucide-plus" label="Add Account" @click="openCreate" />
        </template>

        <UCard>
            <div class="flex flex-col sm:flex-row sm:items-baseline justify-between gap-4">
                <div>
                    <p class="text-sm font-medium text-muted">Total Household Savings</p>
                    <p class="mt-1.5 text-3xl sm:text-4xl font-semibold tracking-tight tabular-nums text-primary">
                        {{ formatMinor(props.totalBaseMinor, baseCurrency) }}
                    </p>
                </div>
                <div class="sm:text-right pt-3 sm:pt-0 border-t sm:border-t-0 border-default">
                    <p class="text-sm font-medium text-muted">Equivalent in {{ displayCurrency }}</p>
                    <p class="mt-1.5 text-xl sm:text-2xl font-semibold text-highlighted tabular-nums">
                        {{ formatMinor(props.totalDisplayMinor, displayCurrency) }}
                    </p>
                </div>
            </div>
        </UCard>

        <UEmpty
            v-if="props.accounts.length === 0"
            icon="i-lucide-piggy-bank"
            title="No savings accounts yet"
            description="Track bank accounts, cash, or savings pots in any currency."
            :actions="[{ label: 'Add your first account', icon: 'i-lucide-plus', onClick: openCreate }]"
        />

        <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            <UCard
                v-for="acc in props.accounts"
                :key="acc.id"
                class="flex flex-col h-full"
                :ui="{ body: 'flex-1 flex flex-col' }"
            >
                <div class="flex items-start justify-between gap-2">
                    <div class="min-w-0">
                        <h2 class="text-base sm:text-lg font-semibold text-highlighted truncate">{{ acc.name }}</h2>
                        <div class="flex items-center gap-1.5 flex-wrap mt-1.5">
                            <UBadge size="sm" color="neutral" variant="subtle">
                                {{ accountTypeLabel(acc.account_type) }}
                            </UBadge>
                            <UBadge v-if="!acc.include_in_total" size="sm" color="warning" variant="subtle">
                                Excluded
                            </UBadge>
                        </div>
                    </div>
                    <UDropdownMenu :items="accountMenuItems(acc)">
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-ellipsis-vertical"
                            aria-label="Account actions"
                        />
                    </UDropdownMenu>
                </div>

                <p class="mt-5 text-2xl sm:text-3xl font-semibold tracking-tight text-highlighted tabular-nums">
                    {{ formatMinor(acc.balance_minor, acc.currency) }}
                </p>
                <p v-if="acc.currency !== baseCurrency && acc.base_minor !== undefined" class="text-sm text-muted mt-1">
                    ≈ {{ formatMinor(acc.base_minor, baseCurrency) }}
                </p>

                <div class="mt-auto pt-5">
                    <div class="pt-4 border-t border-default">
                        <UButton
                            size="md"
                            variant="soft"
                            color="primary"
                            block
                            icon="i-lucide-arrow-left-right"
                            label="Deposit / Withdraw"
                            @click="openAdjust(acc)"
                        />
                    </div>
                </div>
            </UCard>
        </div>

        <!-- Account Slideover -->
        <USlideover
            v-model:open="modalOpen"
            inset
            :title="editingId ? 'Edit Savings Account' : 'New Savings Account'"
            description="Track bank accounts, cash stashes, or investment pots in any supported currency."
        >
            <template #body>
                <form id="savings-form" class="space-y-5" @submit.prevent="save">
                    <UFormField label="Account Name" name="name" :error="form.errors.name">
                        <UInput
                            v-model="form.name"
                            size="md"
                            placeholder="e.g. Main Savings, USD Cash"
                            class="w-full"
                            required
                        />
                    </UFormField>
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                        <UFormField label="Balance" name="balance_minor" :error="form.errors.balance_minor">
                            <UInput
                                v-model="balanceInput"
                                type="number"
                                step="0.01"
                                size="md"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField label="Currency" name="currency" :error="form.errors.currency">
                            <USelect v-model="form.currency" :items="currencyOptions" size="md" class="w-full" />
                        </UFormField>
                    </div>
                    <UFormField label="Type" name="account_type" :error="form.errors.account_type">
                        <USelect v-model="form.account_type" :items="typeOptions" size="md" class="w-full" />
                    </UFormField>
                    <USwitch v-model="form.include_in_total" size="md" label="Include in waterfall savings total" />
                </form>
            </template>
            <template #footer>
                <div class="flex justify-end gap-2 w-full">
                    <UButton variant="ghost" color="neutral" size="md" label="Cancel" @click="modalOpen = false" />
                    <UButton
                        type="submit"
                        form="savings-form"
                        color="primary"
                        size="md"
                        :loading="form.processing"
                        label="Save"
                    />
                </div>
            </template>
        </USlideover>

        <!-- Quick Adjust Modal -->
        <UModal v-model:open="adjustModalOpen" :title="`Adjust ${adjustTarget?.name ?? ''}`">
            <template #body>
                <div class="space-y-4">
                    <UFormField :label="`Amount (${adjustTarget?.currency ?? ''})`">
                        <UInput
                            v-model="deltaInput"
                            type="number"
                            step="0.01"
                            min="0"
                            size="md"
                            placeholder="100.00"
                            class="w-full"
                            autofocus
                        />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton
                            variant="ghost"
                            color="neutral"
                            size="md"
                            label="Cancel"
                            @click="adjustModalOpen = false"
                        />
                        <UButton
                            color="error"
                            variant="soft"
                            size="md"
                            icon="i-lucide-minus"
                            label="Withdraw"
                            @click="submitAdjust(-1)"
                        />
                        <UButton
                            color="success"
                            size="md"
                            icon="i-lucide-plus"
                            label="Deposit"
                            @click="submitAdjust(1)"
                        />
                    </div>
                </div>
            </template>
        </UModal>
        <ConfirmModal
            v-model:open="deleteModalOpen"
            title="Delete Savings Account"
            :description="`Are you sure you want to delete savings account &quot;${deleteTarget?.name ?? ''}&quot;? This action cannot be undone.`"
            confirm-label="Delete"
            :loading="deletingAccount"
            @confirm="confirmDelete"
        />
    </AppLayout>
</template>
