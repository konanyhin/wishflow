<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import type { NavigationMenuItem } from '@nuxt/ui';
import AppLogo from '@/components/AppLogo.vue';

const props = defineProps<{
    title: string;
    navItems?: NavigationMenuItem[];
}>();
</script>

<!-- Header, content, and footer of the pages that open without an account. -->
<template>
    <UApp>
        <Head :title="props.title" />

        <div class="flex min-h-svh flex-col bg-elevated/40">
            <UHeader title="Wishflow" :toggle="Boolean(props.navItems)">
                <template #title>
                    <AppLogo show-wordmark />
                </template>

                <UNavigationMenu v-if="props.navItems" :items="props.navItems" />

                <template #right>
                    <UColorModeButton />
                    <slot name="actions" />
                </template>

                <template v-if="props.navItems" #body>
                    <UNavigationMenu :items="props.navItems" orientation="vertical" />
                    <div class="mt-4 flex flex-col gap-2 border-t border-default pt-4">
                        <slot name="menu-actions" />
                    </div>
                </template>
            </UHeader>

            <UMain class="flex-1">
                <slot />
            </UMain>

            <UFooter :ui="{ root: 'border-t border-default bg-default' }">
                <template #left>
                    <span class="inline-flex items-center gap-2 text-sm text-muted max-sm:flex-col max-sm:text-center">
                        <AppLogo size="sm" />
                        Wishflow · Open-source household finance &amp; wishlists
                    </span>
                </template>
                <template #right>
                    <UButton to="/login" color="neutral" variant="ghost" label="Sign In" />
                    <UButton
                        to="https://github.com/konanyhin/wishflow"
                        target="_blank"
                        color="neutral"
                        variant="ghost"
                        icon="i-lucide-github"
                        aria-label="Wishflow on GitHub"
                    />
                </template>
            </UFooter>
        </div>
    </UApp>
</template>
