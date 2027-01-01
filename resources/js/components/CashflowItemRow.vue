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
        <div class="py-4 first:pt-0 last:pb-0 space-y-2.5">
            <!-- Row 1: Title + Monthly Amount + Actions -->
            <div class="flex items-center justify-between gap-3">
                <div class="min-w-0 flex-1">
                    <p
                        class="font-medium text-base leading-snug truncate"
                        :class="!props.item.is_active ? 'line-through text-muted' : 'text-highlighted'"
                    >
                        {{ props.item.name }}
                    </p>
                </div>

                <div class="flex items-center gap-1.5 shrink-0">
                    <span class="text-base font-semibold text-highlighted tabular-nums">
                        {{ formatMinor(props.item.monthly_base_minor, props.baseCurrency) }}
                    </span>

                    <div class="hidden sm:flex items-center gap-0.5 ml-1">
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="neutral"
                            icon="i-lucide-pencil"
                            :aria-label="`Edit entry ${props.item.name}`"
                            @click="emit('edit', props.item)"
                        />
                        <UButton
                            size="sm"
                            variant="ghost"
                            color="error"
                            icon="i-lucide-trash-2"
                            :aria-label="`Delete entry ${props.item.name}`"
                            @click="emit('delete', props.item)"
                        />
                    </div>

                    <div class="sm:hidden">
                        <UDropdownMenu :items="menuItems">
                            <UButton
                                size="sm"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-ellipsis-vertical"
                                :aria-label="`Entry actions for ${props.item.name}`"
                            />
                        </UDropdownMenu>
                    </div>
                </div>
            </div>

            <!-- Row 2: Clean metadata without duplicate price -->
            <div class="flex items-center justify-between gap-2 flex-wrap text-sm text-muted">
                <div class="flex items-center gap-2 flex-wrap">
                    <UBadge v-if="props.item.category" size="sm" color="neutral" variant="subtle">
                        {{ props.item.category }}
                    </UBadge>
                    <UBadge v-if="!props.item.is_active" size="sm" color="warning" variant="subtle"> Paused </UBadge>
                    <span>
                        {{ frequencyLabel }}
                        <template v-if="showOriginalRate">
                            · {{ formatMinor(props.item.amount_minor, props.item.currency) }}
                        </template>
                    </span>
                </div>

                <span v-if="props.showProgress" class="tabular-nums font-medium">
                    {{ props.item.pct_of_income }}% of income
                </span>
            </div>

            <UProgress
                v-if="props.showProgress"
                :model-value="Math.min(100, props.item.pct_of_income)"
                size="sm"
                color="primary"
            />
        </div>
    </UContextMenu>
</template>
