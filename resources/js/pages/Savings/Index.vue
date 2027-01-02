<script setup lang="ts">
import { router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { computed, ref, useTemplateRef } from 'vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import SectionCard from '@/components/SectionCard.vue';
import StatCard from '@/components/StatCard.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, amountInputProps, formatMinor, minorToInput, parseToMinor, wrappable } from '@/lib/money';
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

const excludedCount = computed(() => props.accounts.filter((acc) => !acc.include_in_total).length);

const modalOpen = ref(false);
const editingId = ref<string | null>(null);
// A balance may be negative, but without a `min` browsers count steps from the current value and accept any fraction.
const LOWEST_BALANCE = -1_000_000_000_000;
const balanceInput = ref('0');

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
    balanceInput.value = minorToInput(0, baseCurrency.value);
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
    balanceInput.value = minorToInput(acc.balance_minor, acc.currency);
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
const adjustForm = useTemplateRef<HTMLFormElement>('adjustForm');
const deltaInput = ref('');

function openAdjust(acc: SavingsAccount) {
    adjustTarget.value = acc;
    deltaInput.value = '';
    adjustModalOpen.value = true;
}

function submitAdjust(sign: 1 | -1) {
    if (!adjustTarget.value || !adjustForm.value?.reportValidity()) return;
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

const accountTypeIcons: Record<SavingsAccount['account_type'], string> = {
    bank: 'i-lucide-landmark',
    cash: 'i-lucide-banknote',
    piggybank: 'i-lucide-piggy-bank',
    investment: 'i-lucide-trending-up',
};

function shareOfTotal(acc: SavingsAccount): number {
    if (props.totalBaseMinor <= 0) return 0;
    return Math.min(100, Math.max(0, ((acc.base_minor ?? 0) / props.totalBaseMinor) * 100));
}

function shareLabel(acc: SavingsAccount): string {
    const share = shareOfTotal(acc);
    return share > 0 && share < 1 ? '<1% of total' : `${Math.round(share)}% of total`;
}
</script>

<template>
    <AppLayout
        title="Savings"
        heading="Savings Accounts"
        description="Keep every balance in one place, in any currency"
    >
        <template #actions>
            <UButton icon="i-lucide-plus" label="Add Account" @click="openCreate" />
        </template>

        <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
            <StatCard
                label="Total Savings"
                :value="formatMinor(props.totalBaseMinor, baseCurrency)"
                subtitle="Funds your wishlist queue"
                icon="i-lucide-piggy-bank"
                tone="primary"
                highlight
            />
            <StatCard
                :label="`Equivalent in ${displayCurrency}`"
                :value="formatMinor(props.totalDisplayMinor, displayCurrency)"
                subtitle="At the household rate"
                icon="i-lucide-arrow-left-right"
            />
            <StatCard
                label="Accounts"
                :value="String(props.accounts.length)"
                :subtitle="excludedCount > 0 ? `${excludedCount} excluded from the total` : 'All included in the total'"
                icon="i-lucide-landmark"
            />
        </div>

        <SectionCard title="Your Accounts" description="Record deposits and withdrawals as they happen">
            <UEmpty
                v-if="props.accounts.length === 0"
                variant="naked"
                icon="i-lucide-piggy-bank"
                title="No savings accounts yet"
                description="Track bank accounts, cash, or savings pots in any currency."
                :actions="[{ label: 'Add Account', icon: 'i-lucide-plus', variant: 'soft', onClick: openCreate }]"
            />

            <div v-else class="divide-y divide-default">
                <div
                    v-for="acc in props.accounts"
                    :key="acc.id"
                    class="flex items-start gap-3 py-4 first:pt-0 last:pb-0"
                >
                    <UAvatar :icon="accountTypeIcons[acc.account_type]" size="lg" class="rounded-lg" />

                    <div class="min-w-0 flex-1 space-y-2">
                        <div class="flex flex-wrap items-baseline gap-x-3">
                            <h3
                                class="min-w-0 flex-1 basis-40 truncate text-base font-medium text-highlighted"
                                :title="acc.name"
                            >
                                {{ acc.name }}
                            </h3>
                            <span class="text-base font-semibold text-highlighted tabular-nums">
                                {{ wrappable(formatMinor(acc.balance_minor, acc.currency)) }}
                            </span>
                        </div>

                        <div
                            class="flex min-h-6 flex-wrap items-center gap-x-3 gap-y-2 text-sm text-muted tabular-nums"
                        >
                            <UBadge v-if="!acc.include_in_total" color="info">Excluded</UBadge>
                            <span>{{ accountTypeLabel(acc.account_type) }}</span>
                            <span v-if="acc.currency !== baseCurrency && acc.base_minor !== undefined">
                                ≈ {{ formatMinor(acc.base_minor, baseCurrency) }}
                            </span>
                            <span v-if="acc.include_in_total" class="sm:ms-auto">{{ shareLabel(acc) }}</span>
                        </div>

                        <UProgress v-if="acc.include_in_total" :model-value="shareOfTotal(acc)" size="sm" />
                    </div>

                    <div class="-me-1.5 flex shrink-0 items-center gap-1">
                        <UTooltip text="Deposit / Withdraw">
                            <UButton
                                size="sm"
                                variant="soft"
                                icon="i-lucide-arrow-left-right"
                                :aria-label="`Deposit or withdraw: ${acc.name}`"
                                class="max-sm:hidden"
                                @click="openAdjust(acc)"
                            />
                        </UTooltip>
                        <UDropdownMenu :items="accountMenuItems(acc)">
                            <UButton
                                size="sm"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-ellipsis-vertical"
                                :aria-label="`Account actions for ${acc.name}`"
                            />
                        </UDropdownMenu>
                    </div>
                </div>
            </div>
        </SectionCard>

        <USlideover
            v-model:open="modalOpen"
            inset
            :title="editingId ? 'Edit Savings Account' : 'Add Savings Account'"
            description="Track bank accounts, cash stashes, or investment pots in any supported currency."
        >
            <template #body>
                <form id="savings-form" class="space-y-4" @submit.prevent="save">
                    <UFormField label="Account Name" name="name" :error="form.errors.name">
                        <UInput v-model="form.name" placeholder="e.g. Main Savings, USD Cash" class="w-full" required />
                    </UFormField>
                    <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                        <UFormField label="Balance" name="balance_minor" :error="form.errors.balance_minor">
                            <UInput
                                v-model="balanceInput"
                                type="number"
                                v-bind="amountInputProps(form.currency, form.balance_minor)"
                                :min="LOWEST_BALANCE"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField label="Currency" name="currency" :error="form.errors.currency">
                            <USelect v-model="form.currency" :items="currencyOptions" class="w-full" />
                        </UFormField>
                    </div>
                    <UFormField label="Type" name="account_type" :error="form.errors.account_type">
                        <USelect v-model="form.account_type" :items="typeOptions" class="w-full" />
                    </UFormField>
                    <USwitch
                        v-model="form.include_in_total"
                        label="Include in savings total"
                        description="Counts toward funding your wishlist queue."
                    />
                </form>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="modalOpen = false" />
                <UButton type="submit" form="savings-form" :loading="form.processing" label="Save" />
            </template>
        </USlideover>

        <UModal
            v-model:open="adjustModalOpen"
            title="Deposit / Withdraw"
            :description="`Change the balance of ${adjustTarget?.name ?? 'this account'}.`"
        >
            <template #body>
                <form id="adjust-form" ref="adjustForm" class="space-y-4" @submit.prevent="submitAdjust(1)">
                    <UFormField :label="`Amount (${adjustTarget?.currency ?? ''})`" name="delta_minor">
                        <UInput
                            v-model="deltaInput"
                            type="number"
                            v-bind="amountInputProps(adjustTarget?.currency ?? baseCurrency)"
                            min="0"
                            class="w-full"
                            autofocus
                        />
                    </UFormField>
                </form>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="adjustModalOpen = false" />
                <UButton variant="outline" color="neutral" label="Withdraw" @click="submitAdjust(-1)" />
                <UButton type="submit" form="adjust-form" label="Deposit" />
            </template>
        </UModal>

        <ConfirmModal
            v-model:open="deleteModalOpen"
            title="Delete Savings Account"
            :description="`Are you sure you want to delete &quot;${deleteTarget?.name ?? ''}&quot;? This action cannot be undone.`"
            confirm-label="Delete"
            :loading="deletingAccount"
            @confirm="confirmDelete"
        />
    </AppLayout>
</template>
