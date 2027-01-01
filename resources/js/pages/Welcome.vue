<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import type { ButtonProps, NavigationMenuItem, PageFeatureProps } from '@nuxt/ui';
import { computed } from 'vue';
import AppLogo from '@/components/AppLogo.vue';

const props = defineProps<{
    isFirstRun: boolean;
}>();

const navItems = computed<NavigationMenuItem[]>(() => [
    { label: 'Features', to: '#features' },
    { label: 'How it works', to: '#workflow' },
    { label: 'Self-Hosting', to: '#self-hosting' },
]);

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
                  label: 'Sign in',
                  to: '/login',
                  size: 'xl',
                  color: 'neutral',
                  variant: 'subtle',
                  trailingIcon: 'i-lucide-arrow-right',
              },
          ]
        : [
              {
                  label: 'Sign in to Household',
                  to: '/login',
                  size: 'xl',
                  icon: 'i-lucide-log-in',
              },
              {
                  label: 'Join with Invite',
                  to: '/register',
                  size: 'xl',
                  color: 'neutral',
                  variant: 'subtle',
                  trailingIcon: 'i-lucide-arrow-right',
              },
          ],
);

const ctaLinks = computed<ButtonProps[]>(() =>
    props.isFirstRun
        ? [
              { label: 'Create Household', to: '/register', size: 'lg', icon: 'i-lucide-sparkles' },
              { label: 'Sign in', to: '/login', size: 'lg', color: 'neutral', variant: 'subtle' },
          ]
        : [
              { label: 'Sign in', to: '/login', size: 'lg', icon: 'i-lucide-log-in' },
              {
                  label: 'Join with Invite',
                  to: '/register',
                  size: 'lg',
                  color: 'neutral',
                  variant: 'subtle',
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
            'Group items into draggable Must-have and Optional collections, link prerequisites, and autofill prices from store URLs.',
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
        priority: 'Must-have',
        price: '$1,399',
        percent: 100,
        eta: 'Funded',
    },
    {
        name: 'Shure MV7+ Microphone',
        group: 'Home Office',
        priority: 'Must-have',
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
    <UApp>
        <Head title="Wishflow — Household Finance & Waterfall Wishlists" />

        <div class="min-h-screen bg-elevated/40 flex flex-col">
            <UHeader title="Wishflow" :ui="{ root: 'bg-default/80 backdrop-blur' }">
                <template #title>
                    <AppLogo size="md" show-text />
                </template>

                <UNavigationMenu :items="navItems" />

                <template #right>
                    <UColorModeButton />
                    <UButton
                        to="/login"
                        color="neutral"
                        variant="ghost"
                        label="Sign in"
                        class="hidden sm:inline-flex"
                    />
                    <UButton
                        to="/register"
                        color="primary"
                        variant="soft"
                        :label="props.isFirstRun ? 'Get started' : 'Join'"
                    />
                </template>

                <template #body>
                    <div class="space-y-4">
                        <UNavigationMenu :items="navItems" orientation="vertical" class="-mx-2.5" />
                        <div class="flex flex-col gap-2 pt-2 border-t border-default">
                            <UButton to="/login" color="neutral" variant="outline" block label="Sign in" />
                            <UButton
                                to="/register"
                                color="primary"
                                block
                                :label="props.isFirstRun ? 'Create Household' : 'Join with Invite'"
                            />
                        </div>
                    </div>
                </template>
            </UHeader>

            <UMain class="flex-1">
                <UPageHero
                    title="Turn household wishes into a clear funding timeline."
                    description="Wishflow connects your monthly cash flow, savings accounts, and prioritized wishlists into a real-time waterfall queue — plus shareable public gift lists for friends and family."
                    :links="heroLinks"
                    orientation="horizontal"
                >
                    <template #headline>
                        <UBadge color="primary" variant="subtle" size="md" icon="i-lucide-sparkles">
                            Open Source · Self-Hosted Household Finance
                        </UBadge>
                    </template>

                    <div
                        class="rounded-2xl border border-default bg-elevated/60 p-4 sm:p-5 shadow-xl ring-1 ring-default/50 space-y-4"
                    >
                        <div class="flex items-center justify-between gap-2 pb-3 border-b border-default">
                            <div class="flex items-center gap-2">
                                <span class="size-2.5 rounded-full bg-error/70" />
                                <span class="size-2.5 rounded-full bg-warning/70" />
                                <span class="size-2.5 rounded-full bg-success/70" />
                                <span class="ml-1.5 text-xs font-medium text-muted">Household Overview</span>
                            </div>
                            <UBadge
                                class="text-emerald-800 dark:text-primary"
                                color="primary"
                                variant="subtle"
                                size="xs"
                                >Live Waterfall</UBadge
                            >
                        </div>

                        <div class="grid grid-cols-3 gap-2.5">
                            <div class="rounded-xl bg-default border border-default p-3 space-y-0.5">
                                <p class="text-[11px] font-medium text-muted truncate">Monthly Surplus</p>
                                <p class="text-sm sm:text-base font-bold text-primary tabular-nums">+$1,250</p>
                            </div>
                            <div class="rounded-xl bg-default border border-default p-3 space-y-0.5">
                                <p class="text-[11px] font-medium text-muted truncate">Total Saved</p>
                                <p class="text-sm sm:text-base font-bold text-highlighted tabular-nums">$4,800</p>
                            </div>
                            <div class="rounded-xl bg-default border border-default p-3 space-y-0.5">
                                <p class="text-[11px] font-medium text-muted truncate">Goal ETA</p>
                                <p class="text-sm sm:text-base font-bold text-highlighted tabular-nums">1.2 mo</p>
                            </div>
                        </div>

                        <div class="rounded-xl bg-default border border-default p-3.5 space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="text-xs font-semibold uppercase tracking-wide text-muted">
                                    Waterfall Queue
                                </span>
                                <span class="text-xs text-muted tabular-nums">3 planned items</span>
                            </div>

                            <div class="space-y-3">
                                <div v-for="item in sampleWaterfall" :key="item.name" class="space-y-1.5">
                                    <div class="flex items-center justify-between gap-2 text-sm">
                                        <div class="min-w-0 flex items-center gap-2">
                                            <span class="font-medium text-highlighted truncate">{{ item.name }}</span>
                                            <UBadge
                                                size="xs"
                                                :color="item.priority === 'Must-have' ? 'primary' : 'neutral'"
                                                variant="subtle"
                                                class="hidden sm:inline-flex shrink-0"
                                            >
                                                {{ item.priority }}
                                            </UBadge>
                                        </div>
                                        <span
                                            class="font-semibold text-highlighted tabular-nums shrink-0 text-xs sm:text-sm"
                                        >
                                            {{ item.price }}
                                        </span>
                                    </div>
                                    <div class="flex items-center gap-2.5">
                                        <UProgress
                                            :model-value="item.percent"
                                            color="primary"
                                            size="xs"
                                            class="flex-1"
                                        />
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
                                    <code
                                        class="font-mono text-[0.85em] px-1.5 py-0.5 rounded-md bg-elevated ring ring-inset ring-accented text-highlighted"
                                        >/u/username</code
                                    >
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
                    headline="How it works"
                    title="From monthly budget to gift-ready wishlist"
                    description="Three straightforward steps keep everyone aligned on what comes next — and what can be gifted."
                    orientation="horizontal"
                    :features="workflowSteps"
                >
                    <div class="space-y-4">
                        <div class="rounded-2xl border border-default bg-elevated/50 p-4 sm:p-5 space-y-3 shadow-sm">
                            <div class="flex items-center justify-between">
                                <span class="text-xs font-semibold uppercase tracking-wide text-muted">
                                    Private Wishlist Row
                                </span>
                            </div>
                            <div
                                class="rounded-xl bg-default border border-default px-3.5 py-2.5 flex items-center justify-between gap-3"
                            >
                                <div class="min-w-0 flex items-center gap-3">
                                    <div
                                        class="size-9 rounded-lg bg-primary/10 text-primary flex items-center justify-center shrink-0"
                                    >
                                        <UIcon name="i-lucide-tv" class="size-4.5" />
                                    </div>
                                    <div class="min-w-0">
                                        <p class="text-sm font-semibold text-highlighted truncate">
                                            TV Wall Mount Full-Motion
                                        </p>
                                        <div class="flex items-center gap-1.5 mt-0.5">
                                            <span
                                                class="inline-flex items-center gap-1 rounded bg-primary/15 text-emerald-800 dark:text-primary px-1.5 py-0.5 text-[11px] font-medium"
                                            >
                                                <UIcon name="i-lucide-globe" class="size-3" />
                                                Public
                                            </span>
                                            <span
                                                class="inline-flex items-center gap-1 rounded bg-amber-500/15 text-amber-800 dark:text-amber-300 px-1.5 py-0.5 text-[11px] font-medium"
                                            >
                                                <UIcon name="i-lucide-link-2" class="size-3" />
                                                Requires · 1
                                            </span>
                                        </div>
                                    </div>
                                </div>
                                <span class="text-sm font-bold text-highlighted tabular-nums shrink-0">$59.00</span>
                            </div>
                        </div>

                        <div class="rounded-2xl border border-default bg-elevated/50 p-4 sm:p-5 space-y-3 shadow-sm">
                            <div class="flex items-center justify-between">
                                <span class="text-xs font-semibold uppercase tracking-wide text-muted">
                                    Public Gift Registry
                                </span>
                                <span class="font-mono text-xs text-primary">/u/your-name</span>
                            </div>
                            <div class="rounded-xl bg-default border border-default p-4 space-y-3">
                                <div class="flex items-start justify-between gap-3">
                                    <div class="space-y-1 min-w-0">
                                        <p class="text-base font-semibold text-highlighted leading-snug">
                                            BenQ ScreenBar Pro Silver
                                        </p>
                                        <p class="text-lg font-bold text-primary tabular-nums">$139.00</p>
                                    </div>
                                    <div
                                        class="size-11 rounded-xl bg-primary/10 text-primary flex items-center justify-center shrink-0"
                                    >
                                        <UIcon name="i-lucide-gift" class="size-5" />
                                    </div>
                                </div>
                                <div class="flex items-center gap-1.5">
                                    <span
                                        class="inline-flex items-center gap-1 rounded-md bg-elevated border border-default text-toned px-2 py-0.5 text-xs font-medium"
                                    >
                                        <UIcon name="i-lucide-sticky-note" class="size-3.5" />
                                        Note
                                    </span>
                                    <span class="text-xs text-muted truncate">Silver finish, USB-C</span>
                                </div>
                                <div class="pt-2 border-t border-default flex items-center gap-2">
                                    <UButton
                                        color="primary"
                                        variant="soft"
                                        size="md"
                                        class="flex-1 justify-center pointer-events-none"
                                        trailing-icon="i-lucide-external-link"
                                        label="View in Store"
                                        tabindex="-1"
                                    />
                                    <UButton
                                        color="neutral"
                                        variant="outline"
                                        size="md"
                                        icon="i-lucide-info"
                                        class="pointer-events-none"
                                        aria-hidden="true"
                                        tabindex="-1"
                                    />
                                </div>
                            </div>
                        </div>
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
                                size: 'lg',
                                color: 'neutral',
                                variant: 'ghost',
                                icon: 'i-lucide-github',
                            },
                        ]"
                    />
                </UPageSection>
            </UMain>

            <UFooter :ui="{ root: 'bg-default border-t border-default' }">
                <template #left>
                    <div class="flex items-center gap-2.5 text-sm text-muted">
                        <AppLogo size="sm" />
                        <span>Wishflow · Open-Source Household Finance &amp; Wishlists</span>
                    </div>
                </template>

                <template #right>
                    <div class="flex items-center gap-1">
                        <UButton to="/login" color="neutral" variant="ghost" size="sm" label="Sign in" />
                        <UButton to="/register" color="neutral" variant="ghost" size="sm" label="Register" />
                        <UButton
                            icon="i-lucide-github"
                            color="neutral"
                            variant="ghost"
                            size="sm"
                            to="https://github.com/konanyhin/wishflow"
                            target="_blank"
                            aria-label="Wishflow on GitHub"
                        />
                    </div>
                </template>
            </UFooter>
        </div>
    </UApp>
</template>
