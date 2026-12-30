<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import AppLogo from '@/components/AppLogo.vue';
import { formatMinor } from '@/lib/money';
import type { PublicWishlistItem } from '@/types';

const props = defineProps<{
    ownerName: string;
    username: string;
    items: PublicWishlistItem[];
}>();
</script>

<template>
    <UApp>
        <Head :title="`${props.ownerName}'s Wishlist`" />
        <main class="min-h-screen bg-default py-10 px-4 sm:px-6 lg:px-8">
            <div class="max-w-5xl mx-auto space-y-8">
                <header class="text-center space-y-2">
                    <div
                        class="size-12 rounded-2xl bg-primary text-inverted font-bold text-xl flex items-center justify-center mx-auto"
                    >
                        <UIcon name="i-lucide-gift" class="size-6" />
                    </div>
                    <h1 class="text-3xl font-semibold tracking-tight text-highlighted">
                        {{ props.ownerName }}'s Wishlist
                    </h1>
                    <p class="text-sm text-muted">
                        Gift ideas curated by {{ props.ownerName }} ·
                        <span class="font-mono">/u/{{ props.username }}</span>
                    </p>
                </header>

                <UEmpty
                    v-if="props.items.length === 0"
                    icon="i-lucide-gift"
                    title="No public wishes yet"
                    description="Check back later when items are shared to this gift list."
                />

                <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-5">
                    <UCard v-for="item in props.items" :key="item.id" class="flex flex-col">
                        <div class="space-y-3 flex-1">
                            <div
                                class="aspect-video w-full rounded-lg bg-elevated border border-default overflow-hidden flex items-center justify-center"
                            >
                                <img
                                    v-if="item.image_url"
                                    :src="item.image_url"
                                    :alt="item.name"
                                    class="w-full h-full object-cover"
                                />
                                <UIcon v-else name="i-lucide-gift" class="size-8 text-dimmed" />
                            </div>

                            <div class="space-y-1">
                                <div class="flex items-start justify-between gap-2">
                                    <h2 class="text-base font-semibold text-highlighted leading-snug">
                                        {{ item.name }}
                                    </h2>
                                    <UBadge v-if="item.quantity > 1" size="xs" color="neutral" variant="subtle">
                                        ×{{ item.quantity }}
                                    </UBadge>
                                </div>

                                <div class="flex items-baseline gap-2 flex-wrap">
                                    <p class="text-lg font-semibold text-primary tabular-nums">
                                        {{ formatMinor(item.unit_price_minor * item.quantity, item.currency) }}
                                    </p>
                                    <span v-if="item.quantity > 1" class="text-xs text-muted tabular-nums">
                                        ({{ formatMinor(item.unit_price_minor, item.currency) }} each)
                                    </span>
                                </div>

                                <div v-if="item.required_items?.length" class="pt-1 flex flex-wrap gap-1.5">
                                    <span
                                        v-for="req in item.required_items"
                                        :key="req.id"
                                        class="inline-flex items-center gap-1 rounded-md bg-amber-500/15 text-amber-800 dark:text-amber-300 px-2 py-0.5 text-xs font-medium"
                                    >
                                        <UIcon name="i-lucide-link-2" class="size-3.5 shrink-0" />
                                        <span>Requires: {{ req.name }}</span>
                                    </span>
                                </div>

                                <p v-if="item.notes" class="text-sm text-muted pt-1">
                                    {{ item.notes }}
                                </p>
                            </div>
                        </div>

                        <div v-if="item.url" class="mt-4 pt-3 border-t border-default">
                            <UButton
                                :href="item.url"
                                target="_blank"
                                rel="noopener noreferrer"
                                color="primary"
                                variant="soft"
                                block
                                trailing-icon="i-lucide-external-link"
                                label="View in Store"
                            />
                        </div>
                    </UCard>
                </div>

                <footer class="flex items-center justify-center gap-2 text-xs text-muted pt-6">
                    <AppLogo size="sm" />
                    <span>Powered by Wishflow</span>
                </footer>
            </div>
        </main>
    </UApp>
</template>
