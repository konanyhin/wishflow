<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import AuthLayout from '@/layouts/AuthLayout.vue';

const props = defineProps<{
    isFirstRun: boolean;
}>();

const form = useForm({
    email: '',
    password: '',
    remember: true,
});

function submit() {
    form.post('/login', {
        onFinish: () => form.reset('password'),
    });
}
</script>

<template>
    <AuthLayout title="Sign in to Wishflow" subtitle="Household financial planning & wishlist budgeting">
        <UAlert
            v-if="props.isFirstRun"
            color="primary"
            variant="subtle"
            icon="i-lucide-sparkles"
            title="First-time setup"
            description="No accounts exist yet. Create the first admin account and household to get started."
            class="mb-5"
        />

        <form class="space-y-4" @submit.prevent="submit">
            <UFormField label="Email" name="email" :error="form.errors.email">
                <UInput
                    v-model="form.email"
                    type="email"
                    placeholder="you@example.com"
                    size="lg"
                    class="w-full"
                    required
                    autofocus
                />
            </UFormField>

            <UFormField label="Password" name="password" :error="form.errors.password">
                <UInput
                    v-model="form.password"
                    type="password"
                    placeholder="••••••••"
                    size="lg"
                    class="w-full"
                    required
                />
            </UFormField>

            <UCheckbox v-model="form.remember" label="Keep me signed in" />

            <UButton type="submit" color="primary" size="lg" block :loading="form.processing" label="Sign in" />
        </form>

        <div v-if="props.isFirstRun" class="mt-5 pt-5 border-t border-default">
            <UButton
                to="/register"
                variant="soft"
                color="primary"
                size="lg"
                block
                label="Create first household account"
            />
        </div>
        <p v-else class="mt-5 text-center text-sm text-muted">
            Have an invite link from a household owner? Open it to join.
        </p>
    </AuthLayout>
</template>
