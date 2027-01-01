<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { computed, ref } from 'vue';
import AppLogo from '@/components/AppLogo.vue';
import CreateHouseholdModal from '@/components/CreateHouseholdModal.vue';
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
        },
);

const currentHousehold = computed(() => auth.value.currentHousehold);

const createOpen = ref(false);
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
            label: 'New household',
            icon: 'i-lucide-circle-plus',
            onSelect: () => {
                createOpen.value = true;
            },
        },
        {
            label: 'Manage households',
            icon: 'i-lucide-settings',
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
                :class="props.collapsed ? 'p-1.5' : 'justify-start py-1.5'"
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

    <CreateHouseholdModal v-model:open="createOpen" />
</template>
