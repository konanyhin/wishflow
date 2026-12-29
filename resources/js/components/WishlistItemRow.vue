<script setup lang="ts">
import type { ContextMenuItem, DropdownMenuItem } from '@nuxt/ui';
import { computed } from 'vue';
import { formatMinor } from '@/lib/money';
import type { WishlistItem } from '@/types';

const props = defineProps<{
    item: WishlistItem;
    baseCurrency: string;
}>();

const emit = defineEmits<{
    togglePurchased: [item: WishlistItem];
    togglePublic: [item: WishlistItem];
    reorder: [item: WishlistItem, direction: 'up' | 'down'];
    edit: [item: WishlistItem];
    delete: [item: WishlistItem];
}>();

const unpurchasedDeps = computed(() => (props.item.required_items ?? []).filter((req) => req.status !== 'purchased'));

const depsTooltip = computed(() =>
    unpurchasedDeps.value.length > 0 ? `Requires: ${unpurchasedDeps.value.map((r) => r.name).join(', ')}` : '',
);

const hasExtraSubtitleInfo = computed(
    () =>
        props.item.quantity > 1 ||
        props.item.currency !== props.baseCurrency ||
        Boolean(props.item.assigned_to_name) ||
        props.item.is_public ||
        unpurchasedDeps.value.length > 0 ||
        Boolean(props.item.notes),
);

const menuItems = computed<DropdownMenuItem[][]>(() => [
    [
        {
            label: props.item.status === 'purchased' ? 'Mark as planned' : 'Mark as purchased',
            icon: props.item.status === 'purchased' ? 'i-lucide-undo-2' : 'i-lucide-check',
            onSelect: () => emit('togglePurchased', props.item),
        },
        {
            label: props.item.is_public ? 'Hide from public wishlist' : 'Show on public wishlist',
            icon: 'i-lucide-globe',
            onSelect: () => emit('togglePublic', props.item),
        },
        {
            label: 'Edit item',
            icon: 'i-lucide-pencil',
            onSelect: () => emit('edit', props.item),
        },
    ],
    ...(props.item.status === 'planned'
        ? [
              [
                  {
                      label: 'Move up',
                      icon: 'i-lucide-arrow-up',
                      onSelect: () => emit('reorder', props.item, 'up'),
                  },
                  {
                      label: 'Move down',
                      icon: 'i-lucide-arrow-down',
                      onSelect: () => emit('reorder', props.item, 'down'),
                  },
              ],
          ]
        : []),
    [
        {
            label: 'Delete item',
            icon: 'i-lucide-trash-2',
            color: 'error' as const,
            onSelect: () => emit('delete', props.item),
        },
    ],
]);

const contextItems = computed<ContextMenuItem[][]>(() => menuItems.value as unknown as ContextMenuItem[][]);
</script>

<template>
    <UContextMenu :items="contextItems">
        <div class="py-3.5 first:pt-0 last:pb-0 flex items-center gap-3.5 min-h-[4.75rem]">
            <!-- Purchased Toggle -->
            <UButton
                size="sm"
                :color="props.item.status === 'purchased' ? 'success' : 'neutral'"
                :variant="props.item.status === 'purchased' ? 'solid' : 'outline'"
                :icon="props.item.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-circle'"
                aria-label="Toggle purchased"
                class="shrink-0"
                @click="emit('togglePurchased', props.item)"
            />

            <!-- Consistent Thumbnail Slot (keeps every row aligned & uniform height) -->
            <div
                class="size-12 rounded-lg overflow-hidden border border-default bg-elevated/60 flex items-center justify-center shrink-0"
            >
                <img
                    v-if="props.item.image_url"
                    :src="props.item.image_url"
                    alt=""
                    loading="lazy"
                    class="w-full h-full object-cover"
                />
                <UIcon v-else name="i-lucide-package" class="size-5 text-dimmed" />
            </div>

            <!-- Fixed 2-line Content Stack (identical height for every item) -->
            <div class="min-w-0 flex-1">
                <!-- Line 1: Single-line Title -->
                <div class="h-6 flex items-center">
                    <a
                        v-if="props.item.url"
                        :href="props.item.url"
                        target="_blank"
                        rel="noopener noreferrer"
                        :title="props.item.name"
                        class="block font-medium text-base leading-6 hover:text-primary hover:underline truncate"
                        :class="props.item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'"
                    >
                        {{ props.item.name }}
                    </a>
                    <p
                        v-else
                        :title="props.item.name"
                        class="font-medium text-base leading-6 truncate"
                        :class="props.item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'"
                    >
                        {{ props.item.name }}
                    </p>
                </div>

                <!-- Line 2: Fixed-height single-row metadata + badges (never wraps to a 3rd line) -->
                <div class="mt-1 h-6 flex items-center gap-2 overflow-hidden whitespace-nowrap text-sm">
                    <!-- Mobile price inline on line 2 -->
                    <span class="sm:hidden font-semibold text-highlighted tabular-nums shrink-0">
                        {{ formatMinor(props.item.total_base_minor, props.baseCurrency) }}
                    </span>

                    <UBadge
                        v-if="props.item.is_public"
                        size="sm"
                        color="primary"
                        variant="soft"
                        icon="i-lucide-globe"
                        class="shrink-0"
                    >
                        Public
                    </UBadge>

                    <UTooltip v-if="unpurchasedDeps.length > 0" :text="depsTooltip">
                        <UBadge
                            size="sm"
                            color="warning"
                            variant="soft"
                            icon="i-lucide-link-2"
                            class="shrink-0 max-w-44 sm:max-w-64"
                            :ui="{ label: 'truncate' }"
                        >
                            Requires: {{ unpurchasedDeps[0].name
                            }}<template v-if="unpurchasedDeps.length > 1"> +{{ unpurchasedDeps.length - 1 }}</template>
                        </UBadge>
                    </UTooltip>

                    <UBadge
                        v-if="props.item.assigned_to_name"
                        size="sm"
                        color="neutral"
                        variant="soft"
                        class="hidden sm:inline-flex shrink-0"
                    >
                        {{ props.item.assigned_to_name }}
                    </UBadge>

                    <span
                        v-if="props.item.quantity > 1 || props.item.currency !== props.baseCurrency"
                        class="text-muted tabular-nums shrink-0"
                    >
                        <template v-if="props.item.quantity > 1">×{{ props.item.quantity }} · </template>
                        {{ formatMinor(props.item.unit_price_minor, props.item.currency) }} each
                    </span>

                    <span v-else-if="props.item.notes" class="text-muted truncate">
                        {{ props.item.notes }}
                    </span>

                    <span v-else-if="!hasExtraSubtitleInfo" class="hidden sm:inline text-muted truncate">
                        Added by {{ props.item.added_by_name }}
                    </span>
                </div>
            </div>

            <!-- Right Price + Actions -->
            <div class="flex items-center gap-1 shrink-0">
                <span class="hidden sm:inline-block text-base font-semibold text-highlighted tabular-nums mr-2">
                    {{ formatMinor(props.item.total_base_minor, props.baseCurrency) }}
                </span>

                <div class="hidden md:flex items-center gap-0.5">
                    <UTooltip
                        :text="props.item.is_public ? 'Visible on your public wishlist' : 'Show on public wishlist'"
                    >
                        <UButton
                            size="sm"
                            :variant="props.item.is_public ? 'soft' : 'ghost'"
                            :color="props.item.is_public ? 'primary' : 'neutral'"
                            icon="i-lucide-globe"
                            aria-label="Toggle public wishlist visibility"
                            @click="emit('togglePublic', props.item)"
                        />
                    </UTooltip>
                    <UTooltip text="Edit item">
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-pencil"
                            aria-label="Edit item"
                            @click="emit('edit', props.item)"
                        />
                    </UTooltip>
                </div>

                <UDropdownMenu :items="menuItems">
                    <UButton
                        size="sm"
                        variant="ghost"
                        color="neutral"
                        icon="i-lucide-ellipsis-vertical"
                        aria-label="Item actions"
                    />
                </UDropdownMenu>
            </div>
        </div>
    </UContextMenu>
</template>
