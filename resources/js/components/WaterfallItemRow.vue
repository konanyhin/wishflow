<script setup lang="ts">
import type { WaterfallItem } from '@/types';

const props = defineProps<{
    item: WaterfallItem;
    formattedTotal: string;
}>();
</script>

<template>
    <div class="space-y-2 py-4 first:pt-0 last:pb-0">
        <div class="flex flex-wrap items-baseline gap-x-3">
            <p class="min-w-0 flex-1 basis-40 truncate text-base font-medium text-highlighted">
                <ULink
                    v-if="props.item.url"
                    :href="props.item.url"
                    target="_blank"
                    rel="noopener noreferrer"
                    :title="props.item.name"
                    class="text-highlighted hover:text-primary"
                >
                    {{ props.item.name }}
                </ULink>
                <span v-else :title="props.item.name">{{ props.item.name }}</span>
            </p>
            <span class="text-base font-semibold text-highlighted tabular-nums">{{ props.formattedTotal }}</span>
        </div>

        <div class="flex items-center gap-2">
            <UBadge
                :color="props.item.priority === 'must_have' ? 'primary' : 'neutral'"
                class="max-w-full min-w-0"
                :title="props.item.group_name"
            >
                <span class="truncate">{{ props.item.group_name }}</span>
            </UBadge>
            <UBadge v-if="props.item.quantity > 1" color="neutral" class="shrink-0 tabular-nums">
                ×{{ props.item.quantity }}
            </UBadge>
            <UBadge
                :color="props.item.funding_percent === 100 ? 'success' : 'neutral'"
                :icon="props.item.funding_percent === 100 ? 'i-lucide-check' : 'i-lucide-clock'"
                class="ms-auto shrink-0 tabular-nums"
            >
                <template v-if="props.item.funding_percent === 100">Funded</template>
                <template v-else-if="props.item.eta_months !== null">~{{ props.item.eta_months }} mo</template>
                <template v-else>No surplus</template>
            </UBadge>
        </div>

        <UProgress
            :model-value="props.item.funding_percent"
            :color="props.item.funding_percent === 100 ? 'success' : 'primary'"
            size="sm"
        />
    </div>
</template>
