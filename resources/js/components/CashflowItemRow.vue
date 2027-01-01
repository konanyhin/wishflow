<script setup lang="ts">
import type { ContextMenuItem, DropdownMenuItem } from '@nuxt/ui';
import { computed } from 'vue';
import { formatMinor } from '@/lib/money';
import type { CashflowItem } from '@/types';

const props = defineProps<{
    item: CashflowItem;
    baseCurrency: string;
    showProgress?: boolean;
}>();

const emit = defineEmits<{
    edit: [item: CashflowItem];
    delete: [item: CashflowItem];
}>();

const frequencyLabel = computed(() => {
    switch (props.item.frequency) {
        case 'weekly':
            return 'Weekly';
        case 'yearly':
            return 'Yearly';
        default:
            return 'Monthly';
    }
});

const showOriginalRate = computed(
    () => props.item.frequency !== 'monthly' || props.item.currency !== props.baseCurrency,
);

const menuItems = computed<DropdownMenuItem[][]>(() => [
    [
        {
            label: 'Edit entry',
            icon: 'i-lucide-pencil',
            onSelect: () => emit('edit', props.item),
        },
    ],
    [
        {
            label: 'Delete entry',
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
        <div class="flex items-start gap-3 py-4 first:pt-0 last:pb-0">
            <div class="min-w-0 flex-1 space-y-2">
                <div class="flex flex-wrap items-baseline gap-x-3">
                    <p
                        class="min-w-0 flex-1 basis-40 truncate text-base font-medium"
                        :class="props.item.is_active ? 'text-highlighted' : 'text-muted line-through'"
                        :title="props.item.name"
                    >
                        {{ props.item.name }}
                    </p>
                    <span class="text-base font-semibold text-highlighted tabular-nums">
                        {{ formatMinor(props.item.monthly_base_minor, props.baseCurrency) }}
                    </span>
                </div>

                <div class="flex flex-wrap items-center gap-2 text-sm text-muted tabular-nums">
                    <UBadge v-if="props.item.category" color="neutral" class="max-w-full" :title="props.item.category">
                        <span class="truncate">{{ props.item.category }}</span>
                    </UBadge>
                    <UBadge v-if="!props.item.is_active" color="warning">Paused</UBadge>
                    <span>
                        {{ frequencyLabel }}
                        <template v-if="showOriginalRate">
                            · {{ formatMinor(props.item.amount_minor, props.item.currency) }}
                        </template>
                    </span>
                    <span v-if="props.showProgress" class="sm:ms-auto">{{ props.item.pct_of_income }}% of income</span>
                </div>

                <UProgress v-if="props.showProgress" :model-value="Math.min(100, props.item.pct_of_income)" size="sm" />
            </div>

            <UDropdownMenu :items="menuItems">
                <UButton
                    size="sm"
                    variant="ghost"
                    color="neutral"
                    icon="i-lucide-ellipsis-vertical"
                    class="-me-1.5 shrink-0"
                    :aria-label="`Entry actions for ${props.item.name}`"
                />
            </UDropdownMenu>
        </div>
    </UContextMenu>
</template>
