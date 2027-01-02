<script setup lang="ts">
import type { TargetStatus } from '@/lib/timeline';

const props = defineProps<{
    status: TargetStatus;
}>();

const badges = {
    funded: { color: 'success', icon: 'i-lucide-check', label: 'Funded' },
    on_track: { color: 'success', icon: 'i-lucide-calendar-check', label: 'On track' },
    late: { color: 'warning', icon: 'i-lucide-triangle-alert', label: 'Late' },
    no_surplus: { color: 'warning', icon: 'i-lucide-triangle-alert', label: 'No surplus' },
    past: { color: 'warning', icon: 'i-lucide-calendar-x', label: 'Date passed' },
} as const;
</script>

<template>
    <UBadge v-bind="badges[props.status]" class="shrink-0" />
</template>
