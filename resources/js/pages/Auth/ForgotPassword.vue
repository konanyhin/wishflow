<script setup lang="ts">
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Forgot Your Password?" subtitle="A reset link gets you back in">
        <div class="space-y-4 text-sm text-default">
            <p>Ask your household owner for a reset link. They can create one in Settings, next to your name.</p>
            <p>
                If you're the owner, the person who runs this Wishflow server can run this with your email address and
                send you the link it prints:
            </p>
            <code class="block rounded-lg bg-elevated p-4 font-mono text-xs text-highlighted wrap-anywhere">
                docker compose exec app wishflow user:reset-link you@example.com
            </code>
        </div>

        <template #footer>
            <ULink to="/login" class="font-medium text-primary">Back to sign in</ULink>
        </template>
    </AuthLayout>
</template>
