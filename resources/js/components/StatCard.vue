<script setup lang="ts">
import { wrappable } from '@/lib/money';
const props = withDefaults(
    defineProps<{
        label: string;
        value: string;
        subtitle: string;
        icon: string;
        tone?: 'primary' | 'success' | 'warning' | 'error' | 'neutral';
        /** Colors the value itself, for numbers whose sign matters. */
        highlight?: boolean;
    }>(),
    {
        tone: 'neutral',
        highlight: false,
    },
);

const valueClasses = {
    primary: 'text-primary',
    success: 'text-success',
    warning: 'text-warning',
    error: 'text-error',
    neutral: 'text-highlighted',
};
</script>

<template>
    <UCard :ui="{ body: '@container' }">
        <div class="flex items-center justify-between gap-2">
            <p class="truncate text-sm font-medium text-muted">{{ props.label }}</p>
            <UAvatar :icon="props.icon" :color="props.tone" size="lg" class="rounded-lg" />
        </div>
        <!-- The value follows the card width, and a long amount may only break after its currency code. -->
        <p
            class="mt-2 text-lg/8 font-semibold tracking-tight tabular-nums @[14rem]:text-xl/8 @3xs:text-2xl/8"
            :class="props.highlight ? valueClasses[props.tone] : 'text-highlighted'"
        >
            {{ wrappable(props.value) }}
        </p>
        <p class="mt-1 text-sm text-muted">{{ props.subtitle }}</p>
    </UCard>
</template>
