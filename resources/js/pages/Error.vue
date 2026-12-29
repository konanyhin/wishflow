<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

const props = defineProps<{
    status: number;
    message?: string;
}>();

const titles: Record<number, string> = {
    403: 'Forbidden',
    404: 'Page not found',
    500: 'Server error',
    503: 'Service unavailable',
};
</script>

<template>
    <UApp>
        <Head :title="titles[props.status] ?? `Error ${props.status}`" />
        <main class="min-h-screen flex items-center justify-center p-6">
            <UCard class="max-w-md w-full text-center">
                <p class="text-sm font-semibold text-primary">{{ props.status }}</p>
                <h1 class="mt-2 text-2xl font-semibold">
                    {{ titles[props.status] ?? 'Something went wrong' }}
                </h1>
                <p v-if="props.message" class="mt-2 text-sm text-muted">
                    {{ props.message }}
                </p>
                <div class="mt-6">
                    <UButton as-child color="primary" icon="i-lucide-home">
                        <Link href="/">Back to Wishflow</Link>
                    </UButton>
                </div>
            </UCard>
        </main>
    </UApp>
</template>
