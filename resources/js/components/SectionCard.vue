<script setup lang="ts">
const props = defineProps<{
    title: string;
    description?: string;
}>();
</script>

<!-- UCard with the one thing its header lacks: an actions slot beside the title. -->
<template>
    <UCard>
        <template #header>
            <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-3">
                <div class="min-w-0 flex-1 basis-56">
                    <h2 class="text-lg font-semibold text-highlighted">{{ props.title }}</h2>
                    <p v-if="props.description" class="mt-1 text-sm text-muted">{{ props.description }}</p>
                </div>
                <div v-if="$slots.actions" class="flex shrink-0 items-center gap-2">
                    <slot name="actions" />
                </div>
            </div>
        </template>

        <slot />

        <template v-if="$slots.footer" #footer>
            <slot name="footer" />
        </template>
    </UCard>
</template>
