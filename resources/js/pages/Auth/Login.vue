<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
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
    <AuthLayout title="Sign in to Wishflow" subtitle="Household financial planning & waterfall wishlist">
        <UAlert
            v-if="props.isFirstRun"
            color="primary"
            variant="subtle"
            icon="i-lucide-sparkles"
            title="First-time setup"
            description="No accounts exist yet. Create the first admin account and household to get started."
            class="mb-4"
        />

        <form class="space-y-4" @submit.prevent="submit">
            <UFormField label="Email" name="email" :error="form.errors.email">
                <UInput
                    v-model="form.email"
                    type="email"
                    placeholder="you@example.com"
                    class="w-full"
                    required
                    autofocus
                />
            </UFormField>

            <UFormField label="Password" name="password" :error="form.errors.password">
                <UInput v-model="form.password" type="password" placeholder="••••••••" class="w-full" required />
            </UFormField>

            <UCheckbox v-model="form.remember" label="Keep me signed in" />

            <UButton type="submit" color="primary" block :loading="form.processing"> Sign in </UButton>
        </form>

        <div v-if="props.isFirstRun" class="mt-4 pt-4 border-t border-default text-center">
            <UButton as-child variant="soft" color="primary" block>
                <Link href="/register">Create first household account</Link>
            </UButton>
        </div>
        <p v-else class="mt-4 text-center text-xs text-muted">
            Have an invite link from a household owner? Open it to register.
        </p>
    </AuthLayout>
</template>
