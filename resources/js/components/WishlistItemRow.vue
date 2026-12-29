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
        <div class="py-4 first:pt-0 last:pb-0 flex items-start gap-3.5">
            <!-- Purchased Toggle -->
            <UButton
                size="sm"
                :color="props.item.status === 'purchased' ? 'success' : 'neutral'"
                :variant="props.item.status === 'purchased' ? 'solid' : 'outline'"
                :icon="props.item.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-circle'"
                aria-label="Toggle purchased"
                class="mt-0.5 shrink-0"
                @click="emit('togglePurchased', props.item)"
            />

            <!-- Product Thumbnail -->
            <img
                v-if="props.item.image_url"
                :src="props.item.image_url"
                alt=""
                loading="lazy"
                class="size-12 sm:size-14 rounded-lg object-cover border border-default bg-elevated shrink-0"
            />

            <!-- Main Content -->
            <div class="min-w-0 flex-1 space-y-1.5">
                <div class="flex items-start justify-between gap-2">
                    <div class="min-w-0 flex-1">
                        <a
                            v-if="props.item.url"
                            :href="props.item.url"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="block font-medium text-base leading-snug hover:text-primary hover:underline line-clamp-2"
                            :class="props.item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'"
                        >
                            {{ props.item.name }}
                        </a>
                        <p
                            v-else
                            class="font-medium text-base leading-snug line-clamp-2"
                            :class="props.item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'"
                        >
                            {{ props.item.name }}
                        </p>
                    </div>

                    <!-- Desktop Inline Actions + Overflow Menu -->
                    <div class="flex items-center gap-1 shrink-0 -mt-0.5">
                        <span class="hidden sm:inline-block text-base font-semibold text-highlighted tabular-nums mr-2">
                            {{ formatMinor(props.item.total_base_minor, props.baseCurrency) }}
                        </span>

                        <div class="hidden md:flex items-center gap-0.5">
                            <UTooltip
                                :text="
                                    props.item.is_public ? 'Visible on your public wishlist' : 'Show on public wishlist'
                                "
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

                <!-- Price + Unit Detail -->
                <div class="flex items-center gap-2 flex-wrap text-sm">
                    <span class="sm:hidden font-semibold text-highlighted tabular-nums">
                        {{ formatMinor(props.item.total_base_minor, props.baseCurrency) }}
                    </span>
                    <span
                        v-if="props.item.quantity > 1 || props.item.currency !== props.baseCurrency"
                        class="text-muted tabular-nums"
                    >
                        {{ formatMinor(props.item.unit_price_minor, props.item.currency) }} each
                        <template v-if="props.item.quantity > 1"> · ×{{ props.item.quantity }}</template>
                    </span>
                    <span v-if="props.item.notes" class="text-muted truncate max-w-full sm:max-w-md">
                        {{ props.item.notes }}
                    </span>
                </div>

                <!-- Badges Row -->
                <div
                    v-if="props.item.assigned_to_name || props.item.is_public || unpurchasedDeps.length > 0"
                    class="flex items-center gap-1.5 flex-wrap pt-0.5"
                >
                    <UBadge v-if="props.item.assigned_to_name" size="sm" color="neutral" variant="soft">
                        {{ props.item.assigned_to_name }}
                    </UBadge>
                    <UBadge v-if="props.item.is_public" size="sm" color="primary" variant="soft" icon="i-lucide-globe">
                        Public
                    </UBadge>
                    <UBadge
                        v-for="req in unpurchasedDeps"
                        :key="req.id"
                        size="sm"
                        color="warning"
                        variant="soft"
                        icon="i-lucide-link-2"
                    >
                        Requires: {{ req.name }}
                    </UBadge>
                </div>
            </div>
        </div>
    </UContextMenu>
</template>
