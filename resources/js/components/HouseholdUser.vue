<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { avatarSrc } from '@/lib/avatar';
import type { SharedAuth } from '@/types';

const props = withDefaults(
    defineProps<{
        userId: number;
        /** Shown for people who have left the household. */
        name: string;
        /** One line for use next to badges and other small text. */
        compact?: boolean;
        size?: 'md' | 'xl';
    }>(),
    {
        compact: false,
        size: 'md',
    },
);

const page = usePage();
const member = computed(() =>
    ((page.props.auth as SharedAuth | undefined)?.members ?? []).find((m) => m.id === props.userId),
);
</script>

<template>
    <UUser
        :name="member?.name ?? props.name"
        :description="props.compact ? undefined : member?.email"
        :avatar="{ src: member && avatarSrc(member) }"
        :size="props.compact ? 'xs' : props.size"
        :title="member ? `${member.name} (${member.email})` : props.name"
        :ui="props.compact ? { name: 'text-sm font-normal text-muted' } : {}"
        class="min-w-0"
    />
</template>
