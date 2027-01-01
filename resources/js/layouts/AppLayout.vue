<script setup lang="ts">
import { Head, router, usePage } from '@inertiajs/vue3';
import type { NavigationMenuItem } from '@nuxt/ui';
import { useClipboard, useLocalStorage } from '@vueuse/core';
import { computed, watch } from 'vue';
import HouseholdMenu from '@/components/HouseholdMenu.vue';
import type { DemoConfig, SharedAuth } from '@/types';

const props = defineProps<{
    /** Page name, as in the sidebar. */
    title: string;
    heading: string;
    description: string;
}>();

const page = usePage();
const toast = useToast();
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

function logout() {
    router.post('/logout');
}
</script>

<template>
    <UApp>
        <Head :title="props.title" />

        <UDashboardGroup unit="rem" storage="local" storage-key="wishflow-dashboard">
            <UDashboardSidebar
                id="main"
                v-model:collapsed="sidebarCollapsed"
                collapsible
                resizable
                :default-size="15"
                :min-size="14"
                :max-size="22"
                :ui="{ root: 'bg-elevated/40', content: 'bg-default' }"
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
                        :ui="{ list: 'space-y-1', link: collapsed ? 'p-2 justify-center' : 'px-3 py-2 gap-2' }"
                    />
                </template>

                <template #footer="{ collapsed }">
                    <div class="flex w-full items-center gap-2 py-2" :class="{ 'flex-col': collapsed }">
                        <UTooltip
                            :disabled="!collapsed"
                            :text="auth.user?.name ?? 'Account'"
                            :delay-duration="0"
                            :content="{ side: 'right' }"
                        >
                            <UUser
                                :name="auth.user?.name"
                                :description="auth.user?.email"
                                :avatar="{ src: auth.user?.avatar_url ?? undefined }"
                                :class="collapsed ? '' : 'min-w-0 flex-1'"
                                :ui="{
                                    wrapper: collapsed ? 'sr-only' : 'min-w-0',
                                    name: 'truncate',
                                    description: 'truncate',
                                }"
                            />
                        </UTooltip>
                        <div class="flex shrink-0" :class="{ 'flex-col': collapsed }">
                            <UTooltip
                                text="Toggle color mode"
                                :delay-duration="0"
                                :content="collapsed ? { side: 'right' } : undefined"
                            >
                                <UColorModeButton />
                            </UTooltip>
                            <UTooltip
                                text="Sign out"
                                :delay-duration="0"
                                :content="collapsed ? { side: 'right' } : undefined"
                            >
                                <UButton
                                    color="neutral"
                                    variant="ghost"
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
                        <!-- The side padding keeps the navbar on the same edges as the centered page content. -->
                        <UDashboardNavbar
                            :title="props.title"
                            :ui="{
                                root: 'bg-default sm:px-[max(--spacing(6),calc((100%-var(--ui-container))/2))]',
                                title: 'text-lg max-[22.5rem]:text-base',
                                right: 'gap-2',
                            }"
                        >
                            <template #leading>
                                <UDashboardSidebarCollapse class="-ms-2" />
                            </template>
                            <template #right>
                                <UTooltip
                                    :text="copiedPublicUrl ? 'Copied public wishlist URL' : 'Copy public wishlist URL'"
                                    :kbds="['shift', 'L']"
                                >
                                    <UButton
                                        color="neutral"
                                        variant="ghost"
                                        :icon="copiedPublicUrl ? 'i-lucide-check' : 'i-lucide-share-2'"
                                        aria-label="Copy public wishlist URL"
                                        class="max-sm:hidden"
                                        @click="copyPublicWishlist"
                                    />
                                </UTooltip>
                                <slot name="actions" />
                            </template>
                        </UDashboardNavbar>
                        <UAlert
                            v-if="demo?.enabled"
                            color="info"
                            variant="soft"
                            icon="i-lucide-flask-conical"
                            title="Live Demo"
                            :description="`Data resets automatically every ${demo.resetHours ?? 2} hours. Account credentials, avatars, and 2FA are locked.`"
                            :ui="{
                                root: 'rounded-none border-b border-default sm:px-[max(--spacing(6),calc((100%-var(--ui-container))/2))]',
                            }"
                        />
                    </header>
                </template>

                <template #body>
                    <main class="mx-auto flex w-full max-w-(--ui-container) flex-col gap-6">
                        <UPageHeader :as="{ title: 'h2' }" :title="props.heading" :description="props.description">
                            <div
                                v-if="$slots.controls"
                                class="mt-4 min-w-0 sm:col-start-2 sm:row-span-2 sm:row-start-1 sm:mt-0"
                            >
                                <slot name="controls" />
                            </div>
                        </UPageHeader>
                        <slot />
                    </main>
                </template>
            </UDashboardPanel>
        </UDashboardGroup>
    </UApp>
</template>
