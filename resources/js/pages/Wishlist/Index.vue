<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { SavingsAccount, SharedAuth, WishlistGroup, WishlistItem } from '@/types';

const props = defineProps<{
    groups: WishlistGroup[];
    items: WishlistItem[];
    savings: SavingsAccount[];
}>();

const page = usePage();
const auth = computed(() => page.props.auth as SharedAuth);
const baseCurrency = computed(() => auth.value.currentHousehold?.base_currency ?? 'PLN');

const search = ref('');
const statusFilter = ref<'planned' | 'purchased' | 'all'>('planned');

const filteredItemsByGroup = computed(() => {
    const q = search.value.trim().toLowerCase();
    const map = new Map<string, WishlistItem[]>();
    for (const g of props.groups) {
        map.set(g.id, []);
    }
    for (const item of props.items) {
        if (statusFilter.value !== 'all' && item.status !== statusFilter.value) continue;
        if (q && !item.name.toLowerCase().includes(q) && !(item.notes ?? '').toLowerCase().includes(q)) continue;
        const list = map.get(item.group_id);
        if (list) list.push(item);
    }
    return map;
});

function groupSubtotalMinor(groupId: string): number {
    return (filteredItemsByGroup.value.get(groupId) ?? []).reduce((acc, i) => acc + i.total_base_minor, 0);
}

// Group modal
const groupModalOpen = ref(false);
const editingGroupId = ref<string | null>(null);
const groupForm = useForm({
    name: '',
    priority: 'optional' as 'must_have' | 'optional',
    target_date: '',
});

function openCreateGroup() {
    editingGroupId.value = null;
    groupForm.reset();
    groupForm.priority = 'optional';
    groupModalOpen.value = true;
}

function openEditGroup(group: WishlistGroup) {
    editingGroupId.value = group.id;
    groupForm.name = group.name;
    groupForm.priority = group.priority;
    groupForm.target_date = group.target_date ?? '';
    groupModalOpen.value = true;
}

function saveGroup() {
    const payload = {
        ...groupForm.data(),
        target_date: groupForm.target_date || null,
    };
    if (editingGroupId.value) {
        groupForm
            .transform(() => payload)
            .put(`/wishlist/groups/${editingGroupId.value}`, {
                onSuccess: () => {
                    groupModalOpen.value = false;
                },
            });
    } else {
        groupForm
            .transform(() => payload)
            .post('/wishlist/groups', {
                onSuccess: () => {
                    groupModalOpen.value = false;
                },
            });
    }
}

function deleteGroup(group: WishlistGroup) {
    if (confirm(`Delete group "${group.name}" and all its items?`)) {
        router.delete(`/wishlist/groups/${group.id}`);
    }
}

// Item modal + URL autofill
const itemModalOpen = ref(false);
const editingItemId = ref<string | null>(null);
const priceInput = ref('0.00');
const fetchingMeta = ref(false);

const itemForm = useForm({
    group_id: '',
    name: '',
    quantity: 1,
    unit_price_minor: 0,
    currency: 'PLN',
    url: '',
    image_url: '',
    assigned_to_id: null as number | null,
    is_public: false,
    notes: '',
});

function openCreateItem(defaultGroupId?: string) {
    editingItemId.value = null;
    itemForm.reset();
    itemForm.group_id = defaultGroupId ?? props.groups[0]?.id ?? '';
    itemForm.currency = baseCurrency.value;
    itemForm.quantity = 1;
    itemForm.is_public = false;
    priceInput.value = '';
    itemModalOpen.value = true;
}

function openEditItem(item: WishlistItem) {
    editingItemId.value = item.id;
    itemForm.group_id = item.group_id;
    itemForm.name = item.name;
    itemForm.quantity = item.quantity;
    itemForm.unit_price_minor = item.unit_price_minor;
    itemForm.currency = item.currency;
    itemForm.url = item.url ?? '';
    itemForm.image_url = item.image_url ?? '';
    itemForm.assigned_to_id = item.assigned_to_id;
    itemForm.is_public = item.is_public;
    itemForm.notes = item.notes ?? '';
    priceInput.value = minorToInput(item.unit_price_minor);
    itemModalOpen.value = true;
}

function togglePublic(item: WishlistItem) {
    router.post(`/wishlist/items/${item.id}/public`, {}, { preserveScroll: true });
}

async function autofillFromUrl() {
    if (!itemForm.url.trim()) return;
    fetchingMeta.value = true;
    try {
        const csrf = document.cookie
            .split('; ')
            .find((c) => c.startsWith('XSRF-TOKEN='))
            ?.split('=')[1];
        const res = await fetch('/wishlist/fetch-meta', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                ...(csrf ? { 'X-XSRF-TOKEN': decodeURIComponent(csrf) } : {}),
            },
            body: JSON.stringify({ url: itemForm.url }),
        });
        if (res.ok) {
            const meta = (await res.json()) as { title?: string | null; image_url?: string | null };
            if (meta.title && !itemForm.name.trim()) itemForm.name = meta.title;
            if (meta.image_url) itemForm.image_url = meta.image_url;
        }
    } finally {
        fetchingMeta.value = false;
    }
}

function saveItem() {
    const unitMinor = parseToMinor(priceInput.value);
    const payload = {
        ...itemForm.data(),
        unit_price_minor: unitMinor,
        url: itemForm.url.trim() || null,
        image_url: itemForm.image_url.trim() || null,
        notes: itemForm.notes.trim() || null,
    };

    if (editingItemId.value) {
        itemForm
            .transform(() => payload)
            .put(`/wishlist/items/${editingItemId.value}`, {
                onSuccess: () => {
                    itemModalOpen.value = false;
                },
            });
    } else {
        itemForm
            .transform(() => payload)
            .post('/wishlist/items', {
                onSuccess: () => {
                    itemModalOpen.value = false;
                },
            });
    }
}

const purchaseModalOpen = ref(false);
const purchaseTarget = ref<WishlistItem | null>(null);
const deductAccountId = ref<string>('none');

function handleTogglePurchased(item: WishlistItem) {
    if (item.status === 'purchased') {
        router.post(`/wishlist/items/${item.id}/toggle`, { savings_account_id: null });
        return;
    }
    purchaseTarget.value = item;
    deductAccountId.value = 'none';
    purchaseModalOpen.value = true;
}

function confirmPurchase() {
    if (!purchaseTarget.value) return;
    router.post(
        `/wishlist/items/${purchaseTarget.value.id}/toggle`,
        {
            savings_account_id: deductAccountId.value === 'none' ? null : deductAccountId.value,
        },
        {
            onSuccess: () => {
                purchaseModalOpen.value = false;
            },
        },
    );
}

function reorderItem(item: WishlistItem, direction: 'up' | 'down') {
    router.post(`/wishlist/items/${item.id}/reorder`, { direction }, { preserveScroll: true });
}

function deleteItem(item: WishlistItem) {
    if (confirm(`Remove "${item.name}" from wishlist?`)) {
        router.delete(`/wishlist/items/${item.id}`);
    }
}

const currencyOptions = CURRENCIES.map((c) => ({ label: c, value: c }));
const priorityOptions = [
    { label: 'Must Have', value: 'must_have' },
    { label: 'Optional', value: 'optional' },
];
const memberOptions = computed(() => [
    { label: 'Anyone / Household', value: null },
    ...auth.value.members.map((m) => ({ label: m.name, value: m.id })),
]);
const groupOptions = computed(() => props.groups.map((g) => ({ label: g.name, value: g.id })));
const savingsOptions = computed(() => [
    { label: 'Do not deduct from savings', value: 'none' },
    ...props.savings.map((s) => ({
        label: `${s.name} (${formatMinor(s.balance_minor, s.currency)})`,
        value: s.id,
    })),
]);
</script>

<template>
    <AppLayout title="Wishlist">
        <Head title="Wishlist" />

        <template #actions>
            <UButton
                size="sm"
                variant="outline"
                color="neutral"
                icon="i-lucide-folder-plus"
                label="New Group"
                @click="openCreateGroup"
            />
            <UButton size="sm" color="primary" icon="i-lucide-plus" label="Add Item" @click="openCreateItem()" />
        </template>

        <!-- Filter Bar -->
        <div class="flex flex-wrap items-center justify-between gap-3">
            <UInput
                v-model="search"
                icon="i-lucide-search"
                placeholder="Search wishlist items..."
                class="w-full sm:w-80"
            />
            <UFieldGroup size="sm">
                <UButton
                    :variant="statusFilter === 'planned' ? 'soft' : 'outline'"
                    :color="statusFilter === 'planned' ? 'primary' : 'neutral'"
                    label="Planned"
                    @click="statusFilter = 'planned'"
                />
                <UButton
                    :variant="statusFilter === 'purchased' ? 'soft' : 'outline'"
                    :color="statusFilter === 'purchased' ? 'primary' : 'neutral'"
                    label="Purchased"
                    @click="statusFilter = 'purchased'"
                />
                <UButton
                    :variant="statusFilter === 'all' ? 'soft' : 'outline'"
                    :color="statusFilter === 'all' ? 'primary' : 'neutral'"
                    label="All"
                    @click="statusFilter = 'all'"
                />
            </UFieldGroup>
        </div>

        <!-- Grouped Sections -->
        <div class="space-y-6">
            <UCard v-for="group in props.groups" :key="group.id">
                <template #header>
                    <div class="flex items-center justify-between gap-3 flex-wrap min-h-9">
                        <div class="flex items-center gap-2.5 flex-wrap">
                            <h2 class="text-base font-semibold text-highlighted">{{ group.name }}</h2>
                            <UBadge
                                size="xs"
                                :color="group.priority === 'must_have' ? 'primary' : 'neutral'"
                                variant="subtle"
                            >
                                {{ group.priority === 'must_have' ? 'Must Have' : 'Optional' }}
                            </UBadge>
                            <UBadge
                                v-if="group.target_date"
                                size="xs"
                                color="info"
                                variant="soft"
                                icon="i-lucide-calendar"
                            >
                                {{ group.target_date }}
                            </UBadge>
                        </div>

                        <div class="flex items-center gap-1.5">
                            <span class="text-sm font-semibold text-highlighted tabular-nums mr-2">
                                {{ formatMinor(groupSubtotalMinor(group.id), baseCurrency) }}
                            </span>
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-plus"
                                aria-label="Add item to group"
                                @click="openCreateItem(group.id)"
                            />
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-pencil"
                                aria-label="Edit group"
                                @click="openEditGroup(group)"
                            />
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="error"
                                icon="i-lucide-trash-2"
                                aria-label="Delete group"
                                @click="deleteGroup(group)"
                            />
                        </div>
                    </div>
                </template>

                <UEmpty
                    v-if="(filteredItemsByGroup.get(group.id) ?? []).length === 0"
                    icon="i-lucide-package-open"
                    title="No items in this group"
                    :actions="[
                        {
                            label: 'Add item',
                            icon: 'i-lucide-plus',
                            variant: 'soft',
                            onClick: () => openCreateItem(group.id),
                        },
                    ]"
                />

                <div v-else class="divide-y divide-default">
                    <div
                        v-for="item in filteredItemsByGroup.get(group.id)"
                        :key="item.id"
                        class="py-3.5 first:pt-0 last:pb-0 flex items-center justify-between gap-3"
                    >
                        <div class="flex items-center gap-3 min-w-0">
                            <UButton
                                size="xs"
                                :color="item.status === 'purchased' ? 'success' : 'neutral'"
                                :variant="item.status === 'purchased' ? 'solid' : 'outline'"
                                :icon="item.status === 'purchased' ? 'i-lucide-check' : 'i-lucide-circle'"
                                aria-label="Toggle purchased"
                                @click="handleTogglePurchased(item)"
                            />

                            <img
                                v-if="item.image_url"
                                :src="item.image_url"
                                alt=""
                                class="size-10 rounded-md object-cover border border-default shrink-0 hidden sm:block"
                            />

                            <div class="min-w-0">
                                <div class="flex items-center gap-2 flex-wrap">
                                    <a
                                        v-if="item.url"
                                        :href="item.url"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="font-medium text-sm hover:text-primary hover:underline truncate"
                                        :class="
                                            item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'
                                        "
                                    >
                                        {{ item.name }}
                                    </a>
                                    <span
                                        v-else
                                        class="font-medium text-sm truncate"
                                        :class="
                                            item.status === 'purchased' ? 'line-through text-muted' : 'text-highlighted'
                                        "
                                    >
                                        {{ item.name }}
                                    </span>
                                    <span v-if="item.quantity > 1" class="text-xs text-muted">
                                        ×{{ item.quantity }}
                                    </span>
                                    <UBadge v-if="item.assigned_to_name" size="xs" color="neutral" variant="soft">
                                        {{ item.assigned_to_name }}
                                    </UBadge>
                                    <UBadge
                                        v-if="item.is_public"
                                        size="xs"
                                        color="primary"
                                        variant="soft"
                                        icon="i-lucide-globe"
                                    >
                                        Public
                                    </UBadge>
                                </div>
                                <p class="text-xs text-muted truncate mt-0.5">
                                    {{ formatMinor(item.unit_price_minor, item.currency) }} each
                                    <template v-if="item.currency !== baseCurrency">
                                        · {{ formatMinor(item.total_base_minor, baseCurrency) }}
                                    </template>
                                    · added by {{ item.added_by_name }}
                                </p>
                            </div>
                        </div>

                        <div class="flex items-center gap-1 shrink-0">
                            <span class="text-sm font-semibold text-highlighted tabular-nums mr-2">
                                {{ formatMinor(item.total_base_minor, baseCurrency) }}
                            </span>
                            <UTooltip
                                :text="item.is_public ? 'Hide from public gift list' : 'Show on public gift list'"
                            >
                                <UButton
                                    size="xs"
                                    :variant="item.is_public ? 'soft' : 'ghost'"
                                    :color="item.is_public ? 'primary' : 'neutral'"
                                    icon="i-lucide-globe"
                                    aria-label="Toggle public gift wishlist visibility"
                                    @click="togglePublic(item)"
                                />
                            </UTooltip>
                            <UButton
                                v-if="item.status === 'planned'"
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-arrow-up"
                                aria-label="Move up"
                                @click="reorderItem(item, 'up')"
                            />
                            <UButton
                                v-if="item.status === 'planned'"
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-arrow-down"
                                aria-label="Move down"
                                @click="reorderItem(item, 'down')"
                            />
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-pencil"
                                aria-label="Edit item"
                                @click="openEditItem(item)"
                            />
                            <UButton
                                size="xs"
                                variant="ghost"
                                color="error"
                                icon="i-lucide-trash-2"
                                aria-label="Delete item"
                                @click="deleteItem(item)"
                            />
                        </div>
                    </div>
                </div>
            </UCard>
        </div>

        <!-- Group Modal -->
        <UModal v-model:open="groupModalOpen" :title="editingGroupId ? 'Edit Group' : 'New Wishlist Group'">
            <template #body>
                <form class="space-y-4" @submit.prevent="saveGroup">
                    <UFormField label="Group Name" name="name" :error="groupForm.errors.name">
                        <UInput
                            v-model="groupForm.name"
                            placeholder="e.g. Home, Tech, Hobbies"
                            class="w-full"
                            required
                        />
                    </UFormField>
                    <UFormField label="Priority" name="priority">
                        <USelect v-model="groupForm.priority" :items="priorityOptions" class="w-full" />
                    </UFormField>
                    <UFormField label="Target Date (optional)" name="target_date">
                        <UInput v-model="groupForm.target_date" type="date" class="w-full" />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="groupModalOpen = false" />
                        <UButton type="submit" color="primary" :loading="groupForm.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>

        <!-- Item Modal -->
        <UModal v-model:open="itemModalOpen" :title="editingItemId ? 'Edit Wishlist Item' : 'Add Wishlist Item'">
            <template #body>
                <form class="space-y-4" @submit.prevent="saveItem">
                    <UFormField label="Product URL (optional)" name="url">
                        <UFieldGroup class="w-full">
                            <UInput v-model="itemForm.url" type="url" placeholder="https://..." class="flex-1" />
                            <UButton
                                type="button"
                                variant="outline"
                                color="neutral"
                                icon="i-lucide-wand-2"
                                :loading="fetchingMeta"
                                label="Autofill"
                                @click="autofillFromUrl"
                            />
                        </UFieldGroup>
                    </UFormField>

                    <UFormField label="Item Name" name="name" :error="itemForm.errors.name">
                        <UInput v-model="itemForm.name" placeholder="e.g. 4K Smart TV" class="w-full" required />
                    </UFormField>

                    <div class="grid grid-cols-3 gap-3">
                        <UFormField label="Unit Price" name="unit_price_minor">
                            <UInput
                                v-model="priceInput"
                                type="number"
                                step="0.01"
                                min="0"
                                placeholder="0.00"
                                class="w-full"
                                required
                            />
                        </UFormField>
                        <UFormField label="Currency" name="currency">
                            <USelect v-model="itemForm.currency" :items="currencyOptions" class="w-full" />
                        </UFormField>
                        <UFormField label="Qty" name="quantity">
                            <UInput
                                v-model.number="itemForm.quantity"
                                type="number"
                                min="1"
                                max="999"
                                class="w-full"
                                required
                            />
                        </UFormField>
                    </div>

                    <div class="grid grid-cols-2 gap-3">
                        <UFormField label="Group" name="group_id">
                            <USelect v-model="itemForm.group_id" :items="groupOptions" class="w-full" />
                        </UFormField>
                        <UFormField label="For Member" name="assigned_to_id">
                            <USelect v-model="itemForm.assigned_to_id" :items="memberOptions" class="w-full" />
                        </UFormField>
                    </div>

                    <UFormField label="Notes (optional)" name="notes">
                        <UTextarea v-model="itemForm.notes" :rows="2" class="w-full" />
                    </UFormField>

                    <USwitch
                        v-model="itemForm.is_public"
                        label="Show on my public gift wishlist"
                        description="Anyone with your /u/ link can view this item as a gift idea."
                    />

                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="itemModalOpen = false" />
                        <UButton type="submit" color="primary" :loading="itemForm.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>

        <!-- Purchase Confirm Modal -->
        <UModal v-model:open="purchaseModalOpen" title="Mark as Purchased">
            <template #body>
                <div class="space-y-4">
                    <p class="text-sm text-default">
                        Mark <strong class="text-highlighted">{{ purchaseTarget?.name }}</strong> as purchased?
                    </p>
                    <UFormField label="Optionally deduct from a savings account">
                        <USelect v-model="deductAccountId" :items="savingsOptions" class="w-full" />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="purchaseModalOpen = false" />
                        <UButton
                            color="success"
                            icon="i-lucide-check"
                            label="Confirm Purchase"
                            @click="confirmPurchase"
                        />
                    </div>
                </div>
            </template>
        </UModal>
    </AppLayout>
</template>
