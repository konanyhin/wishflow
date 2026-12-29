<script setup lang="ts">
import type { TabsItem } from '@nuxt/ui';
import { computed } from 'vue';

const props = withDefaults(
    defineProps<{
        modelValue: string;
        items: { label: string; value: string; icon?: string }[];
        size?: 'sm' | 'md';
    }>(),
    {
        size: 'md',
    },
);

const emit = defineEmits<{
    'update:modelValue': [value: string];
}>();

const tabItems = computed<TabsItem[]>(() =>
    props.items.map((item) => ({
        label: item.label,
        value: item.value,
        icon: item.icon,
    })),
);

const activeValue = computed({
    get: () => props.modelValue,
    set: (val: string | number) => emit('update:modelValue', String(val)),
});
</script>

<template>
    <UTabs
        v-model="activeValue"
        :items="tabItems"
        :content="false"
        :size="props.size"
        color="primary"
        variant="pill"
        :ui="{
            root: 'gap-0',
            list: 'bg-elevated border border-default p-1 rounded-lg',
            trigger: 'px-3 font-medium',
        }"
    />
</template>
