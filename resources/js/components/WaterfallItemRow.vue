<script setup lang="ts">
import type { WaterfallItem } from '@/types';

const props = defineProps<{
    item: WaterfallItem;
    formattedTotal: string;
}>();
</script>

<template>
    <div class="py-4 first:pt-0 last:pb-0 space-y-2.5">
        <!-- Row 1: Title + Total Price -->
        <div class="flex items-start justify-between gap-3">
            <div class="min-w-0 flex-1">
                <a
                    v-if="props.item.url"
                    :href="props.item.url"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="block font-medium text-base text-highlighted hover:text-primary hover:underline leading-snug line-clamp-2 sm:truncate"
                >
                    {{ props.item.name }}
                </a>
                <p v-else class="font-medium text-base text-highlighted leading-snug line-clamp-2 sm:truncate">
                    {{ props.item.name }}
                </p>
            </div>

            <span class="text-base font-semibold text-highlighted tabular-nums shrink-0">
                {{ props.formattedTotal }}
            </span>
        </div>

        <!-- Row 2: Metadata badges + ETA -->
        <div class="flex items-center justify-between gap-2 flex-wrap">
            <div class="flex items-center gap-2 flex-wrap">
                <UBadge size="sm" :color="props.item.priority === 'must_have' ? 'primary' : 'neutral'" variant="subtle">
                    {{ props.item.group_name }}
                </UBadge>
                <UBadge v-if="props.item.quantity > 1" size="sm" color="neutral" variant="subtle" class="tabular-nums">
                    ×{{ props.item.quantity }}
                </UBadge>
            </div>

            <UBadge
                size="sm"
                :color="props.item.funding_percent === 100 ? 'success' : 'neutral'"
                variant="subtle"
                :icon="props.item.funding_percent === 100 ? 'i-lucide-check' : 'i-lucide-clock'"
            >
                <template v-if="props.item.funding_percent === 100">Funded</template>
                <template v-else-if="props.item.eta_months !== null">~{{ props.item.eta_months }} mo</template>
                <template v-else>No surplus</template>
            </UBadge>
        </div>

        <!-- Row 3: Progress bar -->
        <UProgress
            :model-value="props.item.funding_percent"
            :color="props.item.funding_percent === 100 ? 'success' : 'primary'"
            size="sm"
        />
    </div>
</template>
