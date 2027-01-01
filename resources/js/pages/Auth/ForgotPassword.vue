<script setup lang="ts">
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Forgot your password?">
        <div class="space-y-3 text-sm text-muted">
            <p>Ask your household owner for a reset link. They can create one in Settings, next to your name.</p>
            <p>
                If you're the owner, the person who runs this Wishflow server can run this with your email address and
                send you the link it prints:
            </p>
            <code class="block rounded-md bg-elevated px-3 py-2 font-mono text-xs text-highlighted break-words">
                docker compose exec app wishflow user:reset-link you@example.com
            </code>
        </div>

        <div class="mt-5 text-center">
            <UButton to="/login" variant="link" color="neutral" size="sm" label="Back to sign in" />
        </div>
    </AuthLayout>
</template>
