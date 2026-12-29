<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { useClipboard } from '@vueuse/core';
import { computed, ref } from 'vue';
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

// Household settings form
const householdForm = useForm({
    name: household.value?.name ?? '',
    base_currency: household.value?.base_currency ?? 'PLN',
    display_currency: household.value?.display_currency ?? 'USD',
    secondary_currency: household.value?.secondary_currency ?? 'UAH',
});

function saveHousehold() {
    householdForm.put('/settings/household');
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

// Create new household
const newHouseholdOpen = ref(false);
const newHouseholdForm = useForm({
    name: '',
    base_currency: 'PLN',
});

function createHousehold() {
    newHouseholdForm.post('/settings/households', {
        onSuccess: () => {
            newHouseholdOpen.value = false;
            newHouseholdForm.reset();
        },
    });
}

// FX rate override form
const rateForm = useForm({
    base_currency: 'USD',
    quote_currency: 'PLN',
    rate: '',
    is_manual: true,
});

function saveRate() {
    rateForm.post('/settings/rates', {
        onSuccess: () => {
            rateForm.rate = '';
        },
    });
}

function refreshLiveRates() {
    router.post('/settings/rates/refresh');
}

// 2FA
const confirm2faForm = useForm({ code: '' });
function enable2fa() {
    router.post('/settings/two-factor');
}
function confirm2fa() {
    confirm2faForm.post('/settings/two-factor/confirm', {
        onSuccess: () => confirm2faForm.reset(),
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
            <UButton size="sm" variant="subtle" color="neutral" icon="i-lucide-plus" @click="newHouseholdOpen = true">
                New Household
            </UButton>
        </template>

        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <!-- Public Gift Wishlist -->
            <UCard class="lg:col-span-2">
                <template #header>
                    <div class="flex items-center justify-between gap-3 flex-wrap">
                        <div>
                            <h2 class="font-semibold">Public Gift Wishlist</h2>
                            <p class="text-xs text-muted">Share a view-only gift list of items you mark as public</p>
                        </div>
                        <UButton
                            v-if="publicWishlistUrl"
                            :href="publicWishlistUrl"
                            target="_blank"
                            size="xs"
                            variant="soft"
                            color="primary"
                            trailing-icon="i-lucide-external-link"
                            label="Open Public Page"
                        />
                    </div>
                </template>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 items-end">
                    <form class="space-y-3" @submit.prevent="savePublicProfile">
                        <UFormField
                            label="Public URL Slug (/u/your-slug)"
                            name="username"
                            :error="publicProfileForm.errors.username"
                        >
                            <div class="flex gap-2">
                                <UInput
                                    v-model="publicProfileForm.username"
                                    placeholder="e.g. arsenii"
                                    class="flex-1 font-mono text-sm"
                                    required
                                />
                                <UButton
                                    type="submit"
                                    color="primary"
                                    :loading="publicProfileForm.processing"
                                    label="Save"
                                />
                            </div>
                        </UFormField>
                    </form>

                    <div v-if="publicWishlistUrl" class="space-y-1.5">
                        <p class="text-xs font-medium text-muted">Shareable link</p>
                        <div class="flex gap-2">
                            <UInput :model-value="publicWishlistUrl" readonly class="flex-1 font-mono text-xs" />
                            <UButton
                                color="neutral"
                                variant="outline"
                                :icon="copiedPublicUrl ? 'i-lucide-check' : 'i-lucide-copy'"
                                :label="copiedPublicUrl ? 'Copied' : 'Copy'"
                                @click="copyPublicUrl(publicWishlistUrl)"
                            />
                        </div>
                    </div>
                </div>
            </UCard>

            <!-- Household Settings -->
            <UCard>
                <template #header>
                    <h2 class="font-semibold">Household Currencies & Name</h2>
                </template>
                <form class="space-y-4" @submit.prevent="saveHousehold">
                    <UFormField label="Household Name" name="name" :error="householdForm.errors.name">
                        <UInput v-model="householdForm.name" :disabled="!props.isOwner" class="w-full" />
                    </UFormField>
                    <div class="grid grid-cols-3 gap-3">
                        <UFormField label="Base">
                            <USelect
                                v-model="householdForm.base_currency"
                                :items="currencyOptions"
                                :disabled="!props.isOwner"
                                class="w-full"
                            />
                        </UFormField>
                        <UFormField label="Display">
                            <USelect
                                v-model="householdForm.display_currency"
                                :items="currencyOptions"
                                :disabled="!props.isOwner"
                                class="w-full"
                            />
                        </UFormField>
                        <UFormField label="Secondary">
                            <USelect
                                v-model="householdForm.secondary_currency"
                                :items="currencyOptions"
                                :disabled="!props.isOwner"
                                class="w-full"
                            />
                        </UFormField>
                    </div>
                    <UButton v-if="props.isOwner" type="submit" color="primary" :loading="householdForm.processing">
                        Save Household
                    </UButton>
                </form>
            </UCard>

            <!-- Household Members & Zero-SMTP Invite Link -->
            <UCard>
                <template #header>
                    <h2 class="font-semibold">Household Members & Invite Link</h2>
                </template>

                <div class="space-y-4">
                    <div>
                        <p class="text-xs text-muted mb-1.5">
                            Share this link to invite family members (no email server required):
                        </p>
                        <div class="flex gap-2">
                            <UInput :model-value="inviteUrl" readonly class="flex-1 font-mono text-xs" />
                            <UButton
                                color="primary"
                                variant="soft"
                                :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
                                @click="copy(inviteUrl)"
                            >
                                {{ copied ? 'Copied' : 'Copy' }}
                            </UButton>
                            <UButton
                                v-if="props.isOwner"
                                color="neutral"
                                variant="ghost"
                                icon="i-lucide-refresh-cw"
                                aria-label="Regenerate invite link"
                                @click="regenerateInvite"
                            />
                        </div>
                    </div>

                    <div class="divide-y divide-default pt-2">
                        <div v-for="m in auth.members" :key="m.id" class="py-2 flex items-center justify-between">
                            <div>
                                <p class="text-sm font-medium">{{ m.name }}</p>
                                <p class="text-xs text-muted">{{ m.email }}</p>
                            </div>
                            <div class="flex items-center gap-2">
                                <UBadge size="xs" :color="m.role === 'owner' ? 'primary' : 'neutral'" variant="subtle">
                                    {{ m.role }}
                                </UBadge>
                                <UButton
                                    v-if="props.isOwner && m.id !== auth.user?.id"
                                    size="xs"
                                    variant="ghost"
                                    color="error"
                                    icon="i-lucide-user-minus"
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
                    <div class="flex items-center justify-between">
                        <div>
                            <h2 class="font-semibold">Exchange Rates</h2>
                            <p class="text-xs text-muted">Auto-synced daily from NBP (with offline fallback)</p>
                        </div>
                        <UButton
                            size="xs"
                            variant="soft"
                            color="primary"
                            icon="i-lucide-refresh-cw"
                            @click="refreshLiveRates"
                        >
                            Refresh Live
                        </UButton>
                    </div>
                </template>

                <div class="space-y-4">
                    <div class="divide-y divide-default">
                        <div
                            v-for="r in props.rates"
                            :key="r.id"
                            class="py-2 flex items-center justify-between text-sm"
                        >
                            <span class="font-medium">{{ r.base_currency }} → {{ r.quote_currency }}</span>
                            <div class="flex items-center gap-2">
                                <span class="font-mono tabular-nums">{{ r.rate }}</span>
                                <UBadge size="xs" :color="r.is_manual ? 'warning' : 'neutral'" variant="soft">
                                    {{ r.is_manual ? 'manual' : 'auto' }}
                                </UBadge>
                            </div>
                        </div>
                    </div>

                    <form class="pt-3 border-t border-default space-y-3" @submit.prevent="saveRate">
                        <p class="text-xs font-medium text-muted">Pin or override a rate</p>
                        <div class="grid grid-cols-3 gap-2">
                            <USelect v-model="rateForm.base_currency" :items="currencyOptions" />
                            <USelect v-model="rateForm.quote_currency" :items="currencyOptions" />
                            <UInput v-model="rateForm.rate" placeholder="4.11" required />
                        </div>
                        <div class="flex items-center justify-between">
                            <USwitch v-model="rateForm.is_manual" label="Pin manual (skip auto-sync)" />
                            <UButton type="submit" size="xs" color="primary" :loading="rateForm.processing">
                                Save Rate
                            </UButton>
                        </div>
                    </form>
                </div>
            </UCard>

            <!-- Security / 2FA -->
            <UCard>
                <template #header>
                    <h2 class="font-semibold">Two-Factor Authentication (TOTP)</h2>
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
                        class="p-3 rounded-lg bg-muted/40 font-mono text-xs grid grid-cols-2 gap-1.5"
                    >
                        <span v-for="code in props.recoveryCodes" :key="code">{{ code }}</span>
                    </div>
                    <UButton color="error" variant="soft" @click="disable2fa">Disable 2FA</UButton>
                </div>

                <div v-else-if="props.pendingTwoFactor" class="space-y-4">
                    <p class="text-sm text-muted">
                        Scan this QR code with your authenticator app, then enter the 6-digit code:
                    </p>
                    <div class="bg-white p-3 rounded-lg inline-block" v-html="props.pendingTwoFactor.qrCode" />
                    <p class="text-xs font-mono text-muted">Setup key: {{ props.pendingTwoFactor.key }}</p>
                    <form class="flex gap-2" @submit.prevent="confirm2fa">
                        <UInput v-model="confirm2faForm.code" placeholder="000000" class="flex-1" required />
                        <UButton type="submit" color="primary" :loading="confirm2faForm.processing">Confirm</UButton>
                    </form>
                </div>

                <div v-else class="space-y-3">
                    <p class="text-sm text-muted">
                        Protect your household finances with an authenticator app (Google Authenticator, 1Password,
                        Authy).
                    </p>
                    <UButton color="primary" variant="soft" icon="i-lucide-shield" @click="enable2fa">
                        Enable Two-Factor Auth
                    </UButton>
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
                            placeholder="e.g. Personal, Vacation Fund"
                            class="w-full"
                            required
                        />
                    </UFormField>
                    <UFormField label="Base Currency" name="base_currency">
                        <USelect v-model="newHouseholdForm.base_currency" :items="currencyOptions" class="w-full" />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" @click="newHouseholdOpen = false">Cancel</UButton>
                        <UButton type="submit" color="primary" :loading="newHouseholdForm.processing">Create</UButton>
                    </div>
                </form>
            </template>
        </UModal>
    </AppLayout>
</template>
