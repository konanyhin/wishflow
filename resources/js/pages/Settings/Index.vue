<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { useClipboard } from '@vueuse/core';
import { computed, ref, watch } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES } from '@/lib/money';
import type { ExchangeRate, SharedAuth } from '@/types';

const props = defineProps<{
    rates: ExchangeRate[];
    isOwner: boolean;
    pendingTwoFactor: { qrCode: string; key: string } | null;
    recoveryCodes: string[] | null;
}>();

const page = usePage();
const auth = computed(() => page.props.auth as SharedAuth);
const household = computed(() => auth.value.currentHousehold);
const canDeleteHousehold = computed(() => props.isOwner && auth.value.households.length > 1);

const inviteUrl = computed(() => {
    const code = household.value?.invite_code ?? '';
    if (typeof window === 'undefined') return `/register?invite=${code}`;
    return `${window.location.origin}/register?invite=${code}`;
});

const { copy, copied } = useClipboard();
const { copy: copyPublicUrl, copied: copiedPublicUrl } = useClipboard();

const publicProfileForm = useForm({
    username: auth.value.user?.username ?? '',
});

const publicWishlistUrl = computed(() => {
    const slug = auth.value.user?.username ?? '';
    if (!slug) return '';
    if (typeof window === 'undefined') return `/u/${slug}`;
    return `${window.location.origin}/u/${slug}`;
});

function savePublicProfile() {
    publicProfileForm.put('/settings/public-profile');
}

const householdForm = useForm({
    name: household.value?.name ?? '',
    base_currency: household.value?.base_currency ?? 'PLN',
    display_currency: household.value?.display_currency ?? 'USD',
    secondary_currency: household.value?.secondary_currency ?? 'UAH',
});

watch(
    household,
    (h) => {
        if (!h) return;
        householdForm.name = h.name;
        householdForm.base_currency = h.base_currency;
        householdForm.display_currency = h.display_currency;
        householdForm.secondary_currency = h.secondary_currency;
    },
    { immediate: false },
);

function saveHousehold() {
    householdForm.put('/settings/household');
}

const deleteHouseholdOpen = ref(false);
const deletingHousehold = ref(false);

function confirmDeleteHousehold() {
    if (!household.value || !canDeleteHousehold.value) return;
    deletingHousehold.value = true;
    router.delete(`/settings/households/${household.value.id}`, {
        onFinish: () => {
            deletingHousehold.value = false;
            deleteHouseholdOpen.value = false;
        },
    });
}

function regenerateInvite() {
    if (confirm('Generate a new invite link? The old link will stop working.')) {
        router.post('/settings/household/invite/regenerate');
    }
}

function removeMember(memberId: number, name: string) {
    if (confirm(`Remove ${name} from this household?`)) {
        router.delete(`/settings/members/${memberId}`);
    }
}

const newHouseholdOpen = ref(false);
const newHouseholdForm = useForm({
    name: '',
    base_currency: 'PLN',
});

function resetNewHouseholdForm() {
    newHouseholdForm.clearErrors();
    newHouseholdForm.name = '';
    newHouseholdForm.base_currency = 'PLN';
}

function openNewHousehold() {
    resetNewHouseholdForm();
    newHouseholdOpen.value = true;
}

function createHousehold() {
    newHouseholdForm.post('/settings/households', {
        onSuccess: () => {
            newHouseholdOpen.value = false;
            resetNewHouseholdForm();
        },
    });
}

const rateForm = useForm({
    base_currency: 'USD',
    quote_currency: 'PLN',
    rate: '',
    is_manual: true,
});

function saveRate() {
    rateForm.post('/settings/rates', {
        onSuccess: () => {
            rateForm.clearErrors();
            rateForm.rate = '';
        },
    });
}

function refreshLiveRates() {
    router.post('/settings/rates/refresh');
}

const confirm2faForm = useForm({ code: '' });
function enable2fa() {
    router.post('/settings/two-factor');
}
function confirm2fa() {
    confirm2faForm.post('/settings/two-factor/confirm', {
        onSuccess: () => {
            confirm2faForm.clearErrors();
            confirm2faForm.code = '';
        },
    });
}
function disable2fa() {
    if (confirm('Disable two-factor authentication?')) {
        router.delete('/settings/two-factor');
    }
}

const currencyOptions = CURRENCIES.map((c) => ({ label: c, value: c }));
</script>

<template>
    <AppLayout title="Settings">
        <Head title="Settings" />

        <template #actions>
            <UButton size="md" color="primary" icon="i-lucide-plus" label="New Household" @click="openNewHousehold" />
        </template>

        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 items-stretch">
            <!-- Public Gift Wishlist -->
            <UCard class="lg:col-span-2">
                <template #header>
                    <div class="flex items-center justify-between gap-3 flex-wrap">
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Public Gift Wishlist
                            </h2>
                            <p class="text-sm text-muted mt-0.5">
                                Share a view-only gift list of items you mark as public
                            </p>
                        </div>
                        <UButton
                            v-if="publicWishlistUrl"
                            :href="publicWishlistUrl"
                            target="_blank"
                            size="md"
                            variant="soft"
                            color="primary"
                            trailing-icon="i-lucide-external-link"
                            label="Open Public Page"
                        />
                    </div>
                </template>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-5 items-end">
                    <form class="space-y-3" @submit.prevent="savePublicProfile">
                        <UFormField
                            label="Public URL Slug (/u/your-slug)"
                            name="username"
                            :error="publicProfileForm.errors.username"
                        >
                            <UFieldGroup class="w-full">
                                <UInput
                                    v-model="publicProfileForm.username"
                                    size="md"
                                    placeholder="e.g. arsenii"
                                    class="flex-1 font-mono"
                                    required
                                />
                                <UButton
                                    type="submit"
                                    size="md"
                                    color="primary"
                                    :loading="publicProfileForm.processing"
                                    label="Save"
                                />
                            </UFieldGroup>
                        </UFormField>
                    </form>

                    <div v-if="publicWishlistUrl" class="space-y-1.5">
                        <p class="text-sm font-medium text-default">Shareable link</p>
                        <UFieldGroup class="w-full">
                            <UInput
                                :model-value="publicWishlistUrl"
                                readonly
                                size="md"
                                class="flex-1 font-mono text-sm"
                            />
                            <UButton
                                size="md"
                                color="neutral"
                                variant="outline"
                                :icon="copiedPublicUrl ? 'i-lucide-check' : 'i-lucide-copy'"
                                :label="copiedPublicUrl ? 'Copied' : 'Copy'"
                                @click="copyPublicUrl(publicWishlistUrl)"
                            />
                        </UFieldGroup>
                    </div>
                </div>
            </UCard>

            <!-- Household Settings -->
            <UCard>
                <template #header>
                    <div>
                        <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                            Household Currencies & Name
                        </h2>
                        <p class="text-sm text-muted mt-0.5">Configure base and display currencies</p>
                    </div>
                </template>
                <form class="space-y-4" @submit.prevent="saveHousehold">
                    <UFormField label="Household Name" name="name" :error="householdForm.errors.name">
                        <UInput v-model="householdForm.name" size="md" :disabled="!props.isOwner" class="w-full" />
                    </UFormField>
                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                        <UFormField label="Base">
                            <USelect
                                v-model="householdForm.base_currency"
                                :items="currencyOptions"
                                size="md"
                                :disabled="!props.isOwner"
                                class="w-full"
                            />
                        </UFormField>
                        <UFormField label="Display">
                            <USelect
                                v-model="householdForm.display_currency"
                                :items="currencyOptions"
                                size="md"
                                :disabled="!props.isOwner"
                                class="w-full"
                            />
                        </UFormField>
                        <UFormField label="Secondary">
                            <USelect
                                v-model="householdForm.secondary_currency"
                                :items="currencyOptions"
                                size="md"
                                :disabled="!props.isOwner"
                                class="w-full"
                            />
                        </UFormField>
                    </div>
                    <div v-if="props.isOwner" class="flex flex-wrap items-center justify-between gap-3 pt-2">
                        <UButton
                            type="submit"
                            color="primary"
                            size="md"
                            :loading="householdForm.processing"
                            label="Save Household"
                        />
                        <UTooltip
                            :text="
                                canDeleteHousehold
                                    ? 'Permanently delete this household'
                                    : 'You must keep at least one household'
                            "
                        >
                            <UButton
                                type="button"
                                color="error"
                                variant="soft"
                                size="md"
                                icon="i-lucide-trash-2"
                                :disabled="!canDeleteHousehold"
                                label="Delete Household"
                                @click="deleteHouseholdOpen = true"
                            />
                        </UTooltip>
                    </div>
                </form>
            </UCard>

            <!-- Household Members & Invite Link -->
            <UCard>
                <template #header>
                    <div>
                        <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                            Household Members & Invite Link
                        </h2>
                        <p class="text-sm text-muted mt-0.5">Share a private link — no email server required</p>
                    </div>
                </template>

                <div class="space-y-4">
                    <div class="flex items-center gap-2">
                        <UFieldGroup class="flex-1 min-w-0">
                            <UInput :model-value="inviteUrl" readonly size="md" class="flex-1 font-mono text-sm" />
                            <UButton
                                size="md"
                                color="neutral"
                                variant="outline"
                                :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
                                :label="copied ? 'Copied' : 'Copy'"
                                @click="copy(inviteUrl)"
                            />
                        </UFieldGroup>
                        <UTooltip v-if="props.isOwner" text="Regenerate invite link">
                            <UButton
                                size="md"
                                color="neutral"
                                variant="ghost"
                                icon="i-lucide-refresh-cw"
                                aria-label="Regenerate invite link"
                                @click="regenerateInvite"
                            />
                        </UTooltip>
                    </div>

                    <div class="divide-y divide-default pt-1">
                        <div v-for="m in auth.members" :key="m.id" class="py-3 flex items-center justify-between gap-3">
                            <div class="min-w-0">
                                <p class="text-base font-medium text-highlighted truncate">{{ m.name }}</p>
                                <p class="text-sm text-muted truncate">{{ m.email }}</p>
                            </div>
                            <div class="flex items-center gap-2 shrink-0">
                                <UBadge size="sm" :color="m.role === 'owner' ? 'primary' : 'neutral'" variant="subtle">
                                    {{ m.role }}
                                </UBadge>
                                <UButton
                                    v-if="props.isOwner && m.id !== auth.user?.id"
                                    size="sm"
                                    variant="ghost"
                                    color="error"
                                    icon="i-lucide-user-minus"
                                    aria-label="Remove member"
                                    @click="removeMember(m.id, m.name)"
                                />
                            </div>
                        </div>
                    </div>
                </div>
            </UCard>

            <!-- Exchange Rates -->
            <UCard>
                <template #header>
                    <div class="flex items-center justify-between gap-3 flex-wrap">
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Exchange Rates
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Auto-synced daily from NBP with offline fallback</p>
                        </div>
                        <UButton
                            size="sm"
                            variant="soft"
                            color="primary"
                            icon="i-lucide-refresh-cw"
                            label="Refresh Live"
                            @click="refreshLiveRates"
                        />
                    </div>
                </template>

                <div class="space-y-4">
                    <div class="divide-y divide-default">
                        <div
                            v-for="r in props.rates"
                            :key="r.id"
                            class="py-3 flex items-center justify-between text-sm sm:text-base"
                        >
                            <span class="font-medium text-highlighted">
                                {{ r.base_currency }} → {{ r.quote_currency }}
                            </span>
                            <div class="flex items-center gap-2">
                                <span class="font-mono tabular-nums text-default">{{ r.rate }}</span>
                                <UBadge size="sm" :color="r.is_manual ? 'warning' : 'neutral'" variant="soft">
                                    {{ r.is_manual ? 'manual' : 'auto' }}
                                </UBadge>
                            </div>
                        </div>
                    </div>

                    <form class="pt-4 border-t border-default space-y-3" @submit.prevent="saveRate">
                        <p class="text-sm font-medium text-default">Pin or override a rate</p>
                        <div class="grid grid-cols-3 gap-2">
                            <USelect v-model="rateForm.base_currency" :items="currencyOptions" size="md" />
                            <USelect v-model="rateForm.quote_currency" :items="currencyOptions" size="md" />
                            <UInput v-model="rateForm.rate" size="md" placeholder="4.11" required />
                        </div>
                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <USwitch v-model="rateForm.is_manual" size="md" label="Pin manual (skip auto-sync)" />
                            <UButton
                                type="submit"
                                size="md"
                                color="primary"
                                :loading="rateForm.processing"
                                label="Save Rate"
                            />
                        </div>
                    </form>
                </div>
            </UCard>

            <!-- Security / 2FA -->
            <UCard>
                <template #header>
                    <div>
                        <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                            Two-Factor Authentication
                        </h2>
                        <p class="text-sm text-muted mt-0.5">Optional TOTP protection for your account</p>
                    </div>
                </template>

                <div v-if="auth.user?.has_two_factor" class="space-y-4">
                    <UAlert
                        color="success"
                        variant="subtle"
                        icon="i-lucide-shield-check"
                        title="2FA is enabled on your account"
                    />
                    <div
                        v-if="props.recoveryCodes?.length"
                        class="p-3 rounded-lg bg-elevated font-mono text-sm grid grid-cols-2 gap-1.5"
                    >
                        <span v-for="code in props.recoveryCodes" :key="code">{{ code }}</span>
                    </div>
                    <UButton color="error" variant="soft" size="md" label="Disable 2FA" @click="disable2fa" />
                </div>

                <div v-else-if="props.pendingTwoFactor" class="space-y-4">
                    <p class="text-sm text-muted">
                        Scan this QR code with your authenticator app, then enter the 6-digit code:
                    </p>
                    <div class="bg-white p-3 rounded-lg inline-block" v-html="props.pendingTwoFactor.qrCode" />
                    <p class="text-xs font-mono text-muted">Setup key: {{ props.pendingTwoFactor.key }}</p>
                    <form class="flex gap-2" @submit.prevent="confirm2fa">
                        <UInput v-model="confirm2faForm.code" size="md" placeholder="000000" class="flex-1" required />
                        <UButton
                            type="submit"
                            size="md"
                            color="primary"
                            :loading="confirm2faForm.processing"
                            label="Confirm"
                        />
                    </form>
                </div>

                <div v-else class="space-y-4">
                    <p class="text-sm text-muted leading-relaxed">
                        Protect your household finances with an authenticator app such as Google Authenticator,
                        1Password, or Authy.
                    </p>
                    <UButton
                        color="primary"
                        variant="soft"
                        size="md"
                        icon="i-lucide-shield"
                        label="Enable Two-Factor Auth"
                        @click="enable2fa"
                    />
                </div>
            </UCard>
        </div>

        <!-- New Household Modal -->
        <UModal v-model:open="newHouseholdOpen" title="Create New Household">
            <template #body>
                <form class="space-y-4" @submit.prevent="createHousehold">
                    <UFormField label="Household Name" name="name">
                        <UInput
                            v-model="newHouseholdForm.name"
                            size="md"
                            placeholder="e.g. Personal, Vacation Fund"
                            class="w-full"
                            required
                        />
                    </UFormField>
                    <UFormField label="Base Currency" name="base_currency">
                        <USelect
                            v-model="newHouseholdForm.base_currency"
                            :items="currencyOptions"
                            size="md"
                            class="w-full"
                        />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton
                            variant="ghost"
                            color="neutral"
                            size="md"
                            label="Cancel"
                            @click="newHouseholdOpen = false"
                        />
                        <UButton
                            type="submit"
                            color="primary"
                            size="md"
                            :loading="newHouseholdForm.processing"
                            label="Create"
                        />
                    </div>
                </form>
            </template>
        </UModal>
        <!-- Delete Household Confirmation Modal -->
        <UModal v-model:open="deleteHouseholdOpen" title="Delete Household">
            <template #body>
                <div class="space-y-3 text-sm text-default">
                    <p>
                        Are you sure you want to permanently delete
                        <strong class="text-highlighted">{{ household?.name }}</strong>?
                    </p>
                    <p class="text-muted">
                        This removes all wishlist groups, items, recurring cash flows, savings accounts, exchange rates,
                        and activity history in this household. This action cannot be undone.
                    </p>
                </div>
            </template>
            <template #footer>
                <div class="flex justify-end gap-2 w-full">
                    <UButton
                        variant="ghost"
                        color="neutral"
                        size="md"
                        label="Cancel"
                        @click="deleteHouseholdOpen = false"
                    />
                    <UButton
                        color="error"
                        size="md"
                        icon="i-lucide-trash-2"
                        :loading="deletingHousehold"
                        label="Delete Household"
                        @click="confirmDeleteHousehold"
                    />
                </div>
            </template>
        </UModal>
    </AppLayout>
</template>
