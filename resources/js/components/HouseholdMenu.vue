<script setup lang="ts">
import { router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
import AppLogo from '@/components/AppLogo.vue';
import { CURRENCIES, currencyName, formatCurrencyLabel } from '@/lib/money';
import type { SharedAuth } from '@/types';

const props = defineProps<{
    collapsed?: boolean;
}>();

const page = usePage();

const auth = computed(
    () =>
        (page.props.auth as SharedAuth | undefined) ?? {
            user: null,
            currentHousehold: null,
            households: [],
            members: [],
            currencies: CURRENCIES,
            availableCurrencies: CURRENCIES,
        },
);

const currentHousehold = computed(() => auth.value.currentHousehold);

const createOpen = ref(false);
const createForm = useForm({
    name: '',
    base_currency: 'USD',
});

const currencyOptions = computed(() =>
    (auth.value.availableCurrencies?.length ? auth.value.availableCurrencies : CURRENCIES).map((c) => ({
        label: formatCurrencyLabel(c),
        value: c,
        name: currencyName(c),
    })),
);

const openCreateModal = () => {
    createForm.reset();
    createForm.clearErrors();
    createOpen.value = true;
};

const submitCreate = () => {
    createForm.post('/settings/households', {
        onSuccess: () => {
            createForm.reset();
            createOpen.value = false;
        },
    });
};

const items = computed<DropdownMenuItem[][]>(() => [
    auth.value.households.map((household) => ({
        label: household.name,
        icon: 'i-lucide-home',
        type: 'checkbox' as const,
        checked: household.id === currentHousehold.value?.id,
        onSelect() {
            if (household.id !== currentHousehold.value?.id) {
                router.post('/settings/households/switch', { household_id: household.id });
            }
        },
    })),
    [
        {
            label: 'Create household',
            icon: 'i-lucide-circle-plus',
            onSelect: openCreateModal,
        },
        {
            label: 'Manage households',
            icon: 'i-lucide-cog',
            to: '/settings',
        },
    ],
]);
</script>

<template>
    <UDropdownMenu
        :items="items"
        :content="{ align: 'center', collisionPadding: 12 }"
        :ui="{ content: props.collapsed ? 'w-52' : 'w-(--reka-dropdown-menu-trigger-width)' }"
    >
        <UTooltip
            :disabled="!props.collapsed"
            :text="currentHousehold?.name ?? 'Switch household'"
            :delay-duration="0"
            :content="{ side: 'right' }"
        >
            <UButton
                color="neutral"
                variant="ghost"
                block
                :square="props.collapsed"
                :trailing-icon="props.collapsed ? undefined : 'i-lucide-chevrons-up-down'"
                class="data-[state=open]:bg-elevated"
                :class="[!props.collapsed && 'py-2 justify-start']"
                :ui="{ trailingIcon: 'text-dimmed ms-auto' }"
                :aria-label="
                    props.collapsed ? `Switch household (${currentHousehold?.name ?? 'Household'})` : undefined
                "
            >
                <template #leading>
                    <AppLogo size="sm" />
                </template>
                <template v-if="!props.collapsed">
                    <span class="truncate font-semibold text-highlighted">
                        {{ currentHousehold?.name ?? 'Household' }}
                    </span>
                </template>
            </UButton>
        </UTooltip>
    </UDropdownMenu>

    <UModal v-model:open="createOpen" title="Create Household">
        <template #body>
            <form id="create-household-sidebar-form" class="space-y-4" @submit.prevent="submitCreate">
                <UFormField label="Household Name" name="name" :error="createForm.errors.name">
                    <UInput
                        v-model="createForm.name"
                        size="md"
                        placeholder="e.g. Vacation Fund, Studio"
                        class="w-full"
                        required
                    />
                </UFormField>

                <UFormField label="Base Currency" name="base_currency" :error="createForm.errors.base_currency">
                    <USelectMenu
                        v-model="createForm.base_currency"
                        :items="currencyOptions"
                        value-key="value"
                        size="md"
                        class="w-full"
                    >
                        <template #item-label="{ item }">
                            <span class="inline-flex items-center gap-2.5 min-w-0">
                                <span
                                    class="font-mono font-semibold text-xs text-highlighted bg-elevated ring-1 ring-inset ring-default rounded px-1.5 py-0.5 w-11 text-center shrink-0"
                                >
                                    {{ item.value }}
                                </span>
                                <span class="truncate">{{ item.name }}</span>
                            </span>
                        </template>
                    </USelectMenu>
                </UFormField>
            </form>
        </template>
        <template #footer>
            <div class="flex justify-end gap-2 w-full">
                <UButton variant="ghost" color="neutral" size="md" label="Cancel" @click="createOpen = false" />
                <UButton
                    type="submit"
                    form="create-household-sidebar-form"
                    color="primary"
                    size="md"
                    :loading="createForm.processing"
                    label="Create"
                />
            </div>
        </template>
    </UModal>
</template>
