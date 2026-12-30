<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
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
                        <AppLogo size="lg" />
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
