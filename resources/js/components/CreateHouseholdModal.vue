<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { computed, useId, watch } from 'vue';
import CurrencySelect from '@/components/CurrencySelect.vue';
import { CURRENCIES } from '@/lib/money';
import type { SharedAuth } from '@/types';

const open = defineModel<boolean>('open', { default: false });

const page = usePage();
const formId = useId();
const currencies = computed(() => {
    const available = (page.props.auth as SharedAuth | undefined)?.availableCurrencies;
    return available?.length ? available : CURRENCIES;
});

const form = useForm({
    name: '',
    base_currency: 'USD',
});

watch(open, (isOpen) => {
    if (!isOpen) return;
    form.reset();
    form.clearErrors();
});

function submit() {
    form.post('/settings/households', {
        onSuccess: () => {
            open.value = false;
        },
    });
}
</script>

<template>
    <UModal
        v-model:open="open"
        title="New Household"
        description="Each household has its own wishlist, cash flow, savings, and members."
    >
        <template #body>
            <form :id="formId" class="space-y-4" @submit.prevent="submit">
                <UFormField label="Household Name" name="name" :error="form.errors.name">
                    <UInput v-model="form.name" placeholder="e.g. Vacation Fund, Studio" class="w-full" required />
                </UFormField>
                <UFormField label="Base Currency" name="base_currency" :error="form.errors.base_currency">
                    <CurrencySelect v-model="form.base_currency" :currencies="currencies" />
                </UFormField>
            </form>
        </template>
        <template #footer>
            <UButton variant="ghost" color="neutral" label="Cancel" @click="open = false" />
            <UButton type="submit" :form="formId" :loading="form.processing" label="Create" />
        </template>
    </UModal>
</template>
