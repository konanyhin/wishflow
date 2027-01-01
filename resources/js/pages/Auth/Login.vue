<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import type { DemoConfig } from '@/types';

const props = defineProps<{
    isFirstRun: boolean;
}>();

const page = usePage();
const demo = computed(() => (page.props.demo as DemoConfig | undefined) ?? null);

const status = computed(() => page.flash.status as string | undefined);

const form = useForm({
    email: demo.value?.enabled ? (demo.value.email ?? '') : '',
    password: demo.value?.enabled ? (demo.value.password ?? '') : '',
    remember: true,
});

function submit() {
    form.post('/login', {
        onFinish: () => {
            if (!demo.value?.enabled) {
                form.reset('password');
            }
        },
    });
}
</script>

<template>
    <AuthLayout title="Sign In to Wishflow" subtitle="Household financial planning & wishlist budgeting">
        <UAlert
            v-if="demo?.enabled"
            color="info"
            variant="subtle"
            icon="i-lucide-flask-conical"
            title="Live Demo"
            :description="`Explore Wishflow with the pre-filled demo account. Demo data resets automatically every ${demo.resetHours ?? 2} hours.`"
        />

        <UAlert
            v-else-if="props.isFirstRun"
            variant="subtle"
            icon="i-lucide-sparkles"
            title="First-time setup"
            description="No accounts exist yet. Create the first admin account and household to get started."
        />

        <UAlert
            v-if="status"
            color="success"
            variant="subtle"
            icon="i-lucide-circle-check"
            role="status"
            :title="status"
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

            <div class="flex items-center justify-between gap-3">
                <UCheckbox v-model="form.remember" label="Keep me signed in" />
                <ULink v-if="!demo?.enabled" to="/forgot-password" class="text-sm font-medium text-primary">
                    Forgot password?
                </ULink>
            </div>

            <UButton type="submit" block :loading="form.processing" label="Sign In" />
        </form>

        <template #footer>
            <template v-if="props.isFirstRun">
                New here?
                <ULink to="/register" class="font-medium text-primary">Create the first household</ULink>
            </template>
            <span v-else class="text-center">Have an invite link from a household owner? Open it to join.</span>
        </template>
    </AuthLayout>
</template>
