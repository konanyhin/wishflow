<script setup lang="ts">
import { formatTimeAgoIntl } from '@vueuse/core';
import { computed, ref } from 'vue';
import HouseholdUser from '@/components/HouseholdUser.vue';
import ShowMoreButton from '@/components/ShowMoreButton.vue';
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

type ActionIcon = { icon: string; color: 'primary' | 'success' | 'info' | 'warning' | 'error' };

function iconForAction(action: string): ActionIcon {
    if (action.includes('purchased')) {
        return { icon: 'i-lucide-circle-check', color: 'success' };
    }
    if (action === 'item.archived') {
        return { icon: 'i-lucide-archive', color: 'info' };
    }
    if (action.includes('deleted') || action.includes('removed')) {
        return { icon: 'i-lucide-trash-2', color: 'error' };
    }
    if (action === 'member.left') {
        return { icon: 'i-lucide-log-out', color: 'warning' };
    }
    if (action === 'household.owner_changed') {
        return { icon: 'i-lucide-crown', color: 'info' };
    }
    if (action.includes('savings')) {
        return { icon: 'i-lucide-piggy-bank', color: 'primary' };
    }
    if (action.includes('cashflow')) {
        return { icon: 'i-lucide-arrow-left-right', color: 'info' };
    }
    if (action.includes('group')) {
        return { icon: 'i-lucide-folder', color: 'warning' };
    }
    return { icon: 'i-lucide-sparkles', color: 'primary' };
}

function relativeTime(iso: string): string {
    const parsed = new Date(iso);
    if (Number.isNaN(parsed.getTime())) return '';
    return formatTimeAgoIntl(parsed, {
        locale: 'en-US',
        relativeTimeFormatOptions: { style: 'narrow', numeric: 'auto' },
    });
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
                class="flex items-start gap-3 py-4 first:pt-0 last:pb-0"
            >
                <UAvatar v-bind="iconForAction(entry.action)" size="lg" class="rounded-lg" />

                <div class="min-w-0 flex-1">
                    <p class="line-clamp-2 text-base font-medium text-highlighted wrap-anywhere">
                        {{ entry.summary }}
                    </p>
                    <div class="mt-1 flex items-center gap-2 text-sm text-muted">
                        <HouseholdUser :user-id="entry.user_id" :name="entry.user_name" compact />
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

        <ShowMoreButton v-model="expanded" :hidden-count="hiddenCount" />
    </div>
</template>
