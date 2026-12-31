<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import AppLogo from '@/components/AppLogo.vue';

const props = defineProps<{
    title: string;
    subtitle?: string;
}>();
</script>

<template>
    <UApp>
        <Head :title="props.title" />
        <main class="min-h-screen flex items-center justify-center p-4 bg-elevated/40">
            <div class="w-full max-w-md space-y-6">
                <div class="text-center space-y-2">
                    <div class="flex justify-center">
                        <Link
                            href="/"
                            aria-label="Back to Wishflow home"
                            class="inline-flex rounded-xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary"
                        >
                            <AppLogo size="lg" />
                        </Link>
                    </div>
                    <h1 class="text-2xl font-semibold tracking-tight">{{ props.title }}</h1>
                    <p v-if="props.subtitle" class="text-sm text-muted">{{ props.subtitle }}</p>
                </div>

                <UCard>
                    <slot />
                </UCard>
            </div>
        </main>
    </UApp>
</template>
