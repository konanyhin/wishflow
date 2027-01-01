<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { useClipboard, useLocalStorage } from '@vueuse/core';
import { computed, ref, watch } from 'vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, currencyName, formatCurrencyLabel } from '@/lib/money';
import type { DemoConfig, ExchangeRate, SharedAuth } from '@/types';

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

const { copy, copied } = useClipboard();
const { copy: copyPublicUrl, copied: copiedPublicUrl } = useClipboard();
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
    householdForm.put('/settings/household', { preserveScroll: true });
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

const confirmAction = ref<{
    title: string;
    description: string;
    confirmLabel: string;
    confirmColor?: 'primary' | 'error' | 'warning';
    confirmIcon?: string;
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

const resetLink = ref<{ name: string; url: string } | null>(null);
const resetLinkOpen = computed({
    get: () => resetLink.value !== null,
    set: (open: boolean) => {
        if (!open) resetLink.value = null;
    },
});
const { copy: copyResetLink, copied: copiedResetLink } = useClipboard();

function createResetLink(memberId: number, name: string) {
    confirmAction.value = {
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
                        const link = flash.resetLink as string | undefined;
                        if (link) {
                            resetLink.value = { name, url: window.location.origin + new URL(link).pathname };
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
const newHouseholdName = ref('');
const newHouseholdCurrency = ref('USD');
const newHouseholdSaving = ref(false);

function resetNewHouseholdForm() {
    newHouseholdName.value = '';
    newHouseholdCurrency.value = 'USD';
}

function openNewHousehold() {
    resetNewHouseholdForm();
    newHouseholdOpen.value = true;
}

function createHousehold() {
    newHouseholdSaving.value = true;
    router.post(
        '/settings/households',
        {
            name: newHouseholdName.value,
            base_currency: newHouseholdCurrency.value,
        },
        {
            onSuccess: () => {
                newHouseholdOpen.value = false;
                resetNewHouseholdForm();
            },
            onFinish: () => {
                newHouseholdSaving.value = false;
            },
        },
    );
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
const confirm2faDigits = ref<(number | undefined)[]>([]);
const confirm2faCode = computed(() =>
    confirm2faDigits.value
        .filter((d): d is number => d !== undefined && d !== null)
        .map(String)
        .join(''),
);
const confirm2faForm = useForm({ code: '' });
function enable2fa() {
    confirm2faDigits.value = [];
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
            confirm2faDigits.value = [];
        },
        onError: () => {
            confirm2faDigits.value = [];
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
const availableCurrencyOptions = computed(() =>
    (auth.value.availableCurrencies?.length ? auth.value.availableCurrencies : CURRENCIES).map((c) => ({
        label: formatCurrencyLabel(c),
        value: c,
        name: currencyName(c),
    })),
);
const addableCurrencyOptions = computed(() => {
    const active = new Set(householdCurrencies.value.map((c) => c.toUpperCase()));
    return availableCurrencyOptions.value.filter((opt) => !active.has(opt.value.toUpperCase()));
});
</script>

<template>
    <AppLayout title="Settings">
        <Head title="Settings" />

        <template #actions>
            <UButton size="md" color="primary" icon="i-lucide-plus" label="New Household" @click="openNewHousehold" />
        </template>

        <div class="max-w-3xl mx-auto w-full space-y-6">
            <UTabs v-model="activeTab" :items="settingsTabs" :content="false" size="md" class="w-full" />

            <!-- TAB 1: HOUSEHOLD SETTINGS (1-column) -->
            <div v-if="activeTab === 'household'" class="space-y-6">
                <!-- Household Currencies & Name -->
                <UCard>
                    <template #header>
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Household Currencies &amp; Name
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Configure base and display currencies</p>
                        </div>
                    </template>
                    <form class="space-y-4" @submit.prevent="saveHousehold">
                        <UFormField label="Household Name" name="name" :error="householdForm.errors.name">
                            <UInput v-model="householdForm.name" size="md" :disabled="!props.isOwner" class="w-full" />
                        </UFormField>
                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                            <UFormField name="base_currency">
                                <template #label>
                                    <span class="inline-flex items-center gap-1.5">
                                        <span>Base</span>
                                        <UPopover mode="hover" :open-delay="150" :close-delay="100">
                                            <button
                                                type="button"
                                                class="inline-flex items-center text-muted hover:text-highlighted transition-colors focus:outline-none"
                                                aria-label="What is Base currency?"
                                            >
                                                <UIcon name="i-lucide-circle-help" class="size-4" />
                                            </button>
                                            <template #content>
                                                <div class="p-3 max-w-xs text-xs text-toned leading-relaxed space-y-1">
                                                    <p class="font-semibold text-highlighted">Base Currency</p>
                                                    <p>
                                                        Your household's primary accounting currency. All incomes,
                                                        expenses, savings, and wishlist items are converted into this
                                                        currency for totals, surplus, and waterfall calculations.
                                                    </p>
                                                </div>
                                            </template>
                                        </UPopover>
                                    </span>
                                </template>
                                <USelectMenu
                                    v-model="householdForm.base_currency"
                                    :items="availableCurrencyOptions"
                                    value-key="value"
                                    size="md"
                                    :disabled="!props.isOwner"
                                    class="w-full"
                                >
                                    <template #item-label="{ item }">
                                        <span class="inline-flex items-center gap-2.5 min-w-0">
                                            <span
                                                class="font-mono font-semibold text-xs text-highlighted bg-elevated ring-1 ring-inset ring-default rounded px-1.5 py-0.5 w-11 text-center shrink-0"
                                            >
                                                {{ item.value }}
                                            </span>
                                            <span class="truncate">{{ item.name }}</span>
                                        </span>
                                    </template>
                                </USelectMenu>
                            </UFormField>
                            <UFormField name="display_currency">
                                <template #label>
                                    <span class="inline-flex items-center gap-1.5">
                                        <span>Display</span>
                                        <UPopover mode="hover" :open-delay="150" :close-delay="100">
                                            <button
                                                type="button"
                                                class="inline-flex items-center text-muted hover:text-highlighted transition-colors focus:outline-none"
                                                aria-label="What is Display currency?"
                                            >
                                                <UIcon name="i-lucide-circle-help" class="size-4" />
                                            </button>
                                            <template #content>
                                                <div class="p-3 max-w-xs text-xs text-toned leading-relaxed space-y-1">
                                                    <p class="font-semibold text-highlighted">Display Currency</p>
                                                    <p>
                                                        The first quick-toggle currency on your Dashboard overview so
                                                        you can preview all totals and goals in another currency with
                                                        one click.
                                                    </p>
                                                </div>
                                            </template>
                                        </UPopover>
                                    </span>
                                </template>
                                <USelectMenu
                                    v-model="householdForm.display_currency"
                                    :items="availableCurrencyOptions"
                                    value-key="value"
                                    size="md"
                                    :disabled="!props.isOwner"
                                    class="w-full"
                                >
                                    <template #item-label="{ item }">
                                        <span class="inline-flex items-center gap-2.5 min-w-0">
                                            <span
                                                class="font-mono font-semibold text-xs text-highlighted bg-elevated ring-1 ring-inset ring-default rounded px-1.5 py-0.5 w-11 text-center shrink-0"
                                            >
                                                {{ item.value }}
                                            </span>
                                            <span class="truncate">{{ item.name }}</span>
                                        </span>
                                    </template>
                                </USelectMenu>
                            </UFormField>
                            <UFormField name="secondary_currency">
                                <template #label>
                                    <span class="inline-flex items-center gap-1.5">
                                        <span>Secondary</span>
                                        <UPopover mode="hover" :open-delay="150" :close-delay="100">
                                            <button
                                                type="button"
                                                class="inline-flex items-center text-muted hover:text-highlighted transition-colors focus:outline-none"
                                                aria-label="What is Secondary currency?"
                                            >
                                                <UIcon name="i-lucide-circle-help" class="size-4" />
                                            </button>
                                            <template #content>
                                                <div class="p-3 max-w-xs text-xs text-toned leading-relaxed space-y-1">
                                                    <p class="font-semibold text-highlighted">Secondary Currency</p>
                                                    <p>
                                                        A second quick-toggle currency on the Dashboard — useful for a
                                                        savings, travel, or home-country currency alongside Base and
                                                        Display.
                                                    </p>
                                                </div>
                                            </template>
                                        </UPopover>
                                    </span>
                                </template>
                                <USelectMenu
                                    v-model="householdForm.secondary_currency"
                                    :items="availableCurrencyOptions"
                                    value-key="value"
                                    size="md"
                                    :disabled="!props.isOwner"
                                    class="w-full"
                                >
                                    <template #item-label="{ item }">
                                        <span class="inline-flex items-center gap-2.5 min-w-0">
                                            <span
                                                class="font-mono font-semibold text-xs text-highlighted bg-elevated ring-1 ring-inset ring-default rounded px-1.5 py-0.5 w-11 text-center shrink-0"
                                            >
                                                {{ item.value }}
                                            </span>
                                            <span class="truncate">{{ item.name }}</span>
                                        </span>
                                    </template>
                                </USelectMenu>
                            </UFormField>
                        </div>
                        <div v-if="props.isOwner" class="flex flex-wrap items-center justify-end gap-2.5 pt-2">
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
                            <UButton
                                type="submit"
                                color="primary"
                                size="md"
                                :loading="householdForm.processing"
                                label="Save Household"
                            />
                        </div>
                    </form>
                </UCard>

                <!-- Household Members & Invite Link -->
                <UCard>
                    <template #header>
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Household Members &amp; Invite Link
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Share a private link — no email server required</p>
                        </div>
                    </template>

                    <div class="space-y-4">
                        <div class="flex items-center gap-2">
                            <UFieldGroup class="flex-1 min-w-0">
                                <UInput
                                    :model-value="inviteUrl"
                                    aria-label="Invite link"
                                    readonly
                                    size="md"
                                    class="flex-1 font-mono text-sm"
                                />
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

                        <div class="divide-y divide-default border-t border-default pt-1">
                            <div
                                v-for="m in auth.members"
                                :key="m.id"
                                class="py-3 flex items-center justify-between gap-3"
                            >
                                <div class="flex items-center gap-3 min-w-0">
                                    <UAvatar
                                        :src="m.avatar_url ?? undefined"
                                        :alt="m.name"
                                        size="sm"
                                        class="shrink-0"
                                    />
                                    <div class="min-w-0">
                                        <p class="text-sm sm:text-base font-medium text-highlighted truncate">
                                            {{ m.name }}
                                        </p>
                                        <p class="text-xs sm:text-sm text-muted truncate">{{ m.email }}</p>
                                    </div>
                                </div>
                                <div class="flex items-center gap-2 shrink-0">
                                    <UBadge
                                        size="sm"
                                        :color="m.role === 'owner' ? 'primary' : 'neutral'"
                                        variant="subtle"
                                    >
                                        {{ m.role }}
                                    </UBadge>
                                    <UTooltip
                                        v-if="props.isOwner && m.role !== 'owner' && !isDemo"
                                        text="Reset password"
                                    >
                                        <UButton
                                            size="xs"
                                            color="neutral"
                                            variant="ghost"
                                            icon="i-lucide-key-round"
                                            :aria-label="`Reset password for ${m.name}`"
                                            @click="createResetLink(m.id, m.name)"
                                        />
                                    </UTooltip>
                                    <UButton
                                        v-if="props.isOwner && m.id !== auth.user?.id"
                                        size="xs"
                                        color="error"
                                        variant="ghost"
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
                                    Currencies &amp; Exchange Rates
                                </h2>
                                <p class="text-sm text-muted mt-0.5">
                                    Auto-updated daily · Add any world currency or pin custom overrides
                                </p>
                            </div>
                            <UButton
                                size="md"
                                color="primary"
                                variant="soft"
                                icon="i-lucide-refresh-cw"
                                label="Refresh Live"
                                @click="refreshLiveRates"
                            />
                        </div>
                    </template>

                    <div class="space-y-6">
                        <div
                            class="rounded-xl border border-default bg-elevated/40 px-4 py-3 flex items-start gap-3 text-xs sm:text-sm text-muted"
                        >
                            <UIcon name="i-lucide-info" class="size-4 text-primary shrink-0 mt-0.5" />
                            <p class="leading-relaxed">
                                Live mid-market rates are sourced from
                                <a
                                    href="https://www.exchangerate-api.com"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="font-medium text-default underline underline-offset-2 hover:text-primary"
                                >
                                    ExchangeRate-API Open
                                </a>
                                (<span class="font-mono text-xs">open.er-api.com</span>, 160+ ISO currencies), synced
                                automatically every day at <span class="font-medium text-default">07:00 UTC</span> and
                                cached for 12 hours. Use <span class="font-medium text-default">Refresh Live</span> for
                                an immediate fetch; rates marked <span class="font-medium text-default">manual</span>
                                are never overwritten.
                            </p>
                        </div>

                        <form
                            v-if="props.isOwner && addableCurrencyOptions.length > 0"
                            class="flex flex-col sm:flex-row sm:items-end gap-3 pb-4 border-b border-default"
                            @submit.prevent="addHouseholdCurrency"
                        >
                            <UFormField label="Add currency to household" class="flex-1 min-w-0">
                                <USelectMenu
                                    v-model="addCurrencyCode"
                                    :items="addableCurrencyOptions"
                                    value-key="value"
                                    placeholder="Search 160+ world currencies (e.g. CHF, JPY, CZK)..."
                                    size="md"
                                    class="w-full"
                                >
                                    <template #item-label="{ item }">
                                        <span class="inline-flex items-center gap-2.5 min-w-0">
                                            <span
                                                class="font-mono font-semibold text-xs text-highlighted bg-elevated ring-1 ring-inset ring-default rounded px-1.5 py-0.5 w-11 text-center shrink-0"
                                            >
                                                {{ item.value }}
                                            </span>
                                            <span class="truncate">{{ item.name }}</span>
                                        </span>
                                    </template>
                                </USelectMenu>
                            </UFormField>
                            <div class="flex justify-end shrink-0">
                                <UButton
                                    type="submit"
                                    size="md"
                                    color="primary"
                                    icon="i-lucide-plus"
                                    :disabled="!addCurrencyCode"
                                    :loading="addingCurrency"
                                    label="Add Currency"
                                />
                            </div>
                        </form>

                        <div class="divide-y divide-default text-sm">
                            <div
                                v-for="r in props.rates"
                                :key="r.id"
                                class="py-3 first:pt-0 flex items-center justify-between gap-3"
                            >
                                <span class="font-mono font-medium text-highlighted tracking-tight">
                                    {{ r.base_currency }} → {{ r.quote_currency }}
                                </span>
                                <div class="flex items-center gap-2.5">
                                    <span class="font-mono text-sm sm:text-base tabular-nums text-default">
                                        {{ r.rate }}
                                    </span>
                                    <UBadge size="sm" :color="r.is_manual ? 'warning' : 'neutral'" variant="subtle">
                                        {{ r.is_manual ? 'manual' : 'auto' }}
                                    </UBadge>
                                    <UButton
                                        v-if="props.isOwner"
                                        size="xs"
                                        color="error"
                                        variant="ghost"
                                        icon="i-lucide-trash-2"
                                        :aria-label="`Remove ${r.base_currency} to ${r.quote_currency} rate`"
                                        @click="removeRate(r.id, `${r.base_currency} → ${r.quote_currency}`)"
                                    />
                                </div>
                            </div>
                        </div>

                        <form
                            v-if="props.isOwner"
                            class="rounded-xl border border-default bg-elevated/40 p-4 sm:p-5 space-y-4"
                            @submit.prevent="saveRate"
                        >
                            <div>
                                <p class="text-sm font-semibold text-highlighted">Pin or override a rate</p>
                                <p class="text-xs text-muted mt-0.5">Set a custom exchange rate for this household</p>
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                                <UFormField label="From" name="base_currency">
                                    <USelect
                                        v-model="rateForm.base_currency"
                                        :items="currencyOptions"
                                        size="md"
                                        class="w-full"
                                    />
                                </UFormField>
                                <UFormField label="To" name="quote_currency">
                                    <USelect
                                        v-model="rateForm.quote_currency"
                                        :items="currencyOptions"
                                        size="md"
                                        class="w-full"
                                    />
                                </UFormField>
                                <UFormField label="Rate" name="rate" :error="rateForm.errors.rate">
                                    <UInput
                                        v-model="rateForm.rate"
                                        size="md"
                                        placeholder="4.11"
                                        class="w-full"
                                        required
                                    />
                                </UFormField>
                            </div>

                            <USwitch v-model="rateForm.is_manual" size="md" label="Pin manual (skip auto-sync)" />

                            <div class="flex justify-end pt-1">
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
            </div>

            <!-- TAB 2: ACCOUNT SETTINGS (1-column) -->
            <div v-else class="space-y-6">
                <!-- Profile & Avatar -->
                <UCard>
                    <template #header>
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Profile &amp; Avatar
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Update your personal name, email, and profile photo</p>
                        </div>
                    </template>

                    <form class="space-y-5" @submit.prevent="saveProfile">
                        <div class="flex flex-wrap items-center gap-4">
                            <UAvatar
                                :src="profileForm.avatar_url || undefined"
                                :alt="profileForm.name || auth.user?.name || 'User'"
                                size="3xl"
                                class="shrink-0 ring-2 ring-default"
                            />
                            <div class="space-y-2 min-w-0 flex-1">
                                <div class="flex flex-wrap items-center gap-2">
                                    <input
                                        ref="avatarInputRef"
                                        type="file"
                                        accept="image/png,image/jpeg,image/webp,image/gif"
                                        class="hidden"
                                        @change="onAvatarSelected"
                                    />
                                    <UButton
                                        type="button"
                                        size="sm"
                                        color="neutral"
                                        variant="outline"
                                        icon="i-lucide-upload"
                                        :loading="avatarProcessing"
                                        label="Upload photo"
                                        @click="triggerAvatarPicker"
                                    />
                                    <UButton
                                        v-if="profileForm.avatar_url"
                                        type="button"
                                        size="sm"
                                        color="error"
                                        variant="ghost"
                                        icon="i-lucide-trash-2"
                                        label="Remove"
                                        @click="removeAvatar"
                                    />
                                </div>
                                <p class="text-xs text-muted">PNG, JPG, WebP, or GIF · auto-cropped to 256×256</p>
                                <p v-if="avatarError || profileForm.errors.avatar_url" class="text-xs text-error">
                                    {{ avatarError ?? profileForm.errors.avatar_url }}
                                </p>
                            </div>
                        </div>

                        <UFormField label="Display Name" name="name" :error="profileForm.errors.name">
                            <UInput v-model="profileForm.name" size="md" class="w-full" required />
                        </UFormField>

                        <UFormField label="Email Address" name="email" :error="profileForm.errors.email">
                            <UInput v-model="profileForm.email" type="email" size="md" class="w-full" required />
                        </UFormField>

                        <div class="flex justify-end pt-1">
                            <UButton
                                type="submit"
                                color="primary"
                                size="md"
                                :loading="profileForm.processing"
                                label="Save Profile"
                            />
                        </div>
                    </form>
                </UCard>

                <!-- Public Gift Wishlist -->
                <UCard>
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

                    <div class="space-y-4">
                        <form @submit.prevent="savePublicProfile">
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
                                    aria-label="Public wishlist link"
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

                <!-- Change Password -->
                <UCard>
                    <template #header>
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Change Password
                            </h2>
                            <p class="text-sm text-muted mt-0.5">Use a strong password with at least 8 characters</p>
                        </div>
                    </template>

                    <form class="space-y-4" @submit.prevent="savePassword">
                        <UFormField
                            label="Current Password"
                            name="current_password"
                            :error="passwordForm.errors.current_password"
                        >
                            <UInput
                                v-model="passwordForm.current_password"
                                type="password"
                                autocomplete="current-password"
                                size="md"
                                class="w-full"
                                required
                            />
                        </UFormField>

                        <UFormField label="New Password" name="password" :error="passwordForm.errors.password">
                            <UInput
                                v-model="passwordForm.password"
                                type="password"
                                autocomplete="new-password"
                                size="md"
                                class="w-full"
                                required
                            />
                        </UFormField>

                        <UFormField
                            label="Confirm New Password"
                            name="password_confirmation"
                            :error="passwordForm.errors.password_confirmation"
                        >
                            <UInput
                                v-model="passwordForm.password_confirmation"
                                type="password"
                                autocomplete="new-password"
                                size="md"
                                class="w-full"
                                required
                            />
                        </UFormField>

                        <div class="flex justify-end pt-1">
                            <UButton
                                type="submit"
                                color="primary"
                                size="md"
                                :loading="passwordForm.processing"
                                label="Update Password"
                            />
                        </div>
                    </form>
                </UCard>

                <!-- Two-Factor Authentication -->
                <UCard>
                    <template #header>
                        <div>
                            <h2 class="text-base sm:text-lg font-semibold text-highlighted leading-snug">
                                Two-Factor Authentication (TOTP)
                            </h2>
                            <p class="text-sm text-muted mt-0.5">
                                Optional authenticator app protection for your account
                            </p>
                        </div>
                    </template>

                    <div v-if="auth.user?.has_two_factor" class="space-y-4">
                        <UAlert
                            color="success"
                            variant="subtle"
                            icon="i-lucide-shield-check"
                            title="Two-factor authentication is enabled"
                        />
                        <div
                            v-if="props.recoveryCodes?.length"
                            class="rounded-xl bg-elevated/60 p-4 border border-default space-y-3"
                        >
                            <div class="flex items-center justify-between gap-2 flex-wrap">
                                <p class="text-xs font-semibold uppercase tracking-wide text-muted">Recovery Codes</p>
                                <div class="flex items-center gap-1.5">
                                    <UButton
                                        size="xs"
                                        color="neutral"
                                        variant="outline"
                                        :icon="showRecoveryCodes ? 'i-lucide-eye-off' : 'i-lucide-eye'"
                                        :label="showRecoveryCodes ? 'Hide' : 'Reveal'"
                                        @click="showRecoveryCodes = !showRecoveryCodes"
                                    />
                                    <UButton
                                        size="xs"
                                        color="neutral"
                                        variant="outline"
                                        :icon="copiedRecoveryCodes ? 'i-lucide-check' : 'i-lucide-copy'"
                                        :label="copiedRecoveryCodes ? 'Copied' : 'Copy'"
                                        @click="copyRecoveryCodes(props.recoveryCodes.join('\n'))"
                                    />
                                </div>
                            </div>
                            <div
                                class="grid grid-cols-2 sm:grid-cols-4 gap-2 font-mono text-xs text-default transition-[filter] duration-150"
                                :class="showRecoveryCodes ? '' : 'blur-sm select-none'"
                            >
                                <span v-for="code in props.recoveryCodes" :key="code">{{ code }}</span>
                            </div>
                        </div>
                        <div class="flex justify-end">
                            <UButton color="error" variant="soft" size="md" label="Disable 2FA" @click="disable2fa" />
                        </div>
                    </div>

                    <div v-else-if="props.pendingTwoFactor" class="space-y-4 max-w-md">
                        <p class="text-sm text-muted">Scan this QR code with your authenticator app, then confirm:</p>
                        <div
                            class="inline-flex items-center justify-center bg-white p-3 rounded-xl border border-default overflow-hidden"
                        >
                            <!-- eslint-disable-next-line vue/no-v-html -->
                            <div
                                class="size-44 [&>svg]:w-full [&>svg]:h-full [&>svg]:block"
                                v-html="props.pendingTwoFactor.qrCode"
                            />
                        </div>
                        <p class="text-xs font-mono text-muted break-all">Secret: {{ props.pendingTwoFactor.key }}</p>
                        <form class="space-y-4" @submit.prevent="confirm2fa">
                            <UFormField label="6-digit code" name="code" :error="confirm2faForm.errors.code">
                                <UPinInput
                                    v-model="confirm2faDigits"
                                    type="number"
                                    :length="6"
                                    :separator="3"
                                    otp
                                    size="lg"
                                    placeholder="○"
                                    autofocus
                                    @complete="confirm2fa"
                                />
                            </UFormField>
                            <div class="flex justify-end">
                                <UButton
                                    type="submit"
                                    color="primary"
                                    size="md"
                                    :loading="confirm2faForm.processing"
                                    :disabled="confirm2faCode.length !== 6"
                                    label="Confirm & Enable"
                                />
                            </div>
                        </form>
                    </div>

                    <div v-else class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                        <p class="text-sm text-muted leading-relaxed">
                            Protect your household finances with an authenticator app such as Google Authenticator,
                            1Password, or Authy.
                        </p>
                        <div class="flex justify-end shrink-0">
                            <UButton
                                color="primary"
                                variant="soft"
                                size="md"
                                icon="i-lucide-shield"
                                label="Enable Two-Factor Auth"
                                @click="enable2fa"
                            />
                        </div>
                    </div>
                </UCard>
            </div>
        </div>

        <!-- New Household Modal -->
        <UModal v-model:open="newHouseholdOpen" title="Create New Household">
            <template #body>
                <form class="space-y-4" @submit.prevent="createHousehold">
                    <UFormField label="Household Name" name="name">
                        <UInput
                            v-model="newHouseholdName"
                            size="md"
                            placeholder="e.g. Personal, Vacation Fund"
                            class="w-full"
                            required
                        />
                    </UFormField>
                    <UFormField label="Base Currency" name="base_currency">
                        <USelectMenu
                            v-model="newHouseholdCurrency"
                            :items="availableCurrencyOptions"
                            value-key="value"
                            size="md"
                            class="w-full"
                        >
                            <template #item-label="{ item }">
                                <span class="inline-flex items-center gap-2.5 min-w-0">
                                    <span
                                        class="font-mono font-semibold text-xs text-highlighted bg-elevated ring-1 ring-inset ring-default rounded px-1.5 py-0.5 w-11 text-center shrink-0"
                                    >
                                        {{ item.value }}
                                    </span>
                                    <span class="truncate">{{ item.name }}</span>
                                </span>
                            </template>
                        </USelectMenu>
                    </UFormField>
                    <div class="flex justify-end gap-2 pt-2">
                        <UButton
                            variant="ghost"
                            color="neutral"
                            size="md"
                            label="Cancel"
                            @click="newHouseholdOpen = false"
                        />
                        <UButton type="submit" color="primary" size="md" :loading="newHouseholdSaving" label="Create" />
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

        <UModal
            v-model:open="resetLinkOpen"
            title="Password Reset Link"
            :description="`Send this link to ${resetLink?.name ?? ''}. It works once, for 24 hours.`"
        >
            <template #body>
                <UFieldGroup class="w-full">
                    <UInput
                        :model-value="resetLink?.url"
                        aria-label="Password reset link"
                        readonly
                        class="flex-1 font-mono text-sm"
                    />
                    <UButton
                        color="neutral"
                        variant="outline"
                        :icon="copiedResetLink ? 'i-lucide-check' : 'i-lucide-copy'"
                        :label="copiedResetLink ? 'Copied' : 'Copy'"
                        @click="copyResetLink(resetLink?.url ?? '')"
                    />
                </UFieldGroup>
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
        />
    </AppLayout>
</template>
