<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLogo from '@/components/AppLogo.vue';
import { formatMinor } from '@/lib/money';
import type { PublicWishlistItem } from '@/types';

const props = defineProps<{
    ownerName: string;
    username: string;
    items: PublicWishlistItem[];
}>();

type SortOption = 'price_asc' | 'price_desc' | 'name_asc' | 'name_desc';

const sortBy = ref<SortOption>('price_asc');
const sortOptions = [
    { label: 'Price: Low to High', value: 'price_asc' },
    { label: 'Price: High to Low', value: 'price_desc' },
    { label: 'Name: A → Z', value: 'name_asc' },
    { label: 'Name: Z → A', value: 'name_desc' },
];

const itemTotalSortValue = (item: PublicWishlistItem): number => {
    if (typeof item.total_base_minor === 'number' && !Number.isNaN(item.total_base_minor)) {
        return item.total_base_minor;
    }
    return item.unit_price_minor * Math.max(1, item.quantity);
};

const sortedItems = computed<PublicWishlistItem[]>(() => {
    const list = [...props.items];
    list.sort((a, b) => {
        switch (sortBy.value) {
            case 'price_asc': {
                const diff = itemTotalSortValue(a) - itemTotalSortValue(b);
                return diff !== 0 ? diff : a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
            }
            case 'price_desc': {
                const diff = itemTotalSortValue(b) - itemTotalSortValue(a);
                return diff !== 0 ? diff : a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
            }
            case 'name_asc':
                return a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
            case 'name_desc':
                return b.name.localeCompare(a.name, undefined, { sensitivity: 'base' });
        }
    });
    return list;
});

const selectedItem = ref<PublicWishlistItem | null>(null);
const detailsOpen = computed({
    get: () => selectedItem.value !== null,
    set: (open: boolean) => {
        if (!open) selectedItem.value = null;
    },
});

const openDetails = (item: PublicWishlistItem) => {
    selectedItem.value = item;
};

const requiredSummary = (item: PublicWishlistItem): string =>
    `Requires: ${item.required_items.map((r) => r.name).join(', ')}`;
</script>

<template>
    <UApp>
        <Head :title="`${props.ownerName}'s Wishlist`" />

        <div class="min-h-screen bg-elevated/40 flex flex-col">
            <header class="border-b border-default bg-default/80 backdrop-blur sticky top-0 z-20">
                <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 h-14 flex items-center justify-between gap-4">
                    <a href="/" class="inline-flex items-center gap-2 focus:outline-none">
                        <AppLogo size="sm" show-text />
                    </a>
                    <div class="flex items-center gap-2">
                        <UColorModeButton size="sm" />
                        <UButton to="/login" size="sm" color="neutral" variant="ghost" label="Sign in" />
                    </div>
                </div>
            </header>

            <main class="flex-1 py-10 px-4 sm:px-6 lg:px-8">
                <div class="max-w-6xl mx-auto space-y-8">
                    <div class="text-center space-y-2.5">
                        <div
                            class="size-12 rounded-2xl bg-primary text-inverted font-bold text-xl flex items-center justify-center mx-auto shadow-sm"
                        >
                            <UIcon name="i-lucide-gift" class="size-6" />
                        </div>
                        <h1 class="text-3xl font-semibold tracking-tight text-highlighted">
                            {{ props.ownerName }}'s Wishlist
                        </h1>
                        <p class="text-sm text-muted">
                            Gift ideas curated by {{ props.ownerName }} ·
                            <code
                                class="font-mono text-[0.85em] px-1.5 py-0.5 rounded-md bg-elevated ring ring-inset ring-accented text-highlighted"
                                >/u/{{ props.username }}</code
                            >
                        </p>
                    </div>

                    <UEmpty
                        v-if="props.items.length === 0"
                        icon="i-lucide-gift"
                        title="No public wishes yet"
                        description="Check back later when items are shared to this gift list."
                    />

                    <template v-else>
                        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                            <div class="flex items-center gap-2 text-sm text-muted">
                                <UBadge color="neutral" variant="subtle" size="md">
                                    {{ sortedItems.length }}
                                    {{ sortedItems.length === 1 ? 'gift idea' : 'gift ideas' }}
                                </UBadge>
                                <span class="hidden sm:inline text-xs text-muted">
                                    Click any card for full notes &amp; details
                                </span>
                            </div>

                            <div class="flex items-center gap-2 self-end sm:self-auto">
                                <span class="text-xs font-medium text-muted shrink-0">Sort by</span>
                                <USelect
                                    v-model="sortBy"
                                    :items="sortOptions"
                                    value-key="value"
                                    size="md"
                                    icon="i-lucide-arrow-up-down"
                                    class="w-48 sm:w-52"
                                    aria-label="Sort wishlist items"
                                />
                            </div>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-5 items-stretch">
                            <UCard
                                v-for="item in sortedItems"
                                :key="item.id"
                                class="group"
                                :ui="{
                                    root: 'flex flex-col h-full overflow-hidden transition-shadow hover:shadow-md',
                                    body: 'flex-1 flex flex-col p-4 sm:p-5',
                                    footer: 'p-4 sm:px-5 sm:py-3.5 border-t border-default',
                                }"
                            >
                                <button
                                    type="button"
                                    class="relative aspect-[16/10] w-full rounded-lg bg-elevated border border-default overflow-hidden flex items-center justify-center shrink-0 mb-3.5 cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary"
                                    :aria-label="`Inspect details for ${item.name}${item.quantity > 1 ? ` ×${item.quantity}` : ''}`"
                                    @click="openDetails(item)"
                                >
                                    <img
                                        v-if="item.image_url"
                                        :src="item.image_url"
                                        :alt="item.name"
                                        loading="lazy"
                                        class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
                                    />
                                    <UIcon v-else name="i-lucide-gift" class="size-8 text-dimmed" />

                                    <span
                                        v-if="item.quantity > 1"
                                        class="absolute top-2 right-2 inline-flex items-center rounded-md bg-default/90 backdrop-blur-sm border border-default px-2 py-0.5 text-xs font-semibold text-highlighted tabular-nums shadow-xs"
                                    >
                                        ×{{ item.quantity }}
                                    </span>
                                </button>

                                <h2
                                    class="text-base font-semibold text-highlighted leading-snug line-clamp-2 min-h-[2.75rem] cursor-pointer hover:text-primary transition-colors"
                                    :title="item.name"
                                    @click="openDetails(item)"
                                >
                                    {{ item.name }}
                                </h2>

                                <div class="h-7 mt-2 flex items-baseline gap-2 overflow-hidden">
                                    <p class="text-lg font-bold text-primary tabular-nums shrink-0">
                                        {{ formatMinor(item.unit_price_minor * item.quantity, item.currency) }}
                                    </p>
                                    <span v-if="item.quantity > 1" class="text-xs text-muted tabular-nums truncate">
                                        ({{ formatMinor(item.unit_price_minor, item.currency) }} each)
                                    </span>
                                </div>

                                <div class="h-7 mt-2.5 flex items-center gap-1.5 overflow-hidden">
                                    <UTooltip
                                        v-if="item.required_items?.length"
                                        :text="requiredSummary(item)"
                                        :delay-duration="150"
                                    >
                                        <button
                                            type="button"
                                            class="inline-flex items-center gap-1 rounded-md bg-amber-500/15 hover:bg-amber-500/25 ring-1 ring-inset ring-amber-500/30 text-amber-800 dark:text-amber-300 px-2 py-0.5 text-xs font-medium shrink-0 cursor-pointer transition-colors"
                                            @click="openDetails(item)"
                                        >
                                            <UIcon name="i-lucide-link-2" class="size-3.5 shrink-0" />
                                            <span>
                                                Requires{{
                                                    item.required_items.length > 1
                                                        ? ` · ${item.required_items.length}`
                                                        : ''
                                                }}
                                            </span>
                                        </button>
                                    </UTooltip>

                                    <UTooltip v-if="item.notes" :text="item.notes" :delay-duration="150">
                                        <button
                                            type="button"
                                            class="inline-flex items-center gap-1 rounded-md bg-elevated hover:bg-accented border border-default text-toned px-2 py-0.5 text-xs font-medium shrink-0 cursor-pointer transition-colors"
                                            @click="openDetails(item)"
                                        >
                                            <UIcon name="i-lucide-sticky-note" class="size-3.5 shrink-0" />
                                            <span>Note</span>
                                        </button>
                                    </UTooltip>
                                </div>

                                <template #footer>
                                    <div class="flex items-center gap-2">
                                        <template v-if="item.url">
                                            <UButton
                                                :href="item.url"
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                color="primary"
                                                variant="soft"
                                                size="md"
                                                class="flex-1 justify-center"
                                                trailing-icon="i-lucide-external-link"
                                                label="View in Store"
                                            />
                                            <UTooltip text="View full details & notes" :delay-duration="150">
                                                <UButton
                                                    color="neutral"
                                                    variant="outline"
                                                    size="md"
                                                    icon="i-lucide-info"
                                                    :aria-label="`View details for ${item.name}`"
                                                    @click="openDetails(item)"
                                                />
                                            </UTooltip>
                                        </template>
                                        <UButton
                                            v-else
                                            color="neutral"
                                            variant="soft"
                                            size="md"
                                            block
                                            icon="i-lucide-info"
                                            label="View Details"
                                            @click="openDetails(item)"
                                        />
                                    </div>
                                </template>
                            </UCard>
                        </div>
                    </template>
                </div>
            </main>

            <footer class="border-t border-default bg-default py-6 px-4">
                <div class="max-w-6xl mx-auto flex items-center justify-center gap-2 text-xs text-muted">
                    <AppLogo size="sm" />
                    <span>Powered by Wishflow</span>
                </div>
            </footer>
        </div>

        <UModal
            v-model:open="detailsOpen"
            :title="selectedItem?.name ?? 'Item details'"
            :ui="{ content: 'sm:max-w-lg' }"
        >
            <template #body>
                <div v-if="selectedItem" class="space-y-5">
                    <div
                        class="aspect-video w-full rounded-xl bg-elevated border border-default overflow-hidden flex items-center justify-center"
                    >
                        <img
                            v-if="selectedItem.image_url"
                            :src="selectedItem.image_url"
                            :alt="selectedItem.name"
                            class="w-full h-full object-contain"
                        />
                        <UIcon v-else name="i-lucide-gift" class="size-10 text-dimmed" />
                    </div>

                    <div class="space-y-1">
                        <div class="flex items-baseline justify-between gap-3 flex-wrap">
                            <p class="text-2xl font-bold text-primary tabular-nums">
                                {{
                                    formatMinor(
                                        selectedItem.unit_price_minor * selectedItem.quantity,
                                        selectedItem.currency,
                                    )
                                }}
                            </p>
                            <UBadge v-if="selectedItem.quantity > 1" color="neutral" variant="subtle" size="md">
                                {{ selectedItem.quantity }} ×
                                {{ formatMinor(selectedItem.unit_price_minor, selectedItem.currency) }} each
                            </UBadge>
                        </div>
                    </div>

                    <div v-if="selectedItem.required_items?.length" class="space-y-2">
                        <p class="text-xs font-semibold uppercase tracking-wide text-muted">Prerequisites</p>
                        <div class="rounded-lg bg-amber-500/10 border border-amber-500/25 p-3 space-y-2">
                            <p class="text-xs text-amber-800 dark:text-amber-300">
                                This item requires the following gift(s) to be useful:
                            </p>
                            <ul class="space-y-1.5">
                                <li
                                    v-for="req in selectedItem.required_items"
                                    :key="req.id"
                                    class="flex items-start gap-2 text-sm font-medium text-amber-900 dark:text-amber-200"
                                >
                                    <UIcon name="i-lucide-link-2" class="size-4 shrink-0 mt-0.5" />
                                    <span>{{ req.name }}</span>
                                </li>
                            </ul>
                        </div>
                    </div>

                    <div v-if="selectedItem.notes" class="space-y-1.5">
                        <p class="text-xs font-semibold uppercase tracking-wide text-muted">Notes</p>
                        <div
                            class="rounded-lg bg-elevated border border-default p-3 text-sm text-default whitespace-pre-wrap"
                        >
                            {{ selectedItem.notes }}
                        </div>
                    </div>

                    <p v-if="!selectedItem.notes && !selectedItem.required_items?.length" class="text-sm text-muted">
                        No additional notes or prerequisites for this item.
                    </p>
                </div>
            </template>

            <template #footer>
                <div class="flex items-center justify-end gap-2 w-full">
                    <UButton color="neutral" variant="ghost" size="md" label="Close" @click="detailsOpen = false" />
                    <UButton
                        v-if="selectedItem?.url"
                        :href="selectedItem.url"
                        target="_blank"
                        rel="noopener noreferrer"
                        color="primary"
                        size="md"
                        trailing-icon="i-lucide-external-link"
                        label="View in Store"
                    />
                </div>
            </template>
        </UModal>
    </UApp>
</template>
