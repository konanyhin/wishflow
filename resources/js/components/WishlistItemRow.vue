<script setup lang="ts">
import type { ContextMenuItem, DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
import { formatMinor, wrappable } from '@/lib/money';
import { disclosureButton } from '@/lib/ui';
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

const isPurchased = computed(() => props.item.status === 'purchased');

const hasBadges = computed(
    () =>
        props.item.quantity > 1 ||
        props.item.is_public ||
        unpurchasedDeps.value.length > 0 ||
        Boolean(props.item.assigned_to_name || props.item.notes),
);

const facts = computed(() => [
    {
        label: 'Unit Price',
        value:
            formatMinor(props.item.unit_price_minor, props.item.currency) +
            (props.item.quantity > 1 ? ` × ${props.item.quantity}` : ''),
    },
    { label: 'For', value: props.item.assigned_to_name ?? 'Anyone' },
    { label: 'Added By', value: props.item.added_by_name },
    { label: 'Visibility', value: props.item.is_public ? 'Public wishlist' : 'Household only' },
]);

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
            label: isPurchased.value ? 'Mark as planned' : 'Mark as purchased',
            icon: isPurchased.value ? 'i-lucide-undo-2' : 'i-lucide-check',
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
        <div class="py-4 first:pt-0 last:pb-0">
            <div class="flex items-center gap-2 sm:gap-3">
                <UButton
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
                                isPurchased ? 'text-muted line-through' : 'text-highlighted',
                                detailsOpen ? 'wrap-anywhere' : 'truncate',
                            ]"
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

                    <div class="flex flex-wrap items-center gap-2">
                        <UBadge v-if="props.item.quantity > 1" color="neutral" class="tabular-nums">
                            ×{{ props.item.quantity }}
                        </UBadge>
                        <UBadge v-if="props.item.is_public" color="primary" icon="i-lucide-globe" label="Public" />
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
                        <UBadge
                            v-if="props.item.assigned_to_name"
                            color="neutral"
                            icon="i-lucide-user"
                            :label="props.item.assigned_to_name"
                            class="max-w-44"
                        />
                        <UBadge
                            v-if="props.item.notes"
                            color="neutral"
                            icon="i-lucide-sticky-note"
                            :label="props.item.notes"
                            class="max-w-44 max-sm:hidden"
                        />
                        <span v-if="!hasBadges" class="truncate text-sm text-muted">
                            Added by {{ props.item.added_by_name }}
                        </span>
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
                    <!-- Padding, not margin, so that the height animation includes it. -->
                    <div class="pt-4">
                        <UCard variant="subtle" :ui="{ body: 'space-y-4 text-sm' }">
                            <dl class="grid grid-cols-[repeat(auto-fit,minmax(8rem,1fr))] gap-4">
                                <div v-for="fact in facts" :key="fact.label" class="min-w-0">
                                    <dt class="text-muted">{{ fact.label }}</dt>
                                    <dd class="mt-1 font-medium text-highlighted tabular-nums wrap-anywhere">
                                        {{ fact.value }}
                                    </dd>
                                </div>
                            </dl>

                            <div v-if="props.item.notes">
                                <p class="text-muted">Notes</p>
                                <p class="mt-1 whitespace-pre-line text-default wrap-anywhere">
                                    {{ props.item.notes }}
                                </p>
                            </div>

                            <div v-if="allDeps.length > 0">
                                <p class="text-muted">Required Items</p>
                                <div class="mt-1 flex flex-wrap gap-2">
                                    <UBadge
                                        v-for="req in allDeps"
                                        :key="req.id"
                                        :color="req.status === 'purchased' ? 'success' : 'warning'"
                                        :icon="req.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-link-2'"
                                        :label="req.name"
                                        class="max-w-full"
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
                                    size="sm"
                                    variant="outline"
                                    color="neutral"
                                    :icon="props.item.is_public ? 'i-lucide-lock' : 'i-lucide-globe'"
                                    :label="props.item.is_public ? 'Make Private' : 'Make Public'"
                                    @click="emit('togglePublic', props.item)"
                                />
                            </div>
                        </UCard>
                    </div>
                </template>
            </UCollapsible>
        </div>
    </UContextMenu>
</template>
