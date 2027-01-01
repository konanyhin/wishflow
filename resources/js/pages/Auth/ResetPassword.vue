<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import AuthLayout from '@/layouts/AuthLayout.vue';

const props = defineProps<{
    email: string | null;
}>();

const page = usePage();

const form = useForm({
    password: '',
    password_confirmation: '',
});

function submit() {
    form.post(page.url, {
        onFinish: () => form.reset('password', 'password_confirmation'),
    });
}
</script>

<template>
    <AuthLayout v-if="props.email" title="Choose a new password" subtitle="You'll be signed out on all your devices">
        <form class="space-y-4" @submit.prevent="submit">
            <UFormField label="Email" name="email">
                <UInput
                    :model-value="props.email"
                    type="email"
                    autocomplete="username"
                    size="lg"
                    class="w-full"
                    readonly
                />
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
        subtitle="Reset links work once, for 24 hours. Ask the person who runs this server for a new one."
    >
        <UButton to="/login" size="lg" block label="Back to sign in" />
    </AuthLayout>
</template>
