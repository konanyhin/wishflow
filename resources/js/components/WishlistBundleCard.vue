<script setup lang="ts">
import { computed, ref } from 'vue';
import ItemFact from '@/components/ItemFact.vue';
import { dependentCount, type PublicWishlistBundle } from '@/lib/bundles';
import { formatMinor, wrappable } from '@/lib/money';
import type { PublicWishlistItem } from '@/types';

const props = defineProps<{
    bundle: PublicWishlistBundle;
}>();

const detailsOpen = ref(false);

const pictures = computed(() => {
    const withImage = props.bundle.items.filter((item) => item.image_url);
    return (withImage.length > 0 ? withImage : props.bundle.items).slice(0, 4);
});

function missingRequirements(item: PublicWishlistItem) {
    return item.required_items.filter((required) => !props.bundle.items.some((i) => i.id === required.id));
}
</script>

<!-- Several gifts on the public wishlist that share a required item, as one card. -->
<template>
    <UCard class="flex flex-col" :ui="{ body: 'flex flex-1 flex-col', footer: 'flex-nowrap' }">
        <button
            type="button"
            class="grid aspect-[16/10] w-full shrink-0 cursor-pointer grid-cols-2 gap-2 rounded-lg outline-primary/25 focus-visible:outline-3"
            :class="pictures.length > 2 && 'grid-rows-2'"
            :aria-label="`View details for ${props.bundle.name}`"
            @click="detailsOpen = true"
        >
            <UAvatar
                v-for="(item, index) in pictures"
                :key="item.id"
                :src="item.image_url ?? undefined"
                icon="i-lucide-gift"
                alt=""
                loading="lazy"
                class="size-full min-h-0 rounded-lg ring ring-default"
                :class="[pictures.length === 1 && 'col-span-2', pictures.length === 3 && index === 0 && 'row-span-2']"
                :ui="{ icon: 'size-6' }"
            />
        </button>

        <h2 class="mt-4 line-clamp-2 text-lg/7 font-semibold text-highlighted wrap-anywhere" :title="props.bundle.name">
            {{ props.bundle.name }}
        </h2>

        <div class="mt-auto pt-2 text-base font-semibold text-primary tabular-nums">{{ props.bundle.price }}</div>

        <div class="mt-2 flex items-center sm:min-h-6">
            <ItemFact icon="i-lucide-package" :label="`${props.bundle.items.length} items`" />
        </div>

        <template #footer>
            <UButton
                color="neutral"
                variant="outline"
                class="flex-1 justify-center"
                :label="`View ${props.bundle.items.length} Items`"
                :aria-label="`View ${props.bundle.items.length} Items: ${props.bundle.name}`"
                @click="detailsOpen = true"
            />
        </template>
    </UCard>

    <UModal
        v-model:open="detailsOpen"
        :title="props.bundle.name"
        description="Choose one gift or more. The items they share are only needed once."
        :ui="{ title: 'wrap-anywhere', description: 'wrap-anywhere' }"
    >
        <template #body>
            <ul class="divide-y divide-default">
                <li v-for="item in props.bundle.items" :key="item.id" class="flex gap-3 py-4 first:pt-0 last:pb-0">
                    <UAvatar
                        :src="item.image_url ?? undefined"
                        icon="i-lucide-gift"
                        alt=""
                        size="3xl"
                        class="rounded-lg ring ring-default"
                    />
                    <div class="min-w-0 flex-1 space-y-1">
                        <div class="flex flex-wrap items-baseline gap-x-3">
                            <h3 class="min-w-0 flex-1 basis-40 text-base font-medium text-highlighted wrap-anywhere">
                                {{ item.name }}
                            </h3>
                            <span class="text-base font-semibold text-highlighted tabular-nums">
                                {{ wrappable(formatMinor(item.unit_price_minor * item.quantity, item.currency)) }}
                            </span>
                        </div>
                        <ItemFact
                            v-if="item.quantity > 1"
                            :label="`${item.quantity} × ${formatMinor(item.unit_price_minor, item.currency)}`"
                        />
                        <ItemFact
                            v-if="dependentCount(item.id, props.bundle.items) > 1"
                            icon="i-lucide-link-2"
                            :label="`Needed for ${dependentCount(item.id, props.bundle.items)} items`"
                        />
                        <p v-if="missingRequirements(item).length > 0" class="text-sm text-warning wrap-anywhere">
                            Also requires
                            {{
                                missingRequirements(item)
                                    .map((r) => r.name)
                                    .join(', ')
                            }}
                        </p>
                        <p v-if="item.notes" class="text-sm whitespace-pre-line text-muted wrap-anywhere">
                            {{ item.notes }}
                        </p>
                        <UButton
                            v-if="item.url"
                            :href="item.url"
                            target="_blank"
                            rel="noopener noreferrer"
                            size="sm"
                            variant="soft"
                            class="mt-1"
                            trailing-icon="i-lucide-external-link"
                            label="View in Store"
                            :aria-label="`View in Store: ${item.name}`"
                        />
                    </div>
                </li>
            </ul>
            <div class="mt-4 flex items-baseline justify-between gap-4 border-t border-default pt-4">
                <span class="text-sm text-muted">Total for all {{ props.bundle.items.length }}</span>
                <span class="text-base font-semibold text-primary tabular-nums">
                    {{ wrappable(props.bundle.price) }}
                </span>
            </div>
        </template>
        <template #footer>
            <UButton color="neutral" variant="ghost" label="Close" @click="detailsOpen = false" />
        </template>
    </UModal>
</template>
