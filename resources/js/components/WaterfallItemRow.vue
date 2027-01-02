<script setup lang="ts">
import ItemFact from '@/components/ItemFact.vue';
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

        <div class="flex items-center gap-3">
            <UBadge v-if="props.item.priority === 'must_have'" color="secondary" label="Must Have" />
            <ItemFact icon="i-lucide-folder" :label="props.item.group_name" />
            <ItemFact v-if="props.item.quantity > 1" :label="`×${props.item.quantity}`" class="shrink-0" />
            <UBadge
                v-if="props.item.funding_percent === 100"
                color="success"
                icon="i-lucide-check"
                label="Funded"
                class="ms-auto shrink-0"
            />
            <ItemFact
                v-else-if="props.item.eta_months !== null"
                icon="i-lucide-clock"
                :label="`~${props.item.eta_months} mo`"
                class="ms-auto shrink-0"
            />
            <UBadge v-else color="warning" icon="i-lucide-triangle-alert" label="No surplus" class="ms-auto shrink-0" />
        </div>

        <ItemFact
            v-if="props.item.required_by"
            icon="i-lucide-link-2"
            :label="`Required by ${props.item.required_by}`"
            class="max-w-full"
        />

        <UProgress
            :model-value="props.item.funding_percent"
            :color="props.item.funding_percent === 100 ? 'success' : 'primary'"
            size="sm"
        />
    </div>
</template>
