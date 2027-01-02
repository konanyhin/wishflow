<script setup lang="ts">
import HouseholdUser from '@/components/HouseholdUser.vue';
import { formatMinor, wrappable } from '@/lib/money';
import type { WishlistGroup, WishlistItem } from '@/types';

const props = defineProps<{
    item: WishlistItem;
    group?: WishlistGroup;
    baseCurrency: string;
}>();

const emit = defineEmits<{
    locate: [item: WishlistItem];
}>();

// Closing normally returns focus to the badge, which would scroll away from the located item.
let locating = false;

function locate(close: () => void) {
    locating = true;
    close();
    emit('locate', props.item);
}

function onCloseAutoFocus(event: Event) {
    if (locating) event.preventDefault();
    locating = false;
}
</script>

<template>
    <UPopover :content="{ align: 'start', onCloseAutoFocus }">
        <UBadge
            as="button"
            type="button"
            :color="props.item.status === 'purchased' ? 'success' : 'warning'"
            :icon="props.item.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-link-2'"
            :label="props.item.name"
            :title="props.item.name"
            class="max-w-full"
        />
        <template #content="{ close }">
            <div class="w-72 space-y-4 p-4 text-sm">
                <div class="flex items-center gap-3">
                    <UAvatar
                        :src="props.item.image_url ?? undefined"
                        icon="i-lucide-package"
                        alt=""
                        size="3xl"
                        class="shrink-0 rounded-lg ring ring-default"
                    />
                    <div class="min-w-0">
                        <p class="line-clamp-2 text-base font-medium text-highlighted wrap-anywhere">
                            {{ props.item.name }}
                        </p>
                        <p class="text-base font-semibold text-highlighted tabular-nums">
                            {{ wrappable(formatMinor(props.item.total_base_minor, props.baseCurrency)) }}
                        </p>
                    </div>
                </div>

                <dl class="space-y-2">
                    <div class="flex items-center justify-between gap-4">
                        <dt class="shrink-0 text-muted">Group</dt>
                        <dd class="truncate font-medium text-highlighted" :title="props.group?.name">
                            {{ props.group?.name ?? 'No group' }}
                        </dd>
                    </div>
                    <div class="flex items-center justify-between gap-4">
                        <dt class="shrink-0 text-muted">Status</dt>
                        <dd class="font-medium text-highlighted">
                            <UBadge v-if="props.item.status === 'purchased'" color="success" label="Purchased" />
                            <UBadge v-else-if="props.item.status === 'archived'" color="info" label="Archived" />
                            <template v-else>Planned</template>
                        </dd>
                    </div>
                    <div v-if="props.item.quantity > 1" class="flex items-center justify-between gap-4">
                        <dt class="shrink-0 text-muted">Quantity</dt>
                        <dd class="font-medium text-highlighted tabular-nums">{{ props.item.quantity }}</dd>
                    </div>
                    <div class="flex items-center justify-between gap-4">
                        <dt class="shrink-0 text-muted">For</dt>
                        <dd class="min-w-0 font-medium text-highlighted">
                            <HouseholdUser
                                v-if="props.item.assigned_to_id && props.item.assigned_to_name"
                                :user-id="props.item.assigned_to_id"
                                :name="props.item.assigned_to_name"
                                compact
                            />
                            <template v-else>Anyone</template>
                        </dd>
                    </div>
                </dl>

                <UButton
                    block
                    size="sm"
                    variant="soft"
                    icon="i-lucide-locate"
                    label="Show in Wishlist"
                    @click="locate(close)"
                />
            </div>
        </template>
    </UPopover>
</template>
