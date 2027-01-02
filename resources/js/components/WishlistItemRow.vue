<script setup lang="ts">
import type { ContextMenuItem, DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
import HouseholdUser from '@/components/HouseholdUser.vue';
import ItemFact from '@/components/ItemFact.vue';
import RequiredItemBadge from '@/components/RequiredItemBadge.vue';
import { formatMinor, wrappable } from '@/lib/money';
import { disclosureButton } from '@/lib/ui';
import type { WishlistGroup, WishlistItem } from '@/types';

const props = defineProps<{
    item: WishlistItem;
    requiredItems: { item: WishlistItem; group?: WishlistGroup }[];
    highlighted?: boolean;
    baseCurrency: string;
}>();

const emit = defineEmits<{
    togglePurchased: [item: WishlistItem];
    togglePublic: [item: WishlistItem];
    toggleArchived: [item: WishlistItem];
    reorder: [item: WishlistItem, direction: 'up' | 'down'];
    edit: [item: WishlistItem];
    delete: [item: WishlistItem];
    locate: [item: WishlistItem];
}>();

const detailsOpen = ref(false);

const unpurchasedDeps = computed(() => props.requiredItems.filter(({ item }) => item.status !== 'purchased'));

const depsTooltip = computed(() =>
    unpurchasedDeps.value.length > 0
        ? `Requires ${unpurchasedDeps.value.length}: ${unpurchasedDeps.value.map(({ item }) => item.name).join(', ')}`
        : '',
);

const isPurchased = computed(() => props.item.status === 'purchased');
const isArchived = computed(() => props.item.status === 'archived');

const hasBadges = computed(
    () =>
        props.item.quantity > 1 ||
        isArchived.value ||
        props.item.is_public ||
        unpurchasedDeps.value.length > 0 ||
        Boolean(props.item.assigned_to_name || props.item.notes),
);

const unitPrice = computed(
    () =>
        (props.item.quantity > 1 ? `${props.item.quantity} × ` : '') +
        formatMinor(props.item.unit_price_minor, props.item.currency),
);

const menuItems = computed<DropdownMenuItem[][]>(() => [
    [
        {
            label: detailsOpen.value ? 'Hide details' : 'View details',
            icon: detailsOpen.value ? 'i-lucide-chevron-up' : 'i-lucide-info',
            onSelect: () => {
                detailsOpen.value = !detailsOpen.value;
            },
        },
        ...(isArchived.value
            ? [
                  {
                      label: 'Restore item',
                      icon: 'i-lucide-archive-restore',
                      onSelect: () => emit('toggleArchived', props.item),
                  },
              ]
            : [
                  {
                      label: isPurchased.value ? 'Mark as planned' : 'Mark as purchased',
                      icon: isPurchased.value ? 'i-lucide-undo-2' : 'i-lucide-check',
                      onSelect: () => emit('togglePurchased', props.item),
                  },
                  {
                      label: props.item.is_public ? 'Hide from public wishlist' : 'Show on public wishlist',
                      icon: 'i-lucide-globe',
                      onSelect: () => emit('togglePublic', props.item),
                  },
              ]),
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
        ...(props.item.status === 'planned'
            ? [
                  {
                      label: 'Archive item',
                      icon: 'i-lucide-archive',
                      onSelect: () => emit('toggleArchived', props.item),
                  },
              ]
            : []),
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
        <div :id="`item-${props.item.id}`" class="py-4 first:pt-0 last:pb-0">
            <div class="flex items-center gap-2 sm:gap-3">
                <UButton
                    v-if="isArchived"
                    size="sm"
                    color="neutral"
                    variant="outline"
                    icon="i-lucide-archive-restore"
                    :aria-label="`Restore item: ${props.item.name}`"
                    title="Restore item"
                    class="shrink-0"
                    @click="emit('toggleArchived', props.item)"
                />
                <UButton
                    v-else
                    size="sm"
                    :color="isPurchased ? 'success' : 'neutral'"
                    :variant="isPurchased ? 'solid' : 'outline'"
                    icon="i-lucide-check"
                    :aria-label="`Toggle purchased: ${props.item.name}`"
                    :aria-pressed="isPurchased"
                    class="shrink-0"
                    :ui="{ leadingIcon: isPurchased ? '' : 'text-dimmed' }"
                    @click="emit('togglePurchased', props.item)"
                />

                <UAvatar
                    :src="props.item.image_url ?? undefined"
                    icon="i-lucide-package"
                    alt=""
                    loading="lazy"
                    size="3xl"
                    class="rounded-lg ring ring-default max-sm:hidden"
                />

                <div class="min-w-0 flex-1 space-y-1">
                    <div class="flex flex-wrap items-baseline gap-x-3">
                        <button
                            type="button"
                            class="min-w-0 flex-1 basis-40 rounded-sm text-left text-base font-medium transition-colors hover:text-primary"
                            :class="[
                                isPurchased && 'line-through',
                                props.highlighted
                                    ? 'text-primary'
                                    : isPurchased || isArchived
                                      ? 'text-muted'
                                      : 'text-highlighted',
                                detailsOpen ? 'wrap-anywhere' : 'truncate',
                            ]"
                            data-item-name
                            :title="props.item.name"
                            :aria-expanded="detailsOpen"
                            @click="detailsOpen = !detailsOpen"
                        >
                            {{ props.item.name }}
                        </button>
                        <span class="text-base font-semibold text-highlighted tabular-nums">
                            {{ wrappable(formatMinor(props.item.total_base_minor, props.baseCurrency)) }}
                        </span>
                    </div>

                    <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <UBadge v-if="isArchived" color="info" icon="i-lucide-archive" label="Archived" />
                        <UBadge v-else-if="props.item.is_public" color="info" icon="i-lucide-globe" label="Public" />
                        <UTooltip v-if="unpurchasedDeps.length > 0" :text="depsTooltip">
                            <UBadge
                                as="button"
                                type="button"
                                color="warning"
                                icon="i-lucide-link-2"
                                :label="`Requires ${unpurchasedDeps.length}`"
                                @click="detailsOpen = true"
                            />
                        </UTooltip>
                        <ItemFact v-if="props.item.quantity > 1" :label="unitPrice" class="shrink-0" />
                        <ItemFact
                            v-if="props.item.notes"
                            icon="i-lucide-sticky-note"
                            :label="props.item.notes"
                            class="max-w-56 max-sm:hidden"
                        />
                        <HouseholdUser
                            v-if="props.item.assigned_to_id && props.item.assigned_to_name"
                            :user-id="props.item.assigned_to_id"
                            :name="props.item.assigned_to_name"
                            compact
                            class="max-w-44"
                        />
                        <div v-if="!hasBadges" class="flex min-w-0 items-center gap-1.5 text-sm text-muted">
                            <span class="shrink-0">Added by</span>
                            <HouseholdUser :user-id="props.item.added_by_id" :name="props.item.added_by_name" compact />
                        </div>
                    </div>
                </div>

                <div class="-me-1.5 flex shrink-0 items-center">
                    <UTooltip :text="detailsOpen ? 'Hide details' : 'Show details'">
                        <UButton
                            v-bind="disclosureButton"
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-chevron-down"
                            :aria-label="detailsOpen ? 'Hide item details' : 'Show item details'"
                            :aria-expanded="detailsOpen"
                            @click="detailsOpen = !detailsOpen"
                        />
                    </UTooltip>
                    <UDropdownMenu :items="menuItems">
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-ellipsis-vertical"
                            :aria-label="`Item actions for ${props.item.name}`"
                        />
                    </UDropdownMenu>
                </div>
            </div>

            <UCollapsible v-model:open="detailsOpen">
                <template #content>
                    <!-- Lines up with the item's name. Padding, not margin, so that the height animation includes it. -->
                    <div class="space-y-4 ps-9 pt-4 text-sm sm:ps-25">
                        <dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
                            <div class="min-w-0">
                                <dt class="text-muted">Unit Price</dt>
                                <dd class="mt-1 font-medium text-highlighted tabular-nums wrap-anywhere">
                                    {{ wrappable(unitPrice) }}
                                </dd>
                            </div>
                            <div class="min-w-0">
                                <dt class="text-muted">Visibility</dt>
                                <dd class="mt-1 font-medium text-highlighted">
                                    {{ props.item.is_public && !isArchived ? 'Public wishlist' : 'Household only' }}
                                </dd>
                            </div>
                            <div class="min-w-0 max-sm:col-span-2">
                                <dt class="text-muted">For</dt>
                                <dd class="mt-1 font-medium text-highlighted">
                                    <HouseholdUser
                                        v-if="props.item.assigned_to_id && props.item.assigned_to_name"
                                        :user-id="props.item.assigned_to_id"
                                        :name="props.item.assigned_to_name"
                                    />
                                    <template v-else>Anyone</template>
                                </dd>
                            </div>
                            <div class="min-w-0 max-sm:col-span-2">
                                <dt class="text-muted">Added By</dt>
                                <dd class="mt-1">
                                    <HouseholdUser :user-id="props.item.added_by_id" :name="props.item.added_by_name" />
                                </dd>
                            </div>
                        </dl>

                        <div v-if="props.item.notes">
                            <p class="text-muted">Notes</p>
                            <p class="mt-1 whitespace-pre-line text-default wrap-anywhere">
                                {{ props.item.notes }}
                            </p>
                        </div>

                        <div v-if="props.requiredItems.length > 0">
                            <p class="text-muted">Required Items</p>
                            <div class="mt-1 flex flex-wrap gap-2">
                                <RequiredItemBadge
                                    v-for="required in props.requiredItems"
                                    :key="required.item.id"
                                    :item="required.item"
                                    :group="required.group"
                                    :base-currency="props.baseCurrency"
                                    @locate="emit('locate', $event)"
                                />
                            </div>
                        </div>

                        <div class="flex flex-wrap items-center gap-2">
                            <UButton
                                v-if="props.item.url"
                                :href="props.item.url"
                                target="_blank"
                                rel="noopener noreferrer"
                                size="sm"
                                variant="soft"
                                trailing-icon="i-lucide-external-link"
                                label="View in Store"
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
                                v-if="!isArchived"
                                size="sm"
                                variant="outline"
                                color="neutral"
                                :icon="props.item.is_public ? 'i-lucide-lock' : 'i-lucide-globe'"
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
