<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const props = defineProps<{
    canEmail: boolean;
}>();

const page = usePage();
const status = computed(() => page.flash.status as string | undefined);

const form = useForm({ email: '' });

function submit() {
    form.post('/forgot-password');
}
</script>

<template>
    <AuthLayout
        title="Forgot your password?"
        :subtitle="props.canEmail ? 'We\'ll email you a link to choose a new one' : undefined"
    >
        <template v-if="props.canEmail">
            <UAlert
                v-if="status"
                color="success"
                variant="subtle"
                icon="i-lucide-mail-check"
                role="status"
                :title="status"
                class="mb-5"
            />

            <form class="space-y-4" @submit.prevent="submit">
                <UFormField label="Email" name="email" :error="form.errors.email">
                    <UInput
                        v-model="form.email"
                        type="email"
                        autocomplete="username"
                        placeholder="you@example.com"
                        size="lg"
                        class="w-full"
                        required
                        autofocus
                    />
                </UFormField>

                <UButton type="submit" size="lg" block :loading="form.processing" label="Email me a reset link" />
            </form>
        </template>

        <div v-else class="space-y-3 text-sm text-muted">
            <p>This Wishflow server doesn't send email. Ask the person who runs it to give you a temporary password.</p>
            <p>If that's you, run this on the server with your email address:</p>
            <code class="block rounded-md bg-elevated px-3 py-2 font-mono text-xs text-highlighted break-words">
                docker compose exec app wishflow user:reset-password you@example.com
            </code>
        </div>

        <div class="mt-5 text-center">
            <UButton to="/login" variant="link" color="neutral" size="sm" label="Back to sign in" />
        </div>
    </AuthLayout>
</template>
