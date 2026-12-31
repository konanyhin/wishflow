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
    <UModal v-model:open="open" :title="props.title">
        <template #body>
            <p class="text-sm text-default leading-relaxed">
                {{ props.description }}
            </p>
        </template>
        <template #footer>
            <div class="flex justify-end gap-2 w-full">
                <UButton variant="ghost" color="neutral" size="md" label="Cancel" @click="open = false" />
                <UButton
                    :color="props.confirmColor"
                    size="md"
                    :icon="props.confirmIcon"
                    :loading="props.loading"
                    :label="props.confirmLabel"
                    @click="emit('confirm')"
                />
            </div>
        </template>
    </UModal>
</template>
