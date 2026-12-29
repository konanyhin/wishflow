<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

const props = defineProps<{
    status: number;
    message?: string;
}>();

const titles: Record<number, string> = {
    403: 'Access denied',
    404: 'Page not found',
    500: 'Server error',
    503: 'Service unavailable',
};
</script>

<template>
    <UApp>
        <Head :title="titles[props.status] ?? `Error ${props.status}`" />
        <main class="min-h-screen flex items-center justify-center p-6 bg-default">
            <UCard class="max-w-md w-full text-center">
                <p class="text-sm font-semibold text-primary tabular-nums">{{ props.status }}</p>
                <h1 class="mt-2 text-2xl font-semibold text-highlighted">
                    {{ titles[props.status] ?? 'Something went wrong' }}
                </h1>
                <p v-if="props.message" class="mt-2 text-sm text-muted">
                    {{ props.message }}
                </p>
                <div class="mt-6">
                    <UButton to="/" color="primary" icon="i-lucide-home" label="Back to Wishflow" />
                </div>
            </UCard>
        </main>
    </UApp>
</template>
