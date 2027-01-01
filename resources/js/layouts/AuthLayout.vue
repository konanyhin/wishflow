<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import AppLogo from '@/components/AppLogo.vue';

const props = defineProps<{
    title: string;
    subtitle: string;
}>();
</script>

<!-- One centered card: sign-in, registration, recovery, and error pages. -->
<template>
    <UApp>
        <Head :title="props.title" />
        <main class="flex min-h-svh items-center justify-center bg-elevated/40 p-4">
            <div class="w-full max-w-md space-y-6">
                <div class="text-center">
                    <Link
                        href="/"
                        aria-label="Back to Wishflow home"
                        class="inline-flex rounded-lg outline-primary/25 focus-visible:outline-3"
                    >
                        <AppLogo size="lg" />
                    </Link>
                    <h1 class="mt-4 text-2xl font-semibold tracking-tight text-highlighted">{{ props.title }}</h1>
                    <p class="mt-1 text-sm text-pretty text-muted wrap-anywhere">{{ props.subtitle }}</p>
                </div>

                <UCard :ui="{ body: 'space-y-4', footer: 'justify-center gap-1 text-sm text-muted' }">
                    <slot />
                    <template v-if="$slots.footer" #footer>
                        <slot name="footer" />
                    </template>
                </UCard>
            </div>
        </main>
    </UApp>
</template>
