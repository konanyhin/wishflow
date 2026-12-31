<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed } from 'vue';
import AppLogo from '@/components/AppLogo.vue';

const props = defineProps<{
    status?: number;
    message?: string;
}>();

const statusCode = computed(() => props.status ?? 404);

const titles: Record<number, string> = {
    403: 'Access denied',
    404: 'Page not found',
    500: 'Server error',
    503: 'Service unavailable',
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
    <UApp>
        <Head :title="pageTitle" />
        <main class="min-h-screen flex items-center justify-center p-6 bg-elevated/40">
            <UCard class="max-w-md w-full text-center">
                <div class="flex justify-center mb-4">
                    <AppLogo size="lg" />
                </div>
                <UBadge size="md" color="primary" variant="subtle" class="tabular-nums font-semibold">
                    {{ statusCode }}
                </UBadge>
                <h1 class="mt-3 text-2xl font-semibold text-highlighted tracking-tight">
                    {{ pageTitle }}
                </h1>
                <p class="mt-2 text-sm sm:text-base text-muted leading-relaxed">
                    {{ pageDescription }}
                </p>
                <div class="mt-6">
                    <UButton to="/" size="md" color="primary" icon="i-lucide-home" label="Back to Wishflow" />
                </div>
            </UCard>
        </main>
    </UApp>
</template>
