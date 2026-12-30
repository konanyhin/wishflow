<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(
    defineProps<{
        label: string;
        value: string;
        subtitle?: string;
        icon: string;
        tone?: 'primary' | 'success' | 'warning' | 'error' | 'neutral';
        valueClass?: string;
    }>(),
    {
        tone: 'neutral',
        subtitle: undefined,
        valueClass: undefined,
    },
);

const iconWrapperClass = computed(() => {
    switch (props.tone) {
        case 'primary':
            return 'bg-primary/10 text-primary';
        case 'success':
            return 'bg-success/10 text-success';
        case 'warning':
            return 'bg-warning/10 text-warning';
        case 'error':
            return 'bg-error/10 text-error';
        default:
            return 'bg-elevated text-muted';
    }
});
</script>

<template>
    <UCard class="h-full">
        <div class="flex flex-col h-full">
            <div class="flex items-center justify-between gap-2">
                <p class="text-sm font-medium text-muted truncate">{{ props.label }}</p>
                <div
                    class="size-8 sm:size-9 rounded-lg flex items-center justify-center shrink-0"
                    :class="iconWrapperClass"
                >
                    <UIcon :name="props.icon" class="size-4 sm:size-4.5" />
                </div>
            </div>
            <p
                class="mt-2 text-xl sm:text-2xl font-semibold tracking-tight tabular-nums leading-tight"
                :class="props.valueClass ?? 'text-highlighted'"
            >
                {{ props.value }}
            </p>
            <p v-if="props.subtitle" class="mt-1.5 text-xs sm:text-sm text-muted leading-snug">
                {{ props.subtitle }}
            </p>
        </div>
    </UCard>
</template>
