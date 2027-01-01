<script setup lang="ts">
import { computed } from 'vue';
import { currencyName, formatCurrencyLabel } from '@/lib/money';

const code = defineModel<string>();

const props = defineProps<{
    currencies: string[];
}>();

const items = computed(() =>
    props.currencies.map((c) => ({ label: formatCurrencyLabel(c), value: c, name: currencyName(c) })),
);
</script>

<template>
    <USelectMenu v-model="code" :items="items" value-key="value" class="w-full">
        <template #item-label="{ item }">
            <span class="inline-flex min-w-0 items-center gap-2">
                <span class="w-10 shrink-0 font-mono text-muted">{{ item.value }}</span>
                <span class="truncate">{{ item.name }}</span>
            </span>
        </template>
    </USelectMenu>
</template>
