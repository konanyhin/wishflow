<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import AuthLayout from '@/layouts/AuthLayout.vue';

const props = defineProps<{
    isFirstRun: boolean;
    inviteCode: string | null;
    inviteHouseholdName: string | null;
}>();

const form = useForm({
    name: '',
    email: '',
    password: '',
    household_name: 'Our Household',
    invite_code: props.inviteCode ?? '',
});

function submit() {
    form.post('/register', {
        onFinish: () => form.reset('password'),
    });
}
</script>

<template>
    <AuthLayout
        :title="props.isFirstRun ? 'Set up Wishflow' : 'Join household'"
        :subtitle="
            props.inviteHouseholdName ? `Invited to ${props.inviteHouseholdName}` : 'Self-hosted household budgeting'
        "
    >
        <UAlert
            v-if="!props.isFirstRun && !props.inviteHouseholdName"
            color="warning"
            variant="subtle"
            icon="i-lucide-lock"
            title="Invite-only registration"
            description="Enter a valid household invite code from your household owner to create an account."
            class="mb-4"
        />

        <form class="space-y-4" @submit.prevent="submit">
            <UFormField
                v-if="props.isFirstRun"
                label="Household Name"
                name="household_name"
                :error="form.errors.household_name"
            >
                <UInput v-model="form.household_name" size="lg" placeholder="Our Household" class="w-full" required />
            </UFormField>

            <UFormField v-else label="Invite Code" name="invite_code" :error="form.errors.invite_code">
                <UInput v-model="form.invite_code" size="lg" placeholder="Paste invite code" class="w-full" required />
            </UFormField>

            <UFormField label="Your Name" name="name" :error="form.errors.name">
                <UInput v-model="form.name" size="lg" placeholder="Alex" class="w-full" required />
            </UFormField>

            <UFormField label="Email" name="email" :error="form.errors.email">
                <UInput
                    v-model="form.email"
                    type="email"
                    size="lg"
                    placeholder="you@example.com"
                    class="w-full"
                    required
                />
            </UFormField>

            <UFormField label="Password" name="password" :error="form.errors.password">
                <UInput
                    v-model="form.password"
                    type="password"
                    size="lg"
                    placeholder="At least 8 characters"
                    class="w-full"
                    required
                />
            </UFormField>

            <UButton type="submit" color="primary" size="lg" block :loading="form.processing">
                {{ props.isFirstRun ? 'Create household & sign in' : 'Join household' }}
            </UButton>
        </form>

        <div class="mt-5 text-center text-sm text-muted">
            Already have an account?
            <Link href="/login" class="text-primary font-medium hover:underline inline-block py-1 px-1">Sign in</Link>
        </div>
    </AuthLayout>
</template>
