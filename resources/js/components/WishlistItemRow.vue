<script setup lang="ts">
import type { ContextMenuItem, DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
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

const detailsOpen = ref(false);

const allDeps = computed(() => props.item.required_items ?? []);
const unpurchasedDeps = computed(() => allDeps.value.filter((req) => req.status !== 'purchased'));

const depsTooltip = computed(() =>
    unpurchasedDeps.value.length > 0
        ? `Requires ${unpurchasedDeps.value.length}: ${unpurchasedDeps.value.map((r) => r.name).join(', ')}`
        : '',
);

const showUnitBreakdown = computed(() => props.item.quantity > 1 || props.item.currency !== props.baseCurrency);

const menuItems = computed<DropdownMenuItem[][]>(() => [
    [
        {
            label: detailsOpen.value ? 'Hide details' : 'View details',
            icon: detailsOpen.value ? 'i-lucide-chevron-up' : 'i-lucide-info',
            onSelect: () => {
                detailsOpen.value = !detailsOpen.value;
            },
        },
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
        <div class="py-3.5 first:pt-0 last:pb-0">
            <!-- Uniform-height Primary Row -->
            <div class="flex items-center gap-3 sm:gap-3.5 min-h-[3.25rem]">
                <!-- Purchased Toggle -->
                <UButton
                    size="sm"
                    :color="props.item.status === 'purchased' ? 'success' : 'neutral'"
                    :variant="props.item.status === 'purchased' ? 'solid' : 'outline'"
                    :icon="props.item.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-circle'"
                    :aria-label="`Toggle purchased: ${props.item.name}`"
                    :aria-pressed="props.item.status === 'purchased'"
                    class="shrink-0"
                    @click="emit('togglePurchased', props.item)"
                />

                <!-- Consistent Thumbnail Slot (size-11 mobile, size-12 desktop) -->
                <button
                    type="button"
                    class="size-11 sm:size-12 rounded-lg overflow-hidden border border-default bg-elevated/60 flex items-center justify-center shrink-0 hover:border-accented transition-colors"
                    aria-label="Toggle item details"
                    @click="detailsOpen = !detailsOpen"
                >
                    <img
                        v-if="props.item.image_url"
                        :src="props.item.image_url"
                        alt=""
                        loading="lazy"
                        class="w-full h-full object-cover"
                    />
                    <UIcon v-else name="i-lucide-package" class="size-5 text-dimmed" />
                </button>

                <!-- Right-of-thumbnail 2-line block: Line 1 has title + actions; Line 2 spans full width -->
                <div class="min-w-0 flex-1 space-y-1">
                    <!-- Line 1: Title + Desktop Price + Actions -->
                    <div class="h-6 flex items-center justify-between gap-2">
                        <button
                            type="button"
                            class="min-w-0 flex-1 text-left font-medium text-base leading-6 truncate hover:text-primary transition-colors"
                            :class="props.item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'"
                            :title="props.item.name"
                            @click="detailsOpen = !detailsOpen"
                        >
                            {{ props.item.name }}
                        </button>

                        <div class="flex items-center gap-0.5 sm:gap-1 shrink-0">
                            <span
                                class="hidden sm:inline-block text-base font-semibold text-highlighted tabular-nums mr-1.5"
                            >
                                {{ formatMinor(props.item.total_base_minor, props.baseCurrency) }}
                            </span>

                            <UTooltip :text="detailsOpen ? 'Hide details' : 'Show details'">
                                <UButton
                                    size="xs"
                                    variant="ghost"
                                    color="neutral"
                                    icon="i-lucide-chevron-down"
                                    :aria-label="detailsOpen ? 'Hide item details' : 'Show item details'"
                                    :aria-expanded="detailsOpen"
                                    :ui="{
                                        leadingIcon: [
                                            'transition-transform duration-150',
                                            detailsOpen ? 'rotate-180' : '',
                                        ],
                                    }"
                                    @click="detailsOpen = !detailsOpen"
                                />
                            </UTooltip>

                            <UDropdownMenu :items="menuItems">
                                <UButton
                                    size="xs"
                                    variant="ghost"
                                    color="neutral"
                                    icon="i-lucide-ellipsis-vertical"
                                    :aria-label="`Item actions for ${props.item.name}`"
                                />
                            </UDropdownMenu>
                        </div>
                    </div>

                    <!-- Line 2: Full-width unobstructed strip for mobile price + high-contrast compact icon indicators -->
                    <div class="h-6 flex items-center gap-1 sm:gap-2 overflow-hidden">
                        <!-- Mobile Price -->
                        <span class="sm:hidden text-sm font-semibold text-highlighted tabular-nums shrink-0 mr-0.5">
                            {{ formatMinor(props.item.total_base_minor, props.baseCurrency) }}
                        </span>

                        <!-- Quantity pill -->
                        <span
                            v-if="props.item.quantity > 1"
                            class="inline-flex items-center rounded bg-elevated text-default px-1 sm:px-1.5 py-0.5 text-xs font-medium tabular-nums shrink-0"
                        >
                            ×{{ props.item.quantity }}
                        </span>

                        <!-- Public indicator: compact icon-only on mobile/sm, labeled on md+ -->
                        <UTooltip v-if="props.item.is_public" text="Visible on your public gift wishlist">
                            <span
                                class="inline-flex items-center gap-1 rounded bg-primary/12 text-emerald-700 dark:text-emerald-300 p-1 md:px-1.5 md:py-0.5 text-xs font-medium shrink-0"
                            >
                                <UIcon name="i-lucide-globe" class="size-3.5" />
                                <span class="sr-only md:not-sr-only">Public</span>
                            </span>
                        </UTooltip>

                        <!-- Prerequisites indicator: compact high-contrast amber icon on mobile/sm, labeled on md+ -->
                        <UTooltip v-if="unpurchasedDeps.length > 0" :text="depsTooltip">
                            <button
                                type="button"
                                class="inline-flex items-center gap-1 rounded bg-amber-500/15 text-amber-800 dark:text-amber-300 p-1 md:px-1.5 md:py-0.5 text-xs font-medium shrink-0 hover:bg-amber-500/25 transition-colors"
                                :aria-label="depsTooltip"
                                @click="detailsOpen = true"
                            >
                                <UIcon name="i-lucide-link-2" class="size-3.5" />
                                <span class="hidden md:inline">Requires {{ unpurchasedDeps.length }}</span>
                            </button>
                        </UTooltip>

                        <!-- Notes indicator: compact icon on mobile/sm, truncated preview on lg+ -->
                        <UTooltip v-if="props.item.notes" :text="props.item.notes">
                            <button
                                type="button"
                                class="inline-flex items-center gap-1 rounded bg-elevated text-muted p-1 lg:px-1.5 lg:py-0.5 text-xs font-medium shrink-0 hover:text-highlighted transition-colors"
                                :aria-label="`Show item notes: ${props.item.notes}`"
                                @click="detailsOpen = !detailsOpen"
                            >
                                <UIcon name="i-lucide-file-text" class="size-3.5" />
                                <span class="hidden lg:inline max-w-44 truncate">{{ props.item.notes }}</span>
                            </button>
                        </UTooltip>

                        <!-- Assigned member indicator -->
                        <UTooltip v-if="props.item.assigned_to_name" :text="`For ${props.item.assigned_to_name}`">
                            <span
                                class="inline-flex items-center gap-1 rounded bg-elevated text-muted p-1 md:px-1.5 md:py-0.5 text-xs font-medium shrink-0"
                            >
                                <UIcon name="i-lucide-user" class="size-3.5" />
                                <span class="sr-only md:not-sr-only">{{ props.item.assigned_to_name }}</span>
                            </span>
                        </UTooltip>

                        <!-- Subtle desktop fallback when no badges are active -->
                        <span
                            v-if="
                                !props.item.is_public &&
                                unpurchasedDeps.length === 0 &&
                                !props.item.notes &&
                                !props.item.assigned_to_name &&
                                props.item.quantity === 1
                            "
                            class="hidden sm:inline text-sm text-muted truncate"
                        >
                            Added by {{ props.item.added_by_name }}
                        </span>
                    </div>
                </div>
            </div>

            <!-- Collapsible Details Section -->
            <UCollapsible v-model:open="detailsOpen">
                <template #content>
                    <div
                        class="mt-3 sm:ml-[5.5rem] rounded-xl border border-default bg-elevated/50 p-3.5 sm:p-4 space-y-3 text-sm"
                    >
                        <div class="flex items-start justify-between gap-3">
                            <p class="font-semibold text-highlighted leading-snug">
                                {{ props.item.name }}
                            </p>
                            <UBadge
                                size="sm"
                                :color="props.item.status === 'purchased' ? 'success' : 'neutral'"
                                variant="subtle"
                                class="shrink-0"
                            >
                                {{ props.item.status === 'purchased' ? 'Purchased' : 'Planned' }}
                            </UBadge>
                        </div>

                        <div class="flex flex-wrap items-center gap-x-4 gap-y-1.5 text-muted">
                            <span v-if="showUnitBreakdown" class="tabular-nums">
                                <strong class="font-medium text-default">Unit price:</strong>
                                {{ formatMinor(props.item.unit_price_minor, props.item.currency) }} ×
                                {{ props.item.quantity }}
                                <template v-if="props.item.currency !== props.baseCurrency">
                                    ({{ formatMinor(props.item.total_base_minor, props.baseCurrency) }})
                                </template>
                            </span>
                            <span>
                                <strong class="font-medium text-default">Added by:</strong>
                                {{ props.item.added_by_name }}
                            </span>
                            <span v-if="props.item.assigned_to_name">
                                <strong class="font-medium text-default">For:</strong>
                                {{ props.item.assigned_to_name }}
                            </span>
                            <span>
                                <strong class="font-medium text-default">Visibility:</strong>
                                {{ props.item.is_public ? 'Public gift wishlist' : 'Private household only' }}
                            </span>
                        </div>

                        <div v-if="props.item.notes" class="rounded-lg bg-default/70 border border-default px-3 py-2">
                            <p class="text-xs font-medium text-muted mb-0.5">Notes</p>
                            <p class="text-sm text-default whitespace-pre-line leading-relaxed">
                                {{ props.item.notes }}
                            </p>
                        </div>

                        <div v-if="allDeps.length > 0" class="space-y-1.5">
                            <p class="text-xs font-medium text-muted">Required items</p>
                            <div class="flex flex-wrap gap-1.5">
                                <span
                                    v-for="req in allDeps"
                                    :key="req.id"
                                    class="inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs font-medium"
                                    :class="
                                        req.status === 'purchased'
                                            ? 'bg-success/12 text-emerald-700 dark:text-emerald-300'
                                            : 'bg-amber-500/15 text-amber-800 dark:text-amber-300'
                                    "
                                >
                                    <UIcon
                                        :name="req.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-link-2'"
                                        class="size-3.5 shrink-0"
                                    />
                                    <span>{{ req.name }}</span>
                                </span>
                            </div>
                        </div>

                        <div class="flex flex-wrap items-center gap-2 pt-1">
                            <UButton
                                v-if="props.item.url"
                                :href="props.item.url"
                                target="_blank"
                                rel="noopener noreferrer"
                                size="sm"
                                variant="soft"
                                color="primary"
                                trailing-icon="i-lucide-external-link"
                                label="Open Store"
                            />
                            <UButton
                                size="sm"
                                variant="outline"
                                color="neutral"
                                icon="i-lucide-pencil"
                                label="Edit"
                                @click="emit('edit', props.item)"
                            />
                            <UButton
                                size="sm"
                                variant="ghost"
                                :color="props.item.is_public ? 'primary' : 'neutral'"
                                icon="i-lucide-globe"
                                :label="props.item.is_public ? 'Make Private' : 'Make Public'"
                                @click="emit('togglePublic', props.item)"
                            />
                        </div>
                    </div>
                </template>
            </UCollapsible>
        </div>
    </UContextMenu>
</template>
