<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import CodeInput from '@/components/CodeInput.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const useRecoveryCode = ref(false);
const authCode = ref('');
const recoveryCode = ref('');

const form = useForm({
    code: '',
});

const canSubmit = computed(() =>
    useRecoveryCode.value ? recoveryCode.value.trim().length > 0 : authCode.value.length === 6,
);

function toggleMode() {
    useRecoveryCode.value = !useRecoveryCode.value;
    authCode.value = '';
    recoveryCode.value = '';
    form.clearErrors();
}

function submit() {
    if (!canSubmit.value || form.processing) return;
    form.code = useRecoveryCode.value ? recoveryCode.value.trim() : authCode.value;
    form.post('/two-factor-challenge', {
        onFinish: () => {
            form.reset('code');
            authCode.value = '';
            recoveryCode.value = '';
        },
    });
}

watch(authCode, (code) => {
    if (code.length === 6) submit();
});
</script>

<template>
    <AuthLayout
        title="Two-Factor Verification"
        :subtitle="
            useRecoveryCode
                ? 'Enter one of your emergency recovery codes'
                : 'Enter the 6-digit code from your authenticator app'
        "
    >
        <form class="space-y-4" @submit.prevent="submit">
            <UFormField v-if="!useRecoveryCode" label="Authentication Code" name="code" :error="form.errors.code">
                <div class="flex justify-center">
                    <CodeInput v-model="authCode" :invalid="!!form.errors.code" />
                </div>
            </UFormField>

            <UFormField v-else label="Recovery Code" name="code" :error="form.errors.code">
                <UInput
                    v-model="recoveryCode"
                    type="text"
                    autocomplete="off"
                    placeholder="Enter recovery code"
                    class="w-full font-mono"
                    required
                    autofocus
                />
            </UFormField>

            <UButton type="submit" block :loading="form.processing" :disabled="!canSubmit"> Verify </UButton>
        </form>

        <template #footer>
            <UButton
                variant="link"
                class="p-0"
                :label="useRecoveryCode ? 'Use an authenticator code instead' : 'Use a recovery code instead'"
                @click="toggleMode"
            />
        </template>
    </AuthLayout>
</template>
