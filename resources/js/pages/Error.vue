<script setup lang="ts">
import { computed } from 'vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const props = defineProps<{
    status?: number;
    message?: string;
}>();

const statusCode = computed(() => props.status ?? 404);

const titles: Record<number, string> = {
    403: 'Access Denied',
    404: 'Page Not Found',
    500: 'Server Error',
    503: 'Service Unavailable',
};

const descriptions: Record<number, string> = {
    403: 'You do not have permission to view this page.',
    404: 'The page you are looking for does not exist or has been moved.',
    500: 'An unexpected error occurred. Please try again in a moment.',
    503: 'Wishflow is temporarily unavailable for maintenance.',
};

const pageTitle = computed(() => titles[statusCode.value] ?? `Error ${statusCode.value}`);
const pageDescription = computed(
    () => props.message || descriptions[statusCode.value] || 'Something unexpected happened.',
);
</script>

<template>
    <AuthLayout :title="pageTitle" :subtitle="pageDescription">
        <UButton to="/" block icon="i-lucide-home" label="Back to Wishflow" />
        <template #footer>
            <span class="tabular-nums">Error {{ statusCode }}</span>
        </template>
    </AuthLayout>
</template>
