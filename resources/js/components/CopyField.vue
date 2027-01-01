<script setup lang="ts">
import { useClipboard } from '@vueuse/core';

const props = defineProps<{
    value: string;
    label: string;
}>();

const { copy, copied } = useClipboard();
</script>

<template>
    <UFieldGroup class="w-full">
        <UInput :model-value="props.value" :aria-label="props.label" readonly class="min-w-0 flex-1 font-mono" />
        <UButton
            color="neutral"
            variant="outline"
            :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
            :label="copied ? 'Copied' : 'Copy'"
            @click="copy(props.value)"
        />
    </UFieldGroup>
</template>
