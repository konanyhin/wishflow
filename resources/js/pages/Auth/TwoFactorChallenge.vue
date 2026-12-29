<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import AuthLayout from '@/layouts/AuthLayout.vue';

const form = useForm({
    code: '',
});

function submit() {
    form.post('/two-factor-challenge', {
        onFinish: () => form.reset('code'),
    });
}
</script>

<template>
    <AuthLayout title="Two-Factor Verification" subtitle="Enter a 6-digit authenticator code or recovery code">
        <form class="space-y-4" @submit.prevent="submit">
            <UFormField label="Authentication Code" name="code" :error="form.errors.code">
                <UInput
                    v-model="form.code"
                    type="text"
                    inputmode="numeric"
                    autocomplete="one-time-code"
                    placeholder="000000"
                    class="w-full"
                    required
                    autofocus
                />
            </UFormField>

            <UButton type="submit" color="primary" block :loading="form.processing">
                Verify
            </UButton>
        </form>
    </AuthLayout>
</template>
