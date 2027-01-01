<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import AuthLayout from '@/layouts/AuthLayout.vue';

const props = defineProps<{
    token: string;
    email: string;
    isValid: boolean;
}>();

const form = useForm({
    token: props.token,
    email: props.email,
    password: '',
    password_confirmation: '',
});

function submit() {
    form.post('/reset-password', {
        onFinish: () => form.reset('password', 'password_confirmation'),
    });
}
</script>

<template>
    <AuthLayout v-if="props.isValid" title="Choose a new password" subtitle="You'll be signed out on all your devices">
        <form class="space-y-4" @submit.prevent="submit">
            <UFormField label="Email" name="email" :error="form.errors.email">
                <UInput v-model="form.email" type="email" autocomplete="username" size="lg" class="w-full" readonly />
            </UFormField>

            <UFormField label="New password" name="password" hint="At least 8 characters" :error="form.errors.password">
                <UInput
                    v-model="form.password"
                    type="password"
                    autocomplete="new-password"
                    minlength="8"
                    size="lg"
                    class="w-full"
                    required
                    autofocus
                />
            </UFormField>

            <UFormField
                label="Repeat new password"
                name="password_confirmation"
                :error="form.errors.password_confirmation"
            >
                <UInput
                    v-model="form.password_confirmation"
                    type="password"
                    autocomplete="new-password"
                    size="lg"
                    class="w-full"
                    required
                />
            </UFormField>

            <UButton type="submit" size="lg" block :loading="form.processing" label="Change password" />
        </form>
    </AuthLayout>

    <AuthLayout
        v-else
        title="This link no longer works"
        subtitle="Reset links work once and expire after an hour. Only the newest one works."
    >
        <UButton to="/forgot-password" size="lg" block label="Get a new link" />
    </AuthLayout>
</template>
