<script setup lang="ts">
import type { ButtonProps, NavigationMenuItem, PageFeatureProps } from '@nuxt/ui';
import { computed } from 'vue';
import GuestLayout from '@/layouts/GuestLayout.vue';

const props = defineProps<{
    isFirstRun: boolean;
}>();

const navItems: NavigationMenuItem[] = [
    { label: 'Features', to: '#features' },
    { label: 'How It Works', to: '#workflow' },
    { label: 'Self-Hosting', to: '#self-hosting' },
];

const heroLinks = computed<ButtonProps[]>(() =>
    props.isFirstRun
        ? [
              {
                  label: 'Create Household',
                  to: '/register',
                  size: 'xl',
                  icon: 'i-lucide-sparkles',
              },
              {
                  label: 'Sign In',
                  to: '/login',
                  size: 'xl',
                  color: 'neutral',
                  variant: 'outline',
                  trailingIcon: 'i-lucide-arrow-right',
              },
          ]
        : [
              {
                  label: 'Sign In',
                  to: '/login',
                  size: 'xl',
                  icon: 'i-lucide-log-in',
              },
              {
                  label: 'Join with Invite',
                  to: '/register',
                  size: 'xl',
                  color: 'neutral',
                  variant: 'outline',
                  trailingIcon: 'i-lucide-arrow-right',
              },
          ],
);

const ctaLinks = computed<ButtonProps[]>(() =>
    props.isFirstRun
        ? [
              { label: 'Create Household', to: '/register', size: 'xl', icon: 'i-lucide-sparkles' },
              { label: 'Sign In', to: '/login', size: 'xl', color: 'neutral', variant: 'outline' },
          ]
        : [
              { label: 'Sign In', to: '/login', size: 'xl', icon: 'i-lucide-log-in' },
              {
                  label: 'Join with Invite',
                  to: '/register',
                  size: 'xl',
                  color: 'neutral',
                  variant: 'outline',
                  trailingIcon: 'i-lucide-arrow-right',
              },
          ],
);

const coreFeatures: PageFeatureProps[] = [
    {
        title: 'Waterfall Funding Queue',
        description:
            'Automatically allocates savings and monthly surplus across prioritized wishlist groups to calculate realistic purchase ETAs.',
        icon: 'i-lucide-waves',
    },
    {
        title: 'Multi-Currency Cash Flow',
        description:
            'Track monthly, weekly, and yearly incomes and expenses across USD, EUR, GBP, PLN, and more with automatic FX conversion.',
        icon: 'i-lucide-arrow-left-right',
    },
    {
        title: 'Savings & Debt Overview',
        description:
            'Bring bank accounts, piggy banks, cash reserves, and credit balances together into one clear household snapshot.',
        icon: 'i-lucide-piggy-bank',
    },
    {
        title: 'Smart Product Autofill',
        description:
            'Paste any store URL to automatically extract product titles, prices, and pickable gallery images in seconds.',
        icon: 'i-lucide-wand-sparkles',
    },
    {
        title: 'Purchase Prerequisites',
        description:
            'Link items that depend on another purchase — like a TV mount requiring the TV — with warnings before checkout.',
        icon: 'i-lucide-link-2',
    },
    {
        title: 'Shareable Public Gift Lists',
        description:
            'Toggle individual wishes public to publish a clean, sortable /u/username gift registry for friends and family.',
        icon: 'i-lucide-gift',
    },
];

const workflowSteps: PageFeatureProps[] = [
    {
        title: '1. Add cash flow & savings',
        description: 'Log recurring household income, fixed expenses, and current savings accounts in any currency.',
        icon: 'i-lucide-wallet',
    },
    {
        title: '2. Prioritize your wishes',
        description:
            'Group items into draggable Must Have and Optional collections, link prerequisites, and autofill prices from store URLs.',
        icon: 'i-lucide-list-ordered',
    },
    {
        title: '3. Track ETAs & share gift ideas',
        description:
            'Watch your waterfall timeline update live as balances change, and share selected wishes on your public gift page.',
        icon: 'i-lucide-share-2',
    },
];

const selfHostFeatures: PageFeatureProps[] = [
    {
        title: 'Invite-only workspaces',
        description: 'The first account sets up the instance; household members join via private invite codes.',
        icon: 'i-lucide-shield-check',
    },
    {
        title: 'Two-factor security',
        description: 'Protect every household account with TOTP authenticator apps and recovery codes.',
        icon: 'i-lucide-lock',
    },
    {
        title: 'Rust-powered performance',
        description: 'Compiled Laravel Rust backend with PostgreSQL for instant page loads and low memory footprint.',
        icon: 'i-lucide-zap',
    },
];

const sampleWaterfall = [
    {
        name: 'LG OLED C4 55" TV',
        group: 'Living Room',
        priority: 'Must Have',
        price: '$1,399',
        percent: 100,
        eta: 'Funded',
    },
    {
        name: 'Shure MV7+ Microphone',
        group: 'Home Office',
        priority: 'Must Have',
        price: '$279',
        percent: 68,
        eta: '~0.6 mo',
    },
    {
        name: 'BenQ ScreenBar Pro',
        group: 'Nice to Have',
        priority: 'Optional',
        price: '$139',
        percent: 18,
        eta: '~1.2 mo',
    },
];

const householdHighlights = [
    {
        icon: 'i-lucide-users',
        title: 'Multi-Household',
        description: 'Switch between personal and shared family workspaces seamlessly.',
    },
    {
        icon: 'i-lucide-globe',
        title: 'Live FX Rates',
        description: 'Automatic daily exchange rate refreshes with manual override support.',
    },
    {
        icon: 'i-lucide-history',
        title: 'Activity Feed',
        description: 'Transparent log of every balance update, purchase, and new wish.',
    },
    {
        icon: 'i-lucide-sun-moon',
        title: 'Light & Dark Mode',
        description: 'Crafted for comfortable daily use on desktop, tablet, and mobile.',
    },
];
</script>

<template>
    <GuestLayout title="Wishflow — Household Finance & Waterfall Wishlists" :nav-items="navItems">
        <template #actions>
            <UButton to="/login" color="neutral" variant="ghost" label="Sign In" class="max-sm:hidden" />
            <UButton to="/register" :label="props.isFirstRun ? 'Set Up' : 'Join'" />
        </template>

        <template #menu-actions>
            <UButton to="/login" color="neutral" variant="outline" block label="Sign In" />
            <UButton to="/register" block :label="props.isFirstRun ? 'Create Household' : 'Join with Invite'" />
        </template>

        <UPageHero
            title="Turn household wishes into a clear funding timeline."
            description="Wishflow connects your monthly cash flow, savings accounts, and prioritized wishlists into a real-time waterfall queue — plus shareable public gift lists for friends and family."
            :links="heroLinks"
            orientation="horizontal"
        >
            <template #headline>
                <UBadge size="lg" icon="i-lucide-sparkles"> Open Source · Self-Hosted </UBadge>
            </template>

            <div class="space-y-4 rounded-xl bg-default p-4 shadow-lg ring ring-default sm:p-6">
                <div class="flex items-center justify-between gap-2 border-b border-default pb-4">
                    <span class="text-sm font-medium text-muted">Household Overview</span>
                    <UBadge>Live Waterfall</UBadge>
                </div>

                <div class="grid grid-cols-3 gap-2 sm:gap-4">
                    <div class="min-w-0 rounded-lg bg-elevated/25 p-2 ring ring-default sm:p-4">
                        <p class="truncate text-xs font-medium text-muted">Surplus</p>
                        <p class="mt-1 text-base font-semibold text-primary tabular-nums">+$1,250</p>
                    </div>
                    <div class="min-w-0 rounded-lg bg-elevated/25 p-2 ring ring-default sm:p-4">
                        <p class="truncate text-xs font-medium text-muted">Saved</p>
                        <p class="mt-1 text-base font-semibold text-highlighted tabular-nums">$4,800</p>
                    </div>
                    <div class="min-w-0 rounded-lg bg-elevated/25 p-2 ring ring-default sm:p-4">
                        <p class="truncate text-xs font-medium text-muted">Goal ETA</p>
                        <p class="mt-1 text-base font-semibold text-highlighted tabular-nums">1.2 mo</p>
                    </div>
                </div>

                <div class="space-y-4 rounded-lg bg-elevated/25 p-4 ring ring-default">
                    <div class="flex items-center justify-between">
                        <span class="text-sm font-medium text-muted"> Waterfall Queue </span>
                        <span class="text-sm text-muted tabular-nums">3 planned items</span>
                    </div>

                    <div class="space-y-4">
                        <div v-for="item in sampleWaterfall" :key="item.name" class="space-y-2">
                            <div class="flex items-center justify-between gap-2 text-sm">
                                <div class="min-w-0 flex items-center gap-2">
                                    <span class="font-medium text-highlighted truncate">{{ item.name }}</span>
                                    <UBadge
                                        :color="item.priority === 'Must Have' ? 'primary' : 'neutral'"
                                        variant="subtle"
                                        class="hidden sm:inline-flex shrink-0"
                                    >
                                        {{ item.priority }}
                                    </UBadge>
                                </div>
                                <span class="shrink-0 font-semibold text-highlighted tabular-nums">
                                    {{ item.price }}
                                </span>
                            </div>
                            <div class="flex items-center gap-2">
                                <UProgress :model-value="item.percent" color="primary" size="sm" class="flex-1" />
                                <span
                                    class="text-xs tabular-nums shrink-0 font-medium"
                                    :class="item.percent === 100 ? 'text-primary' : 'text-muted'"
                                >
                                    {{ item.eta }}
                                </span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </UPageHero>

        <UPageSection
            id="features"
            headline="Features"
            title="Everything your household needs to plan ahead"
            description="Replace fragile spreadsheets with a fast, collaborative workspace built for everyday family financial planning."
        >
            <UPageGrid>
                <UPageFeature
                    v-for="feature in coreFeatures"
                    :key="feature.title"
                    :title="feature.title"
                    :icon="feature.icon"
                >
                    <template #description>
                        <template v-if="feature.title === 'Shareable Public Gift Lists'">
                            Toggle individual wishes public to publish a clean, sortable
                            <span class="font-mono text-xs">/u/username</span>
                            gift registry for friends and family.
                        </template>
                        <template v-else>
                            {{ feature.description }}
                        </template>
                    </template>
                </UPageFeature>
            </UPageGrid>
        </UPageSection>

        <UPageSection
            id="workflow"
            headline="How It Works"
            title="From monthly budget to gift-ready wishlist"
            description="Three straightforward steps keep everyone aligned on what comes next — and what can be gifted."
            orientation="horizontal"
            :features="workflowSteps"
        >
            <div class="space-y-4">
                <UCard :as="{ title: 'h3' }" title="In your household">
                    <div class="flex items-center gap-3">
                        <UAvatar icon="i-lucide-tv" size="3xl" class="rounded-lg ring ring-default" />
                        <div class="min-w-0 flex-1 space-y-1">
                            <div class="flex flex-wrap items-baseline gap-x-3">
                                <p class="min-w-0 flex-1 basis-40 truncate text-base font-medium text-highlighted">
                                    TV Wall Mount
                                </p>
                                <span class="text-base font-semibold text-highlighted tabular-nums">$59.00</span>
                            </div>
                            <div class="flex flex-wrap items-center gap-2">
                                <UBadge icon="i-lucide-globe" label="Public" />
                                <UBadge color="warning" icon="i-lucide-link-2" label="Requires 1" />
                            </div>
                        </div>
                    </div>
                </UCard>

                <UCard :as="{ title: 'h3' }" title="On your public gift page">
                    <div class="flex items-start gap-3">
                        <div class="min-w-0 flex-1">
                            <p class="text-base font-medium text-highlighted">BenQ ScreenBar Pro Silver</p>
                            <p class="mt-1 text-base font-semibold text-primary tabular-nums">$139.00</p>
                            <div class="mt-2 flex items-center gap-2">
                                <UBadge color="neutral" icon="i-lucide-sticky-note" label="Note" />
                                <span class="truncate text-sm text-muted">Silver finish, USB-C</span>
                            </div>
                        </div>
                        <UAvatar icon="i-lucide-gift" color="primary" size="3xl" class="rounded-lg" />
                    </div>
                </UCard>
            </div>
        </UPageSection>

        <UPageSection
            id="self-hosting"
            headline="Open Source & Self-Hosted"
            title="Private, fast, and made for real households"
            description="Free, open-source software you can inspect, self-host, and own — keeping your family finances under your own roof without subscriptions or ads."
            orientation="horizontal"
            reverse
            :features="selfHostFeatures"
        >
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                <UPageCard
                    v-for="item in householdHighlights"
                    :key="item.title"
                    :title="item.title"
                    :description="item.description"
                    :icon="item.icon"
                    variant="outline"
                />
            </div>
        </UPageSection>

        <UPageSection>
            <UPageCTA
                title="Plan together, buy with confidence."
                description="Open-source and self-hosted. Sign in to your household workspace, join with an invite link, or explore the code on GitHub."
                variant="subtle"
                :links="[
                    ...ctaLinks,
                    {
                        label: 'View on GitHub',
                        to: 'https://github.com/konanyhin/wishflow',
                        target: '_blank',
                        size: 'xl',
                        color: 'neutral',
                        variant: 'ghost',
                        icon: 'i-lucide-github',
                    },
                ]"
            />
        </UPageSection>
    </GuestLayout>
</template>
