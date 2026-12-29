<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { SavingsAccount, SharedAuth } from '@/types';

const props = defineProps<{
    accounts: SavingsAccount[];
    totalBaseMinor: number;
    totalDisplayMinor: number;
}>();

const page = usePage();
const household = computed(() => (page.props.auth as SharedAuth).currentHousehold);
const baseCurrency = computed(() => household.value?.base_currency ?? 'PLN');
const displayCurrency = computed(() => household.value?.display_currency ?? 'USD');

const modalOpen = ref(false);
const editingId = ref<string | null>(null);
const balanceInput = ref('0.00');

const form = useForm({
    name: '',
    currency: 'PLN',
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

function remove(acc: SavingsAccount) {
    if (confirm(`Delete savings account "${acc.name}"?`)) {
        router.delete(`/savings/${acc.id}`);
    }
}

const currencyOptions = CURRENCIES.map((c) => ({ label: c, value: c }));
const typeOptions = [
    { label: 'Bank Account', value: 'bank' },
    { label: 'Cash', value: 'cash' },
    { label: 'Piggybank / Pot', value: 'piggybank' },
    { label: 'Investment', value: 'investment' },
];
</script>

<template>
    <AppLayout title="Savings">
        <Head title="Savings" />

        <template #actions>
            <UButton
                size="sm"
                variant="outline"
                color="neutral"
                icon="i-lucide-plus"
                label="Add Account"
                @click="openCreate"
            />
        </template>

        <UCard>
            <div class="flex flex-wrap items-baseline justify-between gap-4">
                <div>
                    <p class="text-sm text-muted">Total Household Savings</p>
                    <p class="mt-1.5 text-3xl font-semibold tracking-tight tabular-nums text-primary">
                        {{ formatMinor(props.totalBaseMinor, baseCurrency) }}
                    </p>
                </div>
                <div class="text-right">
                    <p class="text-sm text-muted">Equivalent in {{ displayCurrency }}</p>
                    <p class="mt-1.5 text-xl font-medium text-highlighted tabular-nums">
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
            <UCard v-for="acc in props.accounts" :key="acc.id">
                <div class="flex items-start justify-between gap-2">
                    <div class="min-w-0">
                        <h3 class="text-base font-semibold text-highlighted truncate">{{ acc.name }}</h3>
                        <div class="flex items-center gap-1.5 mt-1.5">
                            <UBadge size="xs" color="neutral" variant="subtle">{{ acc.account_type }}</UBadge>
                            <UBadge v-if="!acc.include_in_total" size="xs" color="warning" variant="soft">
                                Excluded
                            </UBadge>
                        </div>
                    </div>
                    <div class="flex items-center gap-1 shrink-0">
                        <UButton
                            size="xs"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-pencil"
                            aria-label="Edit account"
                            @click="openEdit(acc)"
                        />
                        <UButton
                            size="xs"
                            variant="ghost"
                            color="error"
                            icon="i-lucide-trash-2"
                            aria-label="Delete account"
                            @click="remove(acc)"
                        />
                    </div>
                </div>

                <p class="mt-5 text-2xl font-semibold tracking-tight text-highlighted tabular-nums">
                    {{ formatMinor(acc.balance_minor, acc.currency) }}
                </p>
                <p v-if="acc.currency !== baseCurrency && acc.base_minor !== undefined" class="text-xs text-muted mt-1">
                    ≈ {{ formatMinor(acc.base_minor, baseCurrency) }}
                </p>

                <div class="mt-5 pt-4 border-t border-default">
                    <UButton
                        size="sm"
                        variant="soft"
                        color="primary"
                        block
                        icon="i-lucide-plus-minus"
                        label="Deposit / Withdraw"
                        @click="openAdjust(acc)"
                    />
                </div>
            </UCard>
        </div>

        <!-- Account Modal -->
        <UModal v-model:open="modalOpen" :title="editingId ? 'Edit Savings Account' : 'New Savings Account'">
            <template #body>
                <form class="space-y-4" @submit.prevent="save">
                    <UFormField label="Account Name" name="name" :error="form.errors.name">
                        <UInput v-model="form.name" placeholder="e.g. Main Savings, USD Cash" class="w-full" required />
                    </UFormField>
                    <div class="grid grid-cols-2 gap-3">
                        <UFormField label="Balance" name="balance_minor">
                            <UInput v-model="balanceInput" type="number" step="0.01" class="w-full" required />
                        </UFormField>
                        <UFormField label="Currency" name="currency">
                            <USelect v-model="form.currency" :items="currencyOptions" class="w-full" />
                        </UFormField>
                    </div>
                    <UFormField label="Type" name="account_type">
                        <USelect v-model="form.account_type" :items="typeOptions" class="w-full" />
                    </UFormField>
                    <USwitch v-model="form.include_in_total" label="Include in waterfall savings total" />
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="modalOpen = false" />
                        <UButton type="submit" color="primary" :loading="form.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>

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
                            placeholder="100.00"
                            class="w-full"
                            autofocus
                        />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton
                            color="error"
                            variant="soft"
                            icon="i-lucide-minus"
                            label="Withdraw"
                            @click="submitAdjust(-1)"
                        />
                        <UButton color="success" icon="i-lucide-plus" label="Deposit" @click="submitAdjust(1)" />
                    </div>
                </div>
            </template>
        </UModal>
    </AppLayout>
</template>
