<script setup lang="ts">
import { useTimeAgo } from '@vueuse/core';
import { computed, ref } from 'vue';
import type { ActivityItem } from '@/types';

const props = withDefaults(
    defineProps<{
        entries: ActivityItem[];
        limit?: number;
    }>(),
    {
        limit: 5,
    },
);

const expanded = ref(false);
const visibleEntries = computed(() => (expanded.value ? props.entries : props.entries.slice(0, props.limit)));
const hiddenCount = computed(() => Math.max(0, props.entries.length - props.limit));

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
        variant="naked"
        icon="i-lucide-activity"
        title="No activity yet"
        description="Updates made by household members will appear here."
    />

    <div v-else>
        <ul class="divide-y divide-default">
            <li
                v-for="entry in visibleEntries"
                :key="entry.id"
                class="py-3.5 first:pt-0 last:pb-0 flex items-start gap-3"
            >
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

        <div v-if="hiddenCount > 0" class="pt-3 mt-3 border-t border-default flex justify-center">
            <UButton
                variant="ghost"
                color="neutral"
                size="sm"
                :trailing-icon="expanded ? 'i-lucide-chevron-up' : 'i-lucide-chevron-down'"
                :label="expanded ? 'Show less' : `Show ${hiddenCount} more`"
                @click="expanded = !expanded"
            />
        </div>
    </div>
</template>
