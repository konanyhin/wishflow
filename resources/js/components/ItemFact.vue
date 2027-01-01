<script setup lang="ts">
const props = defineProps<{
    label: string;
    icon?: string;
}>();
</script>

<!-- A plain fact beside an item, such as a date or a note. Badges are only for statuses. -->
<template>
    <span class="inline-flex min-w-0 items-center gap-1.5 text-sm text-muted tabular-nums" :title="props.label">
        <UIcon v-if="props.icon" :name="props.icon" class="size-4 shrink-0" />
        <span class="truncate">{{ props.label }}</span>
    </span>
</template>
