<script setup lang="ts">
import { computed, useId } from 'vue';

const props = withDefaults(
    defineProps<{
        size?: 'sm' | 'md' | 'lg';
        showWordmark?: boolean;
    }>(),
    {
        size: 'md',
        showWordmark: false,
    },
);

const uid = useId();

const sizeClass = computed(() => {
    switch (props.size) {
        case 'sm':
            return 'size-6';
        case 'lg':
            return 'size-12';
        default:
            return 'size-8';
    }
});
</script>

<template>
    <span class="inline-flex items-center gap-2.5 shrink-0">
        <svg
            :class="sizeClass"
            viewBox="0 0 64 64"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            role="img"
            aria-label="Wishflow"
            class="shrink-0"
        >
            <defs>
                <linearGradient :id="`${uid}-s1`" x1="11" y1="17" x2="21.5" y2="47" gradientUnits="userSpaceOnUse">
                    <stop offset="0%" stop-color="#059669" />
                    <stop offset="100%" stop-color="#047857" />
                </linearGradient>
                <linearGradient :id="`${uid}-s2`" x1="21.5" y1="47" x2="32" y2="17" gradientUnits="userSpaceOnUse">
                    <stop offset="0%" stop-color="#10b981" />
                    <stop offset="100%" stop-color="#34d399" />
                </linearGradient>
                <linearGradient :id="`${uid}-s3`" x1="32" y1="17" x2="42.5" y2="47" gradientUnits="userSpaceOnUse">
                    <stop offset="0%" stop-color="#059669" />
                    <stop offset="100%" stop-color="#047857" />
                </linearGradient>
                <linearGradient :id="`${uid}-s4`" x1="42.5" y1="47" x2="53" y2="17" gradientUnits="userSpaceOnUse">
                    <stop offset="0%" stop-color="#10b981" />
                    <stop offset="100%" stop-color="#6ee7b7" />
                </linearGradient>
            </defs>
            <line
                x1="11"
                y1="17"
                x2="21.5"
                y2="47"
                :stroke="`url(#${uid}-s1)`"
                stroke-width="10"
                stroke-linecap="round"
            />
            <line
                x1="32"
                y1="17"
                x2="42.5"
                y2="47"
                :stroke="`url(#${uid}-s3)`"
                stroke-width="10"
                stroke-linecap="round"
            />
            <line
                x1="21.5"
                y1="47"
                x2="32"
                y2="17"
                :stroke="`url(#${uid}-s2)`"
                stroke-width="10"
                stroke-linecap="round"
            />
            <line
                x1="42.5"
                y1="47"
                x2="53"
                y2="17"
                :stroke="`url(#${uid}-s4)`"
                stroke-width="10"
                stroke-linecap="round"
            />
        </svg>
        <span v-if="props.showWordmark" class="font-semibold text-sm text-highlighted tracking-tight"> Wishflow </span>
    </span>
</template>
