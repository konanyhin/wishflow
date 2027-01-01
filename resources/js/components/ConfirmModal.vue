<script setup lang="ts">
const open = defineModel<boolean>('open', { default: false });

const props = withDefaults(
    defineProps<{
        title: string;
        description: string;
        confirmLabel?: string;
        confirmColor?: 'primary' | 'secondary' | 'success' | 'info' | 'warning' | 'error' | 'neutral';
        confirmIcon?: string;
        loading?: boolean;
    }>(),
    {
        confirmLabel: 'Confirm',
        confirmColor: 'error',
        confirmIcon: 'i-lucide-trash-2',
        loading: false,
    },
);

const emit = defineEmits<{
    confirm: [];
}>();
</script>

<template>
    <UModal v-model:open="open" :title="props.title" :description="props.description">
        <template v-if="$slots.default" #body>
            <slot />
        </template>
        <template #footer>
            <UButton variant="ghost" color="neutral" label="Cancel" @click="open = false" />
            <UButton
                :color="props.confirmColor"
                :icon="props.confirmIcon"
                :loading="props.loading"
                :label="props.confirmLabel"
                @click="emit('confirm')"
            />
        </template>
    </UModal>
</template>
