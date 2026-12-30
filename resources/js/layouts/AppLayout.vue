<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import type { NavigationMenuItem } from '@nuxt/ui';
import { useColorMode } from '@vueuse/core';
import { computed, watch } from 'vue';
import AppLogo from '@/components/AppLogo.vue';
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
            <UDashboardSidebar collapsible resizable :default-size="18" class="bg-elevated/40 lg:min-w-60">
                <template #header="{ collapsed }">
                    <div class="flex items-center gap-3 px-1 w-full">
                        <AppLogo size="md" />
                        <div v-if="!collapsed" class="min-w-0 flex-1">
                            <p class="font-semibold text-base text-highlighted leading-tight truncate">Wishflow</p>
                            <p class="text-sm text-muted leading-tight truncate mt-0.5">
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
                                size="md"
                                block
                                trailing-icon="i-lucide-chevrons-up-down"
                                :label="auth.currentHousehold?.name ?? 'Select household'"
                            />
                        </UDropdownMenu>
                    </div>

                    <UNavigationMenu
                        :collapsed="collapsed"
                        :items="navItems"
                        orientation="vertical"
                        :ui="{
                            list: 'space-y-1',
                            link: 'text-base font-medium py-2.5 px-3 gap-3 rounded-lg',
                            linkLeadingIcon: 'size-5',
                        }"
                    />
                </template>

                <template #footer="{ collapsed }">
                    <div class="flex items-center justify-between gap-2 w-full py-1">
                        <div v-if="!collapsed" class="min-w-0">
                            <p class="text-sm font-semibold text-highlighted leading-tight truncate">
                                {{ auth.user?.name }}
                            </p>
                            <p class="text-xs text-muted leading-tight truncate mt-0.5">
                                {{ auth.user?.email }}
                            </p>
                        </div>
                        <div class="flex items-center gap-2 shrink-0">
                            <UTooltip text="Toggle color mode">
                                <UButton
                                    color="neutral"
                                    variant="ghost"
                                    size="md"
                                    :icon="colorMode === 'dark' ? 'i-lucide-sun' : 'i-lucide-moon'"
                                    aria-label="Toggle theme"
                                    @click="toggleTheme"
                                />
                            </UTooltip>
                            <UTooltip text="Sign out">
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
                    <UDashboardNavbar
                        :title="props.title"
                        :ui="{ root: 'bg-default', title: 'text-base sm:text-lg font-semibold' }"
                    >
                        <template #leading>
                            <UDashboardSidebarCollapse />
                        </template>
                        <template #right>
                            <div class="flex items-center gap-2 shrink-0">
                                <slot name="actions" />
                            </div>
                        </template>
                    </UDashboardNavbar>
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
