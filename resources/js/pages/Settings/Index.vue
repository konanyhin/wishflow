<script setup lang="ts">
import { router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { useClipboard, useLocalStorage } from '@vueuse/core';
import { computed, ref, watch } from 'vue';
import CodeInput from '@/components/CodeInput.vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import CopyField from '@/components/CopyField.vue';
import HouseholdUser from '@/components/HouseholdUser.vue';
import CreateHouseholdModal from '@/components/CreateHouseholdModal.vue';
import CurrencySelect from '@/components/CurrencySelect.vue';
import SectionCard from '@/components/SectionCard.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { avatarSrc } from '@/lib/avatar';
import { CURRENCIES } from '@/lib/money';
import type { DemoConfig, ExchangeRate, HouseholdMember, SharedAuth } from '@/types';

const props = defineProps<{
    rates: ExchangeRate[];
    isOwner: boolean;
    pendingTwoFactor: { qrCode: string; key: string } | null;
    recoveryCodes: string[] | null;
}>();

const page = usePage();
const auth = computed(() => page.props.auth as SharedAuth);
const isDemo = computed(() => (page.props.demo as DemoConfig | undefined)?.enabled ?? false);
const household = computed(() => auth.value.currentHousehold);
const canDeleteHousehold = computed(() => props.isOwner && auth.value.households.length > 1);

const activeTab = useLocalStorage<'household' | 'account'>('wishflow:settings-tab', 'household');
const settingsTabs = [
    { label: 'Household', value: 'household', icon: 'i-lucide-home' },
    { label: 'Account', value: 'account', icon: 'i-lucide-user-circle' },
];

const inviteUrl = computed(() => {
    const code = household.value?.invite_code ?? '';
    if (typeof window === 'undefined') return `/register?invite=${code}`;
    return `${window.location.origin}/register?invite=${code}`;
});

const { copy: copyRecoveryCodes, copied: copiedRecoveryCodes } = useClipboard();
const showRecoveryCodes = ref(false);

// Account: Profile & Avatar Upload
const profileForm = useForm({
    name: auth.value.user?.name ?? '',
    email: auth.value.user?.email ?? '',
    avatar_url: auth.value.user?.avatar_url ?? '',
});

const avatarInputRef = ref<HTMLInputElement | null>(null);
const avatarError = ref<string | null>(null);
const avatarProcessing = ref(false);

watch(
    () => auth.value.user,
    (u) => {
        if (!u) return;
        profileForm.name = u.name;
        profileForm.email = u.email;
        profileForm.avatar_url = u.avatar_url ?? '';
    },
);

function triggerAvatarPicker() {
    avatarError.value = null;
    avatarInputRef.value?.click();
}

function removeAvatar() {
    avatarError.value = null;
    profileForm.avatar_url = '';
    if (avatarInputRef.value) {
        avatarInputRef.value.value = '';
    }
}

async function onAvatarSelected(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    avatarError.value = null;
    if (!['image/png', 'image/jpeg', 'image/webp', 'image/gif'].includes(file.type)) {
        avatarError.value = 'Please choose a PNG, JPEG, WebP, or GIF image.';
        input.value = '';
        return;
    }
    if (file.size > 10 * 1024 * 1024) {
        avatarError.value = 'Image must be smaller than 10 MB.';
        input.value = '';
        return;
    }

    avatarProcessing.value = true;
    try {
        const dataUrl = await new Promise<string>((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = () => {
                const img = new Image();
                img.onload = () => {
                    const size = 256;
                    const canvas = document.createElement('canvas');
                    canvas.width = size;
                    canvas.height = size;
                    const ctx = canvas.getContext('2d');
                    if (!ctx) {
                        reject(new Error('Canvas unavailable'));
                        return;
                    }
                    const minSide = Math.min(img.width, img.height);
                    const sx = (img.width - minSide) / 2;
                    const sy = (img.height - minSide) / 2;
                    ctx.drawImage(img, sx, sy, minSide, minSide, 0, 0, size, size);

                    let output = canvas.toDataURL('image/webp', 0.85);
                    if (!output.startsWith('data:image/webp;base64,')) {
                        output = canvas.toDataURL('image/jpeg', 0.85);
                    }
                    resolve(output);
                };
                img.onerror = () => reject(new Error('Could not decode image'));
                img.src = String(reader.result);
            };
            reader.onerror = () => reject(new Error('Could not read file'));
            reader.readAsDataURL(file);
        });
        profileForm.avatar_url = dataUrl;
    } catch {
        avatarError.value = 'Could not process the selected image. Try another file.';
    } finally {
        avatarProcessing.value = false;
        input.value = '';
    }
}

function saveProfile() {
    profileForm.put('/settings/profile', { preserveScroll: true });
}

// Account: Public Gift Wishlist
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
    publicProfileForm.put('/settings/public-profile', { preserveScroll: true });
}

// Account: Change Password
const passwordForm = useForm({
    current_password: '',
    password: '',
    password_confirmation: '',
});

function savePassword() {
    passwordForm.put('/settings/password', {
        preserveScroll: true,
        onSuccess: () => {
            passwordForm.reset();
            passwordForm.clearErrors();
        },
    });
}

// Household: Name & Currencies
const householdForm = useForm({
    name: household.value?.name ?? '',
    base_currency: household.value?.base_currency ?? 'USD',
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
    householdForm.put('/settings/household', { preserveScroll: true });
}

const confirmAction = ref<{
    title: string;
    description: string;
    confirmLabel: string;
    confirmColor?: 'primary' | 'error' | 'warning';
    confirmIcon?: string;
    member?: { id: number; name: string };
    run: () => void;
} | null>(null);
const confirmLoading = ref(false);
const confirmModalOpen = computed({
    get: () => confirmAction.value !== null,
    set: (open: boolean) => {
        if (!open) confirmAction.value = null;
    },
});

function executeConfirmAction() {
    confirmAction.value?.run();
}

function deleteHousehold() {
    const target = household.value;
    if (!target || !canDeleteHousehold.value) return;
    confirmAction.value = {
        title: 'Delete Household',
        description: `Are you sure you want to delete "${target.name}"? This removes its wishlist, cash flow, savings accounts, exchange rates, and activity history. This action cannot be undone.`,
        confirmLabel: 'Delete',
        run: () => {
            confirmLoading.value = true;
            router.delete(`/settings/households/${target.id}`, {
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

function regenerateInvite() {
    confirmAction.value = {
        title: 'Regenerate Invite Link',
        description:
            'Generate a new household invite link? The previous link will immediately stop working for new members.',
        confirmLabel: 'Regenerate',
        confirmColor: 'primary',
        confirmIcon: 'i-lucide-refresh-cw',
        run: () => {
            confirmLoading.value = true;
            router.post(
                '/settings/household/invite/regenerate',
                {},
                {
                    preserveScroll: true,
                    onFinish: () => {
                        confirmLoading.value = false;
                        confirmAction.value = null;
                    },
                },
            );
        },
    };
}

function removeMember(memberId: number, name: string) {
    confirmAction.value = {
        member: { id: memberId, name },
        title: 'Remove Household Member',
        description: `Are you sure you want to remove ${name} from this household? They will lose access to this household immediately.`,
        confirmLabel: 'Remove Member',
        confirmColor: 'error',
        confirmIcon: 'i-lucide-user-minus',
        run: () => {
            confirmLoading.value = true;
            router.delete(`/settings/members/${memberId}`, {
                preserveScroll: true,
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

function leaveHousehold() {
    const target = household.value;
    if (!target) return;
    const next =
        auth.value.households.length > 1
            ? 'You will switch to another household you belong to.'
            : 'You will get a new, empty household of your own.';
    confirmAction.value = {
        title: 'Leave Household',
        description: `Leave "${target.name}"? You lose access immediately, and you cannot rejoin with this account. Items you added stay there. ${next}`,
        confirmLabel: 'Leave',
        confirmIcon: 'i-lucide-log-out',
        run: () => {
            confirmLoading.value = true;
            router.delete(`/settings/households/${target.id}/membership`, {
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

function makeOwner(memberId: number, name: string) {
    const target = household.value;
    if (!target) return;
    confirmAction.value = {
        member: { id: memberId, name },
        title: 'Make Owner',
        description: `Make ${name} the owner of "${target.name}"? You become a member, and only ${name} can undo this. As the owner, they can remove you or create a link that resets your password.`,
        confirmLabel: 'Make Owner',
        confirmColor: 'warning',
        confirmIcon: 'i-lucide-crown',
        run: () => {
            confirmLoading.value = true;
            router.put(
                `/settings/households/${target.id}/owner`,
                { user_id: memberId },
                {
                    preserveScroll: true,
                    onFinish: () => {
                        confirmLoading.value = false;
                        confirmAction.value = null;
                    },
                },
            );
        },
    };
}

const resetLink = ref<{ id: number; name: string; url: string } | null>(null);
const resetLinkOpen = computed({
    get: () => resetLink.value !== null,
    set: (open: boolean) => {
        if (!open) resetLink.value = null;
    },
});

function createResetLink(memberId: number, name: string) {
    confirmAction.value = {
        member: { id: memberId, name },
        title: 'Reset Password',
        description: `Create a link that lets ${name} choose a new password? Anyone who has the link can use it, so send it only to them.`,
        confirmLabel: 'Create Link',
        confirmColor: 'primary',
        confirmIcon: 'i-lucide-key-round',
        run: () => {
            confirmLoading.value = true;
            router.post(
                `/settings/members/${memberId}/reset-link`,
                {},
                {
                    preserveScroll: true,
                    onSuccess: ({ flash }) => {
                        const link = flash.resetLink;
                        if (link) {
                            resetLink.value = {
                                id: memberId,
                                name,
                                url: window.location.origin + new URL(link).pathname,
                            };
                        }
                    },
                    onFinish: () => {
                        confirmLoading.value = false;
                        confirmAction.value = null;
                    },
                },
            );
        },
    };
}

const newHouseholdOpen = ref(false);

function memberMenuItems(member: HouseholdMember): DropdownMenuItem[][] {
    return [
        [
            {
                label: 'Make owner',
                icon: 'i-lucide-crown',
                onSelect: () => makeOwner(member.id, member.name),
            },
            ...(isDemo.value
                ? []
                : [
                      {
                          label: 'Reset password',
                          icon: 'i-lucide-key-round',
                          onSelect: () => createResetLink(member.id, member.name),
                      },
                  ]),
        ],
        [
            {
                label: 'Remove member',
                icon: 'i-lucide-user-minus',
                color: 'error' as const,
                onSelect: () => removeMember(member.id, member.name),
            },
        ],
    ];
}

// Household: Currencies & Exchange Rates
const addCurrencyCode = ref<string | undefined>(undefined);
const addingCurrency = ref(false);

function addHouseholdCurrency() {
    if (!addCurrencyCode.value) return;
    addingCurrency.value = true;
    router.post(
        '/settings/currencies',
        { currency: addCurrencyCode.value },
        {
            preserveScroll: true,
            onSuccess: () => {
                addCurrencyCode.value = undefined;
            },
            onFinish: () => {
                addingCurrency.value = false;
            },
        },
    );
}

function removeRate(rateId: number, label: string) {
    confirmAction.value = {
        title: 'Remove Exchange Rate',
        description: `Are you sure you want to remove ${label} from this household?`,
        confirmLabel: 'Remove',
        confirmColor: 'error',
        confirmIcon: 'i-lucide-trash-2',
        run: () => {
            confirmLoading.value = true;
            router.delete(`/settings/rates/${rateId}`, {
                preserveScroll: true,
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

const rateForm = useForm({
    base_currency: 'EUR',
    quote_currency: household.value?.base_currency ?? 'USD',
    rate: '',
    is_manual: true,
});

function saveRate() {
    rateForm.post('/settings/rates', {
        preserveScroll: true,
        onSuccess: () => {
            rateForm.clearErrors();
            rateForm.rate = '';
        },
    });
}

function refreshLiveRates() {
    router.post('/settings/rates/refresh', {}, { preserveScroll: true });
}

// Account: Two-Factor Auth
const confirm2faCode = ref('');
const confirm2faForm = useForm({ code: '' });
function enable2fa() {
    confirm2faCode.value = '';
    router.post('/settings/two-factor', {}, { preserveScroll: true });
}
function confirm2fa() {
    if (confirm2faCode.value.length !== 6 || confirm2faForm.processing) return;
    confirm2faForm.code = confirm2faCode.value;
    confirm2faForm.post('/settings/two-factor/confirm', {
        preserveScroll: true,
        onSuccess: () => {
            confirm2faForm.clearErrors();
            confirm2faForm.code = '';
            confirm2faCode.value = '';
        },
        onError: () => {
            confirm2faCode.value = '';
        },
    });
}
function disable2fa() {
    confirmAction.value = {
        title: 'Disable Two-Factor Authentication',
        description:
            'Are you sure you want to disable TOTP two-factor authentication? Your account will only require your password to sign in.',
        confirmLabel: 'Disable 2FA',
        confirmColor: 'error',
        confirmIcon: 'i-lucide-shield-off',
        run: () => {
            confirmLoading.value = true;
            router.delete('/settings/two-factor', {
                preserveScroll: true,
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

const householdCurrencies = computed(() => (auth.value.currencies?.length ? auth.value.currencies : CURRENCIES));
const currencyOptions = computed(() => householdCurrencies.value.map((c) => ({ label: c, value: c })));
const availableCurrencies = computed(() =>
    auth.value.availableCurrencies?.length ? auth.value.availableCurrencies : CURRENCIES,
);
const addableCurrencies = computed(() => {
    const active = new Set(householdCurrencies.value.map((c) => c.toUpperCase()));
    return availableCurrencies.value.filter((c) => !active.has(c.toUpperCase()));
});

const currencyFields = [
    {
        name: 'base_currency',
        label: 'Base',
        title: 'Base Currency',
        help: "Your household's primary accounting currency. All incomes, expenses, savings, and wishlist items are converted into it for totals, surplus, and waterfall calculations.",
    },
    {
        name: 'display_currency',
        label: 'Display',
        title: 'Display Currency',
        help: 'The first quick-toggle currency on your Dashboard, to preview all totals and goals in another currency with one click.',
    },
    {
        name: 'secondary_currency',
        label: 'Secondary',
        title: 'Secondary Currency',
        help: 'A second quick-toggle currency on the Dashboard, useful for a savings, travel, or home-country currency.',
    },
] as const;
</script>

<template>
    <AppLayout
        title="Settings"
        heading="Household & Account"
        description="Manage your household, its currencies, and your own account"
    >
        <template #actions>
            <UButton icon="i-lucide-plus" label="New Household" @click="newHouseholdOpen = true" />
        </template>

        <template #controls>
            <UTabs v-model="activeTab" :items="settingsTabs" :content="false" />
        </template>

        <div v-if="activeTab === 'household'" class="grid items-start grid-cols-1 gap-6 xl:grid-cols-2">
            <div class="min-w-0 space-y-6">
                <SectionCard title="Household Currencies & Name" description="Configure base and display currencies">
                    <form id="household-form" class="space-y-4" @submit.prevent="saveHousehold">
                        <UFormField label="Household Name" name="name" :error="householdForm.errors.name">
                            <UInput v-model="householdForm.name" :disabled="!props.isOwner" class="w-full" />
                        </UFormField>
                        <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
                            <UFormField
                                v-for="field in currencyFields"
                                :key="field.name"
                                :name="field.name"
                                :error="householdForm.errors[field.name]"
                            >
                                <template #label>
                                    <span class="inline-flex items-center gap-1">
                                        {{ field.label }}
                                        <UPopover mode="hover" :open-delay="150" :close-delay="100">
                                            <button
                                                type="button"
                                                class="inline-flex rounded-full text-muted outline-primary/25 transition-colors hover:text-highlighted focus-visible:outline-3"
                                                :aria-label="`What is ${field.label} currency?`"
                                            >
                                                <UIcon name="i-lucide-circle-help" class="size-4" />
                                            </button>
                                            <template #content>
                                                <div class="max-w-xs p-4 text-sm text-muted">
                                                    <p class="font-semibold text-highlighted">{{ field.title }}</p>
                                                    <p class="mt-1">{{ field.help }}</p>
                                                </div>
                                            </template>
                                        </UPopover>
                                    </span>
                                </template>
                                <CurrencySelect
                                    v-model="householdForm[field.name]"
                                    :currencies="availableCurrencies"
                                    :disabled="!props.isOwner"
                                />
                            </UFormField>
                        </div>
                    </form>
                    <template #footer>
                        <UButton
                            v-if="!props.isOwner"
                            color="error"
                            variant="soft"
                            icon="i-lucide-log-out"
                            class="me-auto"
                            label="Leave Household"
                            @click="leaveHousehold"
                        />
                        <UTooltip
                            v-if="props.isOwner"
                            :text="
                                canDeleteHousehold
                                    ? 'Permanently delete this household'
                                    : 'You must keep at least one household'
                            "
                        >
                            <UButton
                                color="error"
                                variant="soft"
                                icon="i-lucide-trash-2"
                                class="me-auto"
                                :disabled="!canDeleteHousehold"
                                label="Delete Household"
                                @click="deleteHousehold"
                            />
                        </UTooltip>
                        <UButton
                            v-if="props.isOwner"
                            type="submit"
                            form="household-form"
                            :loading="householdForm.processing"
                            label="Save"
                            aria-label="Save Household"
                        />
                    </template>
                </SectionCard>

                <SectionCard
                    title="Household Members & Invite Link"
                    description="Share a private link — no email server required"
                >
                    <div class="space-y-6">
                        <div class="flex items-center gap-2">
                            <CopyField :value="inviteUrl" label="Invite link" class="min-w-0 flex-1" />
                            <UTooltip v-if="props.isOwner" text="Regenerate invite link">
                                <UButton
                                    color="neutral"
                                    variant="outline"
                                    icon="i-lucide-refresh-cw"
                                    aria-label="Regenerate invite link"
                                    @click="regenerateInvite"
                                />
                            </UTooltip>
                        </div>

                        <div class="divide-y divide-default">
                            <div
                                v-for="m in auth.members"
                                :key="m.id"
                                class="flex items-center gap-3 py-4 first:pt-0 last:pb-0"
                            >
                                <HouseholdUser :user-id="m.id" :name="m.name" size="xl" class="flex-1" />
                                <span class="shrink-0 text-sm text-muted">{{
                                    m.role === 'owner' ? 'Owner' : 'Member'
                                }}</span>
                                <UDropdownMenu
                                    v-if="props.isOwner && m.id !== auth.user?.id && m.role !== 'owner'"
                                    :items="memberMenuItems(m)"
                                >
                                    <UButton
                                        size="sm"
                                        color="neutral"
                                        variant="ghost"
                                        icon="i-lucide-ellipsis-vertical"
                                        class="-me-1.5"
                                        :aria-label="`Member actions for ${m.name}`"
                                    />
                                </UDropdownMenu>
                            </div>
                        </div>
                    </div>
                </SectionCard>
            </div>

            <SectionCard
                title="Currencies & Exchange Rates"
                description="Auto-updated daily · Add any world currency or pin custom overrides"
                class="min-w-0"
            >
                <template #actions>
                    <UButton
                        color="neutral"
                        variant="outline"
                        icon="i-lucide-refresh-cw"
                        label="Refresh Live"
                        @click="refreshLiveRates"
                    />
                </template>

                <div class="space-y-6">
                    <UAlert color="neutral" variant="subtle" icon="i-lucide-info" title="Where the rates come from">
                        <template #description>
                            Live mid-market rates are sourced from
                            <ULink
                                href="https://www.exchangerate-api.com"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="font-medium text-primary underline underline-offset-2"
                            >
                                ExchangeRate-API Open</ULink
                            >
                            every day at 07:00 UTC and cached for 12 hours. Use Refresh Live for an immediate fetch.
                            Rates marked Manual are never overwritten.
                        </template>
                    </UAlert>

                    <form
                        v-if="props.isOwner && addableCurrencies.length > 0"
                        class="flex items-end gap-2"
                        @submit.prevent="addHouseholdCurrency"
                    >
                        <UFormField label="Add Currency to Household" class="min-w-0 flex-1">
                            <CurrencySelect
                                v-model="addCurrencyCode"
                                :currencies="addableCurrencies"
                                placeholder="Search world currencies"
                            />
                        </UFormField>
                        <UButton
                            type="submit"
                            color="neutral"
                            variant="outline"
                            icon="i-lucide-plus"
                            :disabled="!addCurrencyCode"
                            :loading="addingCurrency"
                            label="Add"
                            aria-label="Add Currency"
                        />
                    </form>

                    <div v-if="props.rates.length > 0" class="divide-y divide-default">
                        <div
                            v-for="r in props.rates"
                            :key="r.id"
                            class="flex items-center gap-3 py-4 first:pt-0 last:pb-0"
                        >
                            <span class="min-w-0 flex-1 text-base font-medium text-highlighted">
                                {{ r.base_currency }} → {{ r.quote_currency }}
                            </span>
                            <span class="text-base font-semibold text-highlighted tabular-nums">{{ r.rate }}</span>
                            <span class="flex w-16 shrink-0 justify-end text-sm text-muted">
                                <UBadge v-if="r.is_manual" color="info" label="Manual" />
                                <template v-else>Auto</template>
                            </span>
                            <UButton
                                v-if="props.isOwner"
                                size="sm"
                                color="error"
                                variant="ghost"
                                icon="i-lucide-trash-2"
                                class="-me-1.5"
                                :aria-label="`Remove ${r.base_currency} to ${r.quote_currency} rate`"
                                @click="removeRate(r.id, `${r.base_currency} → ${r.quote_currency}`)"
                            />
                        </div>
                    </div>

                    <section v-if="props.isOwner" class="space-y-4 border-t border-default pt-6">
                        <div>
                            <h3 class="text-base font-semibold text-highlighted">Pin or Override a Rate</h3>
                            <p class="mt-1 text-sm text-muted">Set a custom exchange rate for this household</p>
                        </div>
                        <form id="rate-form" class="space-y-4" @submit.prevent="saveRate">
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
                                <UFormField label="From" name="base_currency" :error="rateForm.errors.base_currency">
                                    <USelect v-model="rateForm.base_currency" :items="currencyOptions" class="w-full" />
                                </UFormField>
                                <UFormField label="To" name="quote_currency" :error="rateForm.errors.quote_currency">
                                    <USelect
                                        v-model="rateForm.quote_currency"
                                        :items="currencyOptions"
                                        class="w-full"
                                    />
                                </UFormField>
                                <UFormField label="Rate" name="rate" :error="rateForm.errors.rate">
                                    <UInput v-model="rateForm.rate" placeholder="e.g. 4.11" class="w-full" required />
                                </UFormField>
                            </div>
                            <USwitch
                                v-model="rateForm.is_manual"
                                label="Pin this rate"
                                description="The daily update will not change it."
                            />
                        </form>
                        <div class="flex flex-wrap items-center justify-end gap-2">
                            <UButton
                                type="submit"
                                form="rate-form"
                                :loading="rateForm.processing"
                                label="Save"
                                aria-label="Save Rate"
                            />
                        </div>
                    </section>
                </div>
            </SectionCard>
        </div>

        <div v-else class="grid items-start grid-cols-1 gap-6 xl:grid-cols-2">
            <div class="min-w-0 space-y-6">
                <SectionCard title="Profile & Avatar" description="Update your name, email, and profile photo">
                    <form id="profile-form" class="space-y-4" @submit.prevent="saveProfile">
                        <div class="flex items-center gap-4">
                            <UAvatar
                                :src="
                                    avatarSrc({
                                        avatar_url: profileForm.avatar_url,
                                        gravatar_url: auth.user?.gravatar_url,
                                    })
                                "
                                :alt="profileForm.name || auth.user?.name || 'User'"
                                size="3xl"
                            />
                            <div class="flex flex-wrap items-center gap-2">
                                <input
                                    ref="avatarInputRef"
                                    type="file"
                                    accept="image/png,image/jpeg,image/webp,image/gif"
                                    class="hidden"
                                    @change="onAvatarSelected"
                                />
                                <UButton
                                    color="neutral"
                                    variant="outline"
                                    icon="i-lucide-upload"
                                    :loading="avatarProcessing"
                                    label="Upload Photo"
                                    @click="triggerAvatarPicker"
                                />
                                <UButton
                                    v-if="profileForm.avatar_url"
                                    color="error"
                                    variant="ghost"
                                    icon="i-lucide-trash-2"
                                    label="Remove"
                                    @click="removeAvatar"
                                />
                            </div>
                        </div>
                        <p v-if="avatarError || profileForm.errors.avatar_url" role="alert" class="text-sm text-error">
                            {{ avatarError ?? profileForm.errors.avatar_url }}
                        </p>
                        <p v-else class="text-sm text-muted">
                            PNG, JPG, WebP, or GIF. Cropped to a square. Without a photo, your Gravatar is used if you
                            have one.
                        </p>

                        <UFormField label="Display Name" name="name" :error="profileForm.errors.name">
                            <UInput v-model="profileForm.name" class="w-full" required />
                        </UFormField>
                        <UFormField label="Email Address" name="email" :error="profileForm.errors.email">
                            <UInput v-model="profileForm.email" type="email" class="w-full" required />
                        </UFormField>
                    </form>
                    <template #footer>
                        <UButton
                            type="submit"
                            form="profile-form"
                            :loading="profileForm.processing"
                            label="Save"
                            aria-label="Save Profile"
                        />
                    </template>
                </SectionCard>

                <SectionCard
                    title="Public Gift Wishlist"
                    description="Share a view-only gift list of items you mark as public"
                >
                    <template v-if="publicWishlistUrl" #actions>
                        <UButton
                            :href="publicWishlistUrl"
                            target="_blank"
                            variant="outline"
                            color="neutral"
                            trailing-icon="i-lucide-external-link"
                            label="Open Page"
                        />
                    </template>

                    <form id="public-profile-form" class="space-y-4" @submit.prevent="savePublicProfile">
                        <UFormField
                            label="Public URL Slug"
                            hint="/u/your-slug"
                            name="username"
                            :error="publicProfileForm.errors.username"
                        >
                            <UInput
                                v-model="publicProfileForm.username"
                                placeholder="e.g. alex"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField v-if="publicWishlistUrl" label="Shareable Link">
                            <CopyField :value="publicWishlistUrl" label="Public wishlist link" />
                        </UFormField>
                    </form>
                    <template #footer>
                        <UButton
                            type="submit"
                            form="public-profile-form"
                            :loading="publicProfileForm.processing"
                            label="Save"
                            aria-label="Save Public Gift Wishlist"
                        />
                    </template>
                </SectionCard>
            </div>

            <div class="min-w-0 space-y-6">
                <SectionCard title="Change Password" description="Use a strong password with at least 8 characters">
                    <form id="password-form" class="space-y-4" @submit.prevent="savePassword">
                        <UFormField
                            label="Current Password"
                            name="current_password"
                            :error="passwordForm.errors.current_password"
                        >
                            <UInput
                                v-model="passwordForm.current_password"
                                type="password"
                                autocomplete="current-password"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField label="New Password" name="password" :error="passwordForm.errors.password">
                            <UInput
                                v-model="passwordForm.password"
                                type="password"
                                autocomplete="new-password"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField
                            label="Repeat New Password"
                            name="password_confirmation"
                            :error="passwordForm.errors.password_confirmation"
                        >
                            <UInput
                                v-model="passwordForm.password_confirmation"
                                type="password"
                                autocomplete="new-password"
                                class="w-full"
                                required
                            />
                        </UFormField>
                    </form>
                    <template #footer>
                        <UButton
                            type="submit"
                            form="password-form"
                            :loading="passwordForm.processing"
                            label="Save"
                            aria-label="Save Password"
                        />
                    </template>
                </SectionCard>

                <SectionCard
                    title="Two-Factor Authentication (TOTP)"
                    description="Optional authenticator app protection for your account"
                >
                    <div v-if="auth.user?.has_two_factor" class="space-y-4">
                        <UAlert
                            color="success"
                            variant="subtle"
                            icon="i-lucide-shield-check"
                            title="Two-factor authentication is enabled"
                        />
                        <section v-if="props.recoveryCodes?.length" class="space-y-4">
                            <div>
                                <h3 class="text-base font-semibold text-highlighted">Recovery Codes</h3>
                                <p class="mt-1 text-sm text-muted">
                                    Each code signs you in once if you lose your authenticator app
                                </p>
                            </div>
                            <div
                                class="grid grid-cols-2 gap-2 font-mono text-sm text-default transition-[filter] duration-200"
                                :class="{ 'blur-sm select-none': !showRecoveryCodes }"
                            >
                                <span v-for="code in props.recoveryCodes" :key="code" class="wrap-anywhere">
                                    {{ code }}
                                </span>
                            </div>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <UButton
                                    color="neutral"
                                    variant="outline"
                                    :icon="showRecoveryCodes ? 'i-lucide-eye-off' : 'i-lucide-eye'"
                                    :label="showRecoveryCodes ? 'Hide' : 'Reveal'"
                                    @click="showRecoveryCodes = !showRecoveryCodes"
                                />
                                <UButton
                                    color="neutral"
                                    variant="outline"
                                    :icon="copiedRecoveryCodes ? 'i-lucide-check' : 'i-lucide-copy'"
                                    :label="copiedRecoveryCodes ? 'Copied' : 'Copy'"
                                    @click="copyRecoveryCodes(props.recoveryCodes.join('\n'))"
                                />
                            </div>
                        </section>
                    </div>

                    <form
                        v-else-if="props.pendingTwoFactor"
                        id="two-factor-form"
                        class="space-y-4"
                        @submit.prevent="confirm2fa"
                    >
                        <p class="text-sm text-default">Scan this QR code with your authenticator app, then confirm:</p>
                        <!-- White in both themes: scanners need the contrast. -->
                        <div class="inline-flex rounded-lg bg-white p-4 ring ring-default">
                            <!-- eslint-disable vue/no-v-html -->
                            <div
                                class="size-44 [&>svg]:block [&>svg]:size-full"
                                v-html="props.pendingTwoFactor.qrCode"
                            />
                            <!-- eslint-enable vue/no-v-html -->
                        </div>
                        <UFormField label="Setup Key" help="Type this into your app if you can't scan the code.">
                            <CopyField :value="props.pendingTwoFactor.key" label="Setup key" />
                        </UFormField>
                        <UFormField label="Authentication Code" name="code" :error="confirm2faForm.errors.code">
                            <CodeInput
                                v-model="confirm2faCode"
                                :invalid="!!confirm2faForm.errors.code"
                                @complete="confirm2fa"
                            />
                        </UFormField>
                    </form>

                    <p v-else class="text-sm text-default">
                        Protect your household finances with an authenticator app such as Google Authenticator,
                        1Password, or Authy.
                    </p>

                    <template #footer>
                        <UButton
                            v-if="auth.user?.has_two_factor"
                            color="error"
                            variant="soft"
                            icon="i-lucide-shield-off"
                            label="Disable Two-Factor Auth"
                            @click="disable2fa"
                        />
                        <UButton
                            v-else-if="props.pendingTwoFactor"
                            type="submit"
                            form="two-factor-form"
                            :loading="confirm2faForm.processing"
                            :disabled="confirm2faCode.length !== 6"
                            label="Confirm"
                        />
                        <UButton v-else icon="i-lucide-shield" label="Enable Two-Factor Auth" @click="enable2fa" />
                    </template>
                </SectionCard>
            </div>
        </div>

        <CreateHouseholdModal v-model:open="newHouseholdOpen" />

        <UModal
            v-model:open="resetLinkOpen"
            title="Password Reset Link"
            :description="`Send this link to ${resetLink?.name ?? ''}. It works once, for 24 hours.`"
        >
            <template #body>
                <div class="space-y-4">
                    <HouseholdUser v-if="resetLink" :user-id="resetLink.id" :name="resetLink.name" size="xl" />
                    <CopyField :value="resetLink?.url ?? ''" label="Password reset link" />
                </div>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Close" @click="resetLinkOpen = false" />
            </template>
        </UModal>

        <ConfirmModal
            v-model:open="confirmModalOpen"
            :title="confirmAction?.title ?? 'Confirm'"
            :description="confirmAction?.description ?? ''"
            :confirm-label="confirmAction?.confirmLabel ?? 'Confirm'"
            :confirm-color="confirmAction?.confirmColor ?? 'error'"
            :confirm-icon="confirmAction?.confirmIcon ?? 'i-lucide-trash-2'"
            :loading="confirmLoading"
            @confirm="executeConfirmAction"
        >
            <template v-if="confirmAction?.member" #default>
                <HouseholdUser :user-id="confirmAction.member.id" :name="confirmAction.member.name" size="xl" />
            </template>
        </ConfirmModal>
    </AppLayout>
</template>
