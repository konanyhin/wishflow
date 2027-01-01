<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import type { NavigationMenuItem } from '@nuxt/ui';
import { useClipboard, useColorMode, useLocalStorage } from '@vueuse/core';
import { computed, watch } from 'vue';
import HouseholdMenu from '@/components/HouseholdMenu.vue';
import type { DemoConfig, SharedAuth } from '@/types';

const props = defineProps<{
    title: string;
}>();

const page = usePage();
const toast = useToast();
const colorMode = useColorMode();
const sidebarCollapsed = useLocalStorage('wishflow:sidebar-collapsed', false);
const { copy: copyPublicUrl, copied: copiedPublicUrl } = useClipboard({ copiedDuring: 2000 });

const demo = computed(() => (page.props.demo as DemoConfig | undefined) ?? null);

const auth = computed(
    () =>
        (page.props.auth as SharedAuth | undefined) ?? {
            user: null,
            currentHousehold: null,
            households: [],
            members: [],
        },
);

const publicWishlistUrl = computed(() => {
    const username = auth.value.user?.username;
    if (!username || typeof window === 'undefined') return '';
    return `${window.location.origin}/u/${username}`;
});

async function copyPublicWishlist() {
    if (!publicWishlistUrl.value) {
        toast.add({
            title: 'Set a username first',
            description: 'Add a username in Account Settings to get your public wishlist URL.',
            color: 'warning',
        });
        router.visit('/settings');
        return;
    }

    await copyPublicUrl(publicWishlistUrl.value);
    toast.add({
        title: 'Public wishlist link copied',
        description: publicWishlistUrl.value,
        color: 'success',
    });
}

defineShortcuts({
    shift_l: () => {
        void copyPublicWishlist();
    },
});

watch(
    () =>
        (page.props as Record<string, unknown>).flash as
            | {
                  toast?: {
                      title: string;
                      description?: string;
                      color?: 'primary' | 'secondary' | 'success' | 'info' | 'warning' | 'error' | 'neutral';
                  };
              }
            | undefined,
    (flash) => {
        if (flash?.toast?.title) {
            toast.add({
                title: flash.toast.title,
                description: flash.toast.description,
                color: flash.toast.color ?? 'primary',
            });
        }
    },
    { immediate: true, deep: true },
);

const navItems = computed<NavigationMenuItem[]>(() => [
    { label: 'Dashboard', icon: 'i-lucide-layout-dashboard', to: '/dashboard', active: page.url === '/dashboard' },
    { label: 'Wishlist', icon: 'i-lucide-sparkles', to: '/wishlist', active: page.url.startsWith('/wishlist') },
    {
        label: 'Cash Flow',
        icon: 'i-lucide-arrow-left-right',
        to: '/cashflow',
        active: page.url.startsWith('/cashflow'),
    },
    { label: 'Savings', icon: 'i-lucide-piggy-bank', to: '/savings', active: page.url.startsWith('/savings') },
    { label: 'Settings', icon: 'i-lucide-settings', to: '/settings', active: page.url.startsWith('/settings') },
]);

function toggleTheme() {
    colorMode.value = colorMode.value === 'dark' ? 'light' : 'dark';
}

function logout() {
    router.post('/logout');
}
</script>

<template>
    <UApp>
        <UDashboardGroup storage="local" storage-key="wishflow-dashboard">
            <UDashboardSidebar
                id="main"
                v-model:collapsed="sidebarCollapsed"
                collapsible
                resizable
                :default-size="16"
                :min-size="14"
                :max-size="22"
                :ui="{
                    root: 'bg-elevated/40',
                    content: 'bg-default',
                }"
            >
                <template #header="{ collapsed }">
                    <HouseholdMenu :collapsed="collapsed" />
                </template>

                <template #default="{ collapsed }">
                    <UNavigationMenu
                        :collapsed="collapsed"
                        :items="navItems"
                        orientation="vertical"
                        tooltip
                        :ui="{
                            list: 'space-y-1',
                            link: collapsed
                                ? 'p-2 justify-center rounded-lg'
                                : 'text-base font-medium py-2.5 px-3 gap-3 rounded-lg',
                            linkLeadingIcon: 'size-5',
                        }"
                    />
                </template>

                <template #footer="{ collapsed }">
                    <div
                        class="flex w-full py-1"
                        :class="collapsed ? 'flex-col items-center gap-1.5' : 'items-center justify-between gap-2'"
                    >
                        <div v-if="!collapsed" class="flex items-center gap-2.5 min-w-0">
                            <UAvatar
                                :src="auth.user?.avatar_url ?? undefined"
                                :alt="auth.user?.name ?? 'User'"
                                size="sm"
                                class="shrink-0"
                            />
                            <div class="min-w-0">
                                <p class="text-sm font-semibold text-highlighted leading-tight truncate">
                                    {{ auth.user?.name }}
                                </p>
                                <p class="text-xs text-muted leading-tight truncate mt-0.5">
                                    {{ auth.user?.email }}
                                </p>
                            </div>
                        </div>
                        <UTooltip
                            v-else
                            :text="auth.user?.name ?? 'Account'"
                            :delay-duration="0"
                            :content="{ side: 'right' }"
                        >
                            <UAvatar
                                :src="auth.user?.avatar_url ?? undefined"
                                :alt="auth.user?.name ?? 'User'"
                                size="sm"
                                class="shrink-0"
                            />
                        </UTooltip>
                        <div
                            class="flex shrink-0"
                            :class="collapsed ? 'flex-col items-center gap-1.5' : 'items-center gap-1'"
                        >
                            <UTooltip
                                text="Toggle color mode"
                                :delay-duration="0"
                                :content="collapsed ? { side: 'right' } : undefined"
                            >
                                <UButton
                                    color="neutral"
                                    variant="ghost"
                                    size="md"
                                    :icon="colorMode === 'dark' ? 'i-lucide-sun' : 'i-lucide-moon'"
                                    aria-label="Toggle theme"
                                    @click="toggleTheme"
                                />
                            </UTooltip>
                            <UTooltip
                                text="Sign out"
                                :delay-duration="0"
                                :content="collapsed ? { side: 'right' } : undefined"
                            >
                                <UButton
                                    color="neutral"
                                    variant="ghost"
                                    size="md"
                                    icon="i-lucide-log-out"
                                    aria-label="Sign out"
                                    @click="logout"
                                />
                            </UTooltip>
                        </div>
                    </div>
                </template>
            </UDashboardSidebar>

            <UDashboardPanel :ui="{ body: 'bg-elevated/40' }">
                <template #header>
                    <header>
                        <UDashboardNavbar
                            :title="props.title"
                            :ui="{ root: 'bg-default', title: 'text-base sm:text-lg font-semibold' }"
                        >
                            <template #leading>
                                <UDashboardSidebarCollapse />
                            </template>
                            <template #right>
                                <div class="flex items-center gap-2 shrink-0">
                                    <UTooltip
                                        :text="
                                            copiedPublicUrl ? 'Copied public wishlist URL' : 'Copy public wishlist URL'
                                        "
                                        :kbds="['shift', 'L']"
                                    >
                                        <UButton
                                            size="md"
                                            color="neutral"
                                            variant="ghost"
                                            :icon="copiedPublicUrl ? 'i-lucide-check' : 'i-lucide-share-2'"
                                            aria-label="Copy public wishlist URL"
                                            @click="copyPublicWishlist"
                                        />
                                    </UTooltip>
                                    <slot name="actions" />
                                </div>
                            </template>
                        </UDashboardNavbar>
                        <div
                            v-if="demo?.enabled"
                            class="border-b border-default bg-primary/10 px-4 py-2 text-center text-xs sm:text-sm text-highlighted flex items-center justify-center gap-2 flex-wrap"
                        >
                            <UIcon name="i-lucide-flask-conical" class="size-4 text-primary shrink-0" />
                            <span>
                                <strong>Live Demo</strong> — data resets automatically every {{ demo.resetHours ?? 2 }}
                                hours. Account credentials, avatars, and 2FA are locked.
                            </span>
                        </div>
                    </header>
                </template>

                <template #body>
                    <main class="p-4 sm:p-6 lg:p-8 max-w-7xl mx-auto w-full space-y-6 sm:space-y-8">
                        <slot />
                    </main>
                </template>
            </UDashboardPanel>
        </UDashboardGroup>
    </UApp>
</template>
