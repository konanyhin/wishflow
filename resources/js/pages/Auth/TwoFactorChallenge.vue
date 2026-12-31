<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const useRecoveryCode = ref(false);
const pinDigits = ref<(number | undefined)[]>([]);
const recoveryCode = ref('');

const form = useForm({
    code: '',
});

const joinedPin = computed(() =>
    pinDigits.value
        .filter((d): d is number => d !== undefined && d !== null)
        .map(String)
        .join(''),
);

const canSubmit = computed(() =>
    useRecoveryCode.value ? recoveryCode.value.trim().length > 0 : joinedPin.value.length === 6,
);

function toggleMode() {
    useRecoveryCode.value = !useRecoveryCode.value;
    pinDigits.value = [];
    recoveryCode.value = '';
    form.clearErrors();
}

function submit() {
    if (!canSubmit.value || form.processing) return;
    form.code = useRecoveryCode.value ? recoveryCode.value.trim() : joinedPin.value;
    form.post('/two-factor-challenge', {
        onFinish: () => {
            form.reset('code');
            pinDigits.value = [];
            recoveryCode.value = '';
        },
    });
}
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
        <form class="space-y-5" @submit.prevent="submit">
            <UFormField v-if="!useRecoveryCode" label="Authentication Code" name="code" :error="form.errors.code">
                <div class="flex justify-center pt-1">
                    <UPinInput
                        v-model="pinDigits"
                        type="number"
                        :length="6"
                        :separator="3"
                        otp
                        size="lg"
                        placeholder="○"
                        autofocus
                        @complete="submit"
                    />
                </div>
            </UFormField>

            <UFormField v-else label="Recovery Code" name="code" :error="form.errors.code">
                <UInput
                    v-model="recoveryCode"
                    type="text"
                    size="lg"
                    autocomplete="off"
                    placeholder="Enter recovery code"
                    class="w-full font-mono"
                    required
                    autofocus
                />
            </UFormField>

            <UButton type="submit" color="primary" size="lg" block :loading="form.processing" :disabled="!canSubmit">
                Verify
            </UButton>

            <div class="text-center">
                <UButton
                    type="button"
                    variant="link"
                    color="neutral"
                    size="sm"
                    :label="useRecoveryCode ? 'Use an authenticator code instead' : 'Use a recovery code instead'"
                    @click="toggleMode"
                />
            </div>
        </form>
    </AuthLayout>
</template>
