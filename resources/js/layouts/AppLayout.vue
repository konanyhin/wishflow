<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import type { NavigationMenuItem } from '@nuxt/ui';
import { useColorMode } from '@vueuse/core';
import { computed, watch } from 'vue';
import type { SharedAuth } from '@/types';

const props = defineProps<{
    title: string;
}>();

const page = usePage();
const toast = useToast();
const colorMode = useColorMode();

const auth = computed(
    () =>
        (page.props.auth as SharedAuth | undefined) ?? {
            user: null,
            currentHousehold: null,
            households: [],
            members: [],
        },
);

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
    { label: 'Dashboard', icon: 'i-lucide-layout-dashboard', to: '/', active: page.url === '/' },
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

const householdMenuItems = computed(() => [
    auth.value.households.map((h) => ({
        label: h.name,
        icon: h.id === auth.value.currentHousehold?.id ? 'i-lucide-check' : 'i-lucide-home',
        onSelect: () => {
            if (h.id !== auth.value.currentHousehold?.id) {
                router.post('/settings/households/switch', { household_id: h.id });
            }
        },
    })),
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
        <UDashboardGroup>
            <UDashboardSidebar collapsible resizable class="bg-elevated/40">
                <template #header="{ collapsed }">
                    <div class="flex items-center gap-3 px-1 w-full">
                        <div
                            class="size-8 rounded-lg bg-primary text-inverted flex items-center justify-center font-bold text-sm shrink-0"
                        >
                            W
                        </div>
                        <div v-if="!collapsed" class="min-w-0 flex-1">
                            <p class="font-semibold text-sm text-highlighted leading-tight truncate">Wishflow</p>
                            <p class="text-xs text-muted leading-tight truncate mt-0.5">
                                {{ auth.currentHousehold?.name ?? 'Household' }}
                            </p>
                        </div>
                    </div>
                </template>

                <template #default="{ collapsed }">
                    <div v-if="!collapsed && auth.households.length > 1" class="px-1 mb-3">
                        <UDropdownMenu :items="householdMenuItems" class="w-full">
                            <UButton
                                color="neutral"
                                variant="outline"
                                size="sm"
                                block
                                trailing-icon="i-lucide-chevrons-up-down"
                                :label="auth.currentHousehold?.name ?? 'Select household'"
                            />
                        </UDropdownMenu>
                    </div>

                    <UNavigationMenu :collapsed="collapsed" :items="navItems" orientation="vertical" />
                </template>

                <template #footer="{ collapsed }">
                    <div class="flex items-center justify-between gap-2 w-full">
                        <div v-if="!collapsed" class="min-w-0">
                            <p class="text-sm font-medium text-highlighted leading-tight truncate">
                                {{ auth.user?.name }}
                            </p>
                            <p class="text-xs text-muted leading-tight truncate mt-0.5">
                                {{ auth.user?.email }}
                            </p>
                        </div>
                        <div class="flex items-center gap-1 shrink-0">
                            <UTooltip text="Toggle color mode">
                                <UButton
                                    color="neutral"
                                    variant="ghost"
                                    size="sm"
                                    :icon="colorMode === 'dark' ? 'i-lucide-sun' : 'i-lucide-moon'"
                                    aria-label="Toggle theme"
                                    @click="toggleTheme"
                                />
                            </UTooltip>
                            <UTooltip text="Sign out">
                                <UButton
                                    color="neutral"
                                    variant="ghost"
                                    size="sm"
                                    icon="i-lucide-log-out"
                                    aria-label="Sign out"
                                    @click="logout"
                                />
                            </UTooltip>
                        </div>
                    </div>
                </template>
            </UDashboardSidebar>

            <UDashboardPanel>
                <template #header>
                    <UDashboardNavbar :title="props.title">
                        <template #leading>
                            <UDashboardSidebarCollapse />
                        </template>
                        <template #right>
                            <div class="flex items-center gap-2">
                                <slot name="actions" />
                                <UButton
                                    v-if="!page.url.startsWith('/wishlist')"
                                    to="/wishlist"
                                    size="sm"
                                    color="primary"
                                    icon="i-lucide-plus"
                                    label="Add Wish"
                                />
                            </div>
                        </template>
                    </UDashboardNavbar>
                </template>

                <template #body>
                    <div class="p-4 sm:p-6 lg:p-8 max-w-6xl mx-auto w-full space-y-6">
                        <slot />
                    </div>
                </template>
            </UDashboardPanel>
        </UDashboardGroup>
    </UApp>
</template>
