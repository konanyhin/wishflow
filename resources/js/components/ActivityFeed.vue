<script setup lang="ts">
import { useTimeAgo } from '@vueuse/core';
import type { ActivityItem } from '@/types';

const props = defineProps<{
    entries: ActivityItem[];
}>();

function iconForAction(action: string): { name: string; classes: string } {
    if (action.includes('purchased')) {
        return { name: 'i-lucide-check-circle-2', classes: 'bg-success/10 text-success' };
    }
    if (action.includes('deleted') || action.includes('removed')) {
        return { name: 'i-lucide-trash-2', classes: 'bg-error/10 text-error' };
    }
    if (action.includes('savings')) {
        return { name: 'i-lucide-piggy-bank', classes: 'bg-primary/10 text-primary' };
    }
    if (action.includes('cashflow')) {
        return { name: 'i-lucide-arrow-left-right', classes: 'bg-info/10 text-info' };
    }
    if (action.includes('group')) {
        return { name: 'i-lucide-folder', classes: 'bg-warning/10 text-warning' };
    }
    return { name: 'i-lucide-sparkles', classes: 'bg-primary/10 text-primary' };
}

function relativeTime(iso: string): string {
    const parsed = new Date(iso);
    if (Number.isNaN(parsed.getTime())) return '';
    return useTimeAgo(parsed).value;
}

function exactTime(iso: string): string {
    const parsed = new Date(iso);
    if (Number.isNaN(parsed.getTime())) return iso;
    return new Intl.DateTimeFormat(undefined, {
        dateStyle: 'medium',
        timeStyle: 'short',
    }).format(parsed);
}
</script>

<template>
    <UEmpty
        v-if="props.entries.length === 0"
        icon="i-lucide-activity"
        title="No activity yet"
        description="Updates made by household members will appear here."
    />

    <ul v-else class="divide-y divide-default max-h-[34rem] overflow-y-auto pr-1">
        <li v-for="entry in props.entries" :key="entry.id" class="py-3.5 first:pt-0 last:pb-0 flex items-start gap-3">
            <div
                class="size-8 rounded-lg flex items-center justify-center shrink-0 mt-0.5"
                :class="iconForAction(entry.action).classes"
            >
                <UIcon :name="iconForAction(entry.action).name" class="size-4" />
            </div>

            <div class="min-w-0 flex-1">
                <p class="text-sm sm:text-base font-medium text-highlighted leading-snug line-clamp-2">
                    {{ entry.summary }}
                </p>
                <div class="mt-1 flex items-center gap-2 text-xs sm:text-sm text-muted">
                    <span class="truncate">{{ entry.user_name }}</span>
                    <span aria-hidden="true">·</span>
                    <UTooltip :text="exactTime(entry.created_at)">
                        <time :datetime="entry.created_at" class="whitespace-nowrap">
                            {{ relativeTime(entry.created_at) }}
                        </time>
                    </UTooltip>
                </div>
            </div>
        </li>
    </ul>
</template>
