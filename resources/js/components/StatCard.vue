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
        <div class="flex items-start justify-between gap-3">
            <div class="min-w-0">
                <p class="text-sm font-medium text-muted">{{ props.label }}</p>
                <p
                    class="mt-2 text-2xl sm:text-3xl font-semibold tracking-tight tabular-nums leading-tight"
                    :class="props.valueClass ?? 'text-highlighted'"
                >
                    {{ props.value }}
                </p>
                <p v-if="props.subtitle" class="mt-1.5 text-sm text-muted leading-snug">
                    {{ props.subtitle }}
                </p>
            </div>
            <div class="size-10 rounded-xl flex items-center justify-center shrink-0" :class="iconWrapperClass">
                <UIcon :name="props.icon" class="size-5" />
            </div>
        </div>
    </UCard>
</template>
