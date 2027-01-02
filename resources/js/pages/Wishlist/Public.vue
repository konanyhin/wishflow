<script setup lang="ts">
import { computed, ref } from 'vue';
import ItemFact from '@/components/ItemFact.vue';
import WishlistBundleCard from '@/components/WishlistBundleCard.vue';
import GuestLayout from '@/layouts/GuestLayout.vue';
import { groupIntoEntries, type PublicWishlistEntry } from '@/lib/bundles';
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
    { label: 'Lowest price', value: 'price_asc' },
    { label: 'Highest price', value: 'price_desc' },
    { label: 'Name: A → Z', value: 'name_asc' },
    { label: 'Name: Z → A', value: 'name_desc' },
];

const sortedEntries = computed<PublicWishlistEntry[]>(() => {
    const byName = (a: PublicWishlistEntry, b: PublicWishlistEntry) =>
        a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
    return groupIntoEntries(props.items).sort((a, b) => {
        switch (sortBy.value) {
            case 'price_asc':
                return a.total_base_minor - b.total_base_minor || byName(a, b);
            case 'price_desc':
                return b.total_base_minor - a.total_base_minor || byName(a, b);
            case 'name_asc':
                return byName(a, b);
            case 'name_desc':
                return byName(b, a);
        }
    });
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
</script>

<template>
    <GuestLayout :title="`${props.ownerName}'s Wishlist`">
        <template #actions>
            <UButton to="/login" color="neutral" variant="ghost" label="Sign In" />
        </template>

        <UContainer class="space-y-6 py-8 sm:py-12">
            <div class="text-center">
                <UAvatar :alt="props.ownerName" color="primary" size="3xl" />
                <h1
                    class="mt-4 text-2xl font-semibold tracking-tight text-pretty sm:text-3xl text-highlighted wrap-anywhere"
                >
                    {{ props.ownerName }}'s Wishlist
                </h1>
                <p class="mt-1 text-sm text-muted wrap-anywhere">
                    Gift ideas shared at <span class="font-mono text-xs">/u/{{ props.username }}</span>
                </p>
            </div>

            <UEmpty
                v-if="props.items.length === 0"
                icon="i-lucide-gift"
                title="No public wishes yet"
                description="Check back later when items are shared to this gift list."
            />

            <template v-else>
                <div class="flex items-center justify-between gap-2">
                    <p class="text-sm text-muted tabular-nums">
                        {{ sortedEntries.length }} {{ sortedEntries.length === 1 ? 'gift idea' : 'gift ideas' }}
                    </p>
                    <USelect v-model="sortBy" :items="sortOptions" class="w-48" aria-label="Sort wishlist items" />
                </div>

                <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                    <template v-for="{ id, item, bundle } in sortedEntries" :key="id">
                        <WishlistBundleCard v-if="bundle" :bundle="bundle" />
                        <UCard
                            v-else-if="item"
                            class="flex flex-col"
                            :ui="{ body: 'flex flex-1 flex-col', footer: 'flex-nowrap' }"
                        >
                            <button
                                type="button"
                                class="block aspect-[16/10] shrink-0 w-full cursor-pointer rounded-lg outline-primary/25 focus-visible:outline-3"
                                :aria-label="`View details for ${item.name}`"
                                @click="openDetails(item)"
                            >
                                <UAvatar
                                    :src="item.image_url ?? undefined"
                                    icon="i-lucide-gift"
                                    alt=""
                                    loading="lazy"
                                    class="size-full rounded-lg ring ring-default"
                                    :ui="{ icon: 'size-8' }"
                                />
                            </button>

                            <h2
                                class="mt-4 line-clamp-2 text-lg/7 font-semibold text-highlighted wrap-anywhere"
                                :title="item.name"
                            >
                                {{ item.name }}
                            </h2>

                            <div class="mt-auto flex flex-wrap items-baseline gap-x-2 pt-2">
                                <span class="text-base font-semibold text-primary tabular-nums">
                                    {{ formatMinor(item.unit_price_minor * item.quantity, item.currency) }}
                                </span>
                                <span v-if="item.quantity > 1" class="text-sm text-muted tabular-nums">
                                    {{ item.quantity }} × {{ formatMinor(item.unit_price_minor, item.currency) }}
                                </span>
                            </div>

                            <!-- As tall as one badge, so prices line up across a row of cards. -->
                            <div class="mt-2 flex sm:min-h-6 items-center gap-3">
                                <UBadge
                                    v-if="item.required_items?.length"
                                    color="warning"
                                    icon="i-lucide-link-2"
                                    :label="`Requires ${item.required_items.length}`"
                                />
                                <ItemFact v-if="item.notes" icon="i-lucide-sticky-note" :label="item.notes" />
                            </div>

                            <template #footer>
                                <UButton
                                    v-if="item.url"
                                    :href="item.url"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    variant="soft"
                                    class="flex-1 justify-center"
                                    trailing-icon="i-lucide-external-link"
                                    label="View in Store"
                                />
                                <UButton
                                    color="neutral"
                                    variant="outline"
                                    class="flex-1 justify-center"
                                    label="Details"
                                    :aria-label="`Details for ${item.name}`"
                                    @click="openDetails(item)"
                                />
                            </template>
                        </UCard>
                    </template>
                </div>
            </template>
        </UContainer>

        <UModal
            v-model:open="detailsOpen"
            :title="selectedItem?.name ?? 'Item details'"
            :description="`From ${props.ownerName}'s wishlist`"
            :ui="{ title: 'wrap-anywhere', description: 'wrap-anywhere' }"
        >
            <template #body>
                <div v-if="selectedItem" class="space-y-4">
                    <UAvatar
                        :src="selectedItem.image_url ?? undefined"
                        icon="i-lucide-gift"
                        alt=""
                        class="aspect-video h-auto w-full rounded-lg ring ring-default"
                        :ui="{ icon: 'size-8', image: 'object-contain' }"
                    />

                    <div class="flex flex-wrap items-baseline gap-x-2">
                        <span class="text-2xl font-semibold text-primary tabular-nums">
                            {{
                                formatMinor(
                                    selectedItem.unit_price_minor * selectedItem.quantity,
                                    selectedItem.currency,
                                )
                            }}
                        </span>
                        <span v-if="selectedItem.quantity > 1" class="text-sm text-muted tabular-nums">
                            {{ selectedItem.quantity }} ×
                            {{ formatMinor(selectedItem.unit_price_minor, selectedItem.currency) }}
                        </span>
                    </div>

                    <UAlert
                        v-if="selectedItem.required_items?.length"
                        color="warning"
                        variant="subtle"
                        icon="i-lucide-link-2"
                        title="Only useful together with"
                        :description="selectedItem.required_items.map((r) => r.name).join(', ')"
                    />

                    <div v-if="selectedItem.notes" class="text-sm">
                        <p class="text-muted">Notes</p>
                        <p class="mt-1 whitespace-pre-line text-default wrap-anywhere">{{ selectedItem.notes }}</p>
                    </div>

                    <p v-if="!selectedItem.notes && !selectedItem.required_items?.length" class="text-sm text-muted">
                        No additional notes or required items.
                    </p>
                </div>
            </template>

            <template #footer>
                <UButton color="neutral" variant="ghost" label="Close" @click="detailsOpen = false" />
                <UButton
                    v-if="selectedItem?.url"
                    :href="selectedItem.url"
                    target="_blank"
                    rel="noopener noreferrer"
                    trailing-icon="i-lucide-external-link"
                    label="View in Store"
                />
            </template>
        </UModal>
    </GuestLayout>
</template>
