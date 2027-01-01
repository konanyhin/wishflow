<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { useLocalStorage } from '@vueuse/core';
import { moveArrayElement, useSortable } from '@vueuse/integrations/useSortable';
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import SegmentedTabs from '@/components/SegmentedTabs.vue';
import WishlistItemRow from '@/components/WishlistItemRow.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { CURRENCIES, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import type { SavingsAccount, SharedAuth, WishlistGroup, WishlistItem } from '@/types';

const props = defineProps<{
    groups: WishlistGroup[];
    items: WishlistItem[];
    savings: SavingsAccount[];
}>();

const page = usePage();
const toast = useToast();
const auth = computed(() => page.props.auth as SharedAuth);
const baseCurrency = computed(() => auth.value.currentHousehold?.base_currency ?? 'PLN');

const search = ref('');
const statusFilter = ref<'planned' | 'purchased' | 'all'>('planned');

// Draggable group order (persisted to database via POST /wishlist/groups/reorder)
const groupsContainer = useTemplateRef<HTMLElement>('groupsContainer');
const orderedGroups = shallowRef<WishlistGroup[]>([...props.groups]);

watch(
    () => props.groups,
    (next) => {
        orderedGroups.value = [...next];
    },
    { deep: true },
);

useSortable(groupsContainer, orderedGroups, {
    handle: '.group-drag-handle',
    animation: 180,
    ghostClass: 'opacity-40',
    onUpdate: (evt) => {
        if (evt.oldIndex === undefined || evt.newIndex === undefined || evt.oldIndex === evt.newIndex) return;
        moveArrayElement(orderedGroups, evt.oldIndex, evt.newIndex, evt);
        nextTick(saveGroupOrder);
    },
});

function saveGroupOrder() {
    router.post(
        '/wishlist/groups/reorder',
        { group_ids: orderedGroups.value.map((g) => g.id) },
        { preserveScroll: true },
    );
}

const reorderAnnouncement = ref('');

function moveGroup(group: WishlistGroup, offset: -1 | 1) {
    const next = [...orderedGroups.value];
    const from = next.findIndex((g) => g.id === group.id);
    const to = from + offset;
    if (from === -1 || to < 0 || to >= next.length) return;
    next.splice(to, 0, ...next.splice(from, 1));
    orderedGroups.value = next;
    reorderAnnouncement.value = `${group.name} moved to position ${to + 1} of ${next.length}`;
    saveGroupOrder();
}

// Collapsible group state (default collapsed on first visit; persisted in browser localStorage via VueUse)
const collapsedGroups = useLocalStorage<Record<string, boolean>>('wishflow:wishlist:collapsed-groups', {});

function isGroupCollapsed(groupId: string): boolean {
    return collapsedGroups.value[groupId] ?? true;
}

function toggleGroupCollapsed(groupId: string) {
    collapsedGroups.value = {
        ...collapsedGroups.value,
        [groupId]: !isGroupCollapsed(groupId),
    };
}

const allGroupsCollapsed = computed(
    () => orderedGroups.value.length > 0 && orderedGroups.value.every((g) => isGroupCollapsed(g.id)),
);

function toggleAllGroupsCollapsed() {
    const nextCollapsed = !allGroupsCollapsed.value;
    const nextState: Record<string, boolean> = { ...collapsedGroups.value };
    for (const g of orderedGroups.value) {
        nextState[g.id] = nextCollapsed;
    }
    collapsedGroups.value = nextState;
}

const filteredItemsByGroup = computed(() => {
    const q = search.value.trim().toLowerCase();
    const map = new Map<string, WishlistItem[]>();
    for (const g of orderedGroups.value) {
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

function resetGroupForm() {
    editingGroupId.value = null;
    groupForm.clearErrors();
    groupForm.name = '';
    groupForm.priority = 'optional';
    groupForm.target_date = '';
}

function openCreateGroup() {
    resetGroupForm();
    groupModalOpen.value = true;
}

function openEditGroup(group: WishlistGroup) {
    editingGroupId.value = group.id;
    groupForm.clearErrors();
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
                    resetGroupForm();
                },
            });
    } else {
        groupForm
            .transform(() => payload)
            .post('/wishlist/groups', {
                onSuccess: () => {
                    groupModalOpen.value = false;
                    resetGroupForm();
                },
            });
    }
}

const confirmAction = ref<{
    title: string;
    description: string;
    confirmLabel: string;
    run: () => void;
} | null>(null);
const confirmLoading = ref(false);
const confirmModalOpen = computed({
    get: () => confirmAction.value !== null,
    set: (open: boolean) => {
        if (!open) confirmAction.value = null;
    },
});

function executeConfirmAction() {
    confirmAction.value?.run();
}

function deleteGroup(group: WishlistGroup) {
    confirmAction.value = {
        title: 'Delete Wishlist Group',
        description: `Are you sure you want to delete "${group.name}" and all its items? This action cannot be undone.`,
        confirmLabel: 'Delete Group',
        run: () => {
            confirmLoading.value = true;
            router.delete(`/wishlist/groups/${group.id}`, {
                preserveScroll: true,
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

// Item modal + URL autofill & image picker
const itemModalOpen = ref(false);
const editingItemId = ref<string | null>(null);
const priceInput = ref('');
const fetchingMeta = ref(false);
const candidateImages = ref<string[]>([]);
const brokenImages = ref<Record<string, boolean>>({});

type AutofillMode = 'all' | 'empty' | 'images';

interface UrlMetaResponse {
    title?: string | null;
    price_minor?: number | null;
    currency?: string | null;
    image_url?: string | null;
    images?: string[];
    warning?: string | null;
}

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
    required_item_ids: [] as string[],
});

const itemSaving = computed(() => itemForm.processing);

const prerequisiteOptions = computed(() =>
    props.items
        .filter((i) => i.id !== editingItemId.value)
        .map((i) => ({
            label: i.status === 'purchased' ? `${i.name} (Purchased)` : i.name,
            value: i.id,
        })),
);

function unpurchasedDependencies(item: WishlistItem) {
    return (item.required_items ?? []).filter((req) => req.status !== 'purchased');
}

const visibleCandidateImages = computed(() => {
    const list: string[] = [];
    const seen = new Set<string>();
    const current = itemForm.image_url.trim();
    if (current && !brokenImages.value[current]) {
        seen.add(current);
        list.push(current);
    }
    for (const img of candidateImages.value) {
        if (!seen.has(img) && !brokenImages.value[img]) {
            seen.add(img);
            list.push(img);
        }
    }
    return list;
});

function resetItemForm(defaultGroupId?: string) {
    editingItemId.value = null;
    itemForm.clearErrors();
    itemForm.group_id = defaultGroupId ?? props.groups[0]?.id ?? '';
    itemForm.name = '';
    itemForm.quantity = 1;
    itemForm.unit_price_minor = 0;
    itemForm.currency = baseCurrency.value;
    itemForm.url = '';
    itemForm.image_url = '';
    itemForm.assigned_to_id = null;
    itemForm.is_public = false;
    itemForm.notes = '';
    itemForm.required_item_ids = [];
    priceInput.value = '';
    candidateImages.value = [];
    brokenImages.value = {};
}

function openCreateItem(defaultGroupId?: string) {
    resetItemForm(defaultGroupId);
    itemModalOpen.value = true;
}

function openEditItem(item: WishlistItem) {
    editingItemId.value = item.id;
    itemForm.clearErrors();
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
    itemForm.required_item_ids = [...(item.required_item_ids ?? [])];
    priceInput.value = minorToInput(item.unit_price_minor);
    candidateImages.value = item.image_url ? [item.image_url] : [];
    brokenImages.value = {};
    itemModalOpen.value = true;
}

function togglePublic(item: WishlistItem) {
    router.post(`/wishlist/items/${item.id}/public`, {}, { preserveScroll: true });
}

function markImageBroken(url: string) {
    brokenImages.value = { ...brokenImages.value, [url]: true };
}

const autofillMenuItems = computed<DropdownMenuItem[][]>(() => [
    [
        {
            label: 'Autofill all',
            icon: 'i-lucide-wand-2',
            onSelect: () => autofillFromUrl('all'),
        },
        {
            label: 'Autofill empty only',
            icon: 'i-lucide-sparkles',
            onSelect: () => autofillFromUrl('empty'),
        },
        {
            label: 'Fetch images only',
            icon: 'i-lucide-images',
            onSelect: () => autofillFromUrl('images'),
        },
    ],
]);

async function autofillFromUrl(mode: AutofillMode = 'all') {
    const rawUrl = itemForm.url.trim();
    if (!rawUrl) {
        toast.add({
            title: 'Enter a product URL first',
            color: 'warning',
            icon: 'i-lucide-link',
        });
        return;
    }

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
            body: JSON.stringify({ url: rawUrl }),
        });

        if (!res.ok) {
            toast.add({
                title: 'Autofill failed',
                description: `Request returned HTTP ${res.status}. Try refreshing the page if this persists.`,
                color: 'error',
                icon: 'i-lucide-alert-circle',
            });
            return;
        }

        const meta = (await res.json()) as UrlMetaResponse;
        const foundImages =
            Array.isArray(meta.images) && meta.images.length > 0 ? meta.images : meta.image_url ? [meta.image_url] : [];

        if (foundImages.length > 0) {
            brokenImages.value = {};
            candidateImages.value = foundImages;
        }

        const filledParts: string[] = [];

        if (mode !== 'images') {
            if (meta.title && (mode === 'all' || !itemForm.name.trim())) {
                itemForm.name = meta.title;
                filledParts.push('title');
            }

            const currentPriceMinor = parseToMinor(priceInput.value);
            if (meta.price_minor && meta.price_minor > 0 && (mode === 'all' || currentPriceMinor === 0)) {
                priceInput.value = minorToInput(meta.price_minor);
                filledParts.push('price');
            }

            if (
                meta.currency &&
                householdCurrencies.value.includes(meta.currency) &&
                (mode === 'all' || currentPriceMinor === 0)
            ) {
                itemForm.currency = meta.currency;
            }
        }

        const firstImage = foundImages[0] ?? meta.image_url ?? null;
        if (firstImage) {
            if (mode === 'all' || !itemForm.image_url.trim()) {
                itemForm.image_url = firstImage;
            }
            filledParts.push(foundImages.length > 1 ? `${foundImages.length} images` : 'image');
        }

        if (meta.warning && filledParts.length === 0) {
            toast.add({
                title: 'Could not parse product',
                description: meta.warning,
                color: 'warning',
                icon: 'i-lucide-alert-triangle',
            });
        } else if (filledParts.length > 0) {
            toast.add({
                title: 'Product details loaded',
                description: `Found ${filledParts.join(', ')}.`,
                color: 'success',
                icon: 'i-lucide-check-circle',
            });
        } else {
            toast.add({
                title: 'Nothing new to fill',
                description:
                    mode === 'empty'
                        ? 'All detected fields are already filled.'
                        : 'No product metadata was found at this URL.',
                color: 'neutral',
                icon: 'i-lucide-info',
            });
        }
    } catch {
        toast.add({
            title: 'Autofill failed',
            description: 'Network error while fetching product metadata.',
            color: 'error',
            icon: 'i-lucide-alert-circle',
        });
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
                    resetItemForm();
                },
            });
    } else {
        itemForm
            .transform(() => payload)
            .post('/wishlist/items', {
                onSuccess: () => {
                    itemModalOpen.value = false;
                    resetItemForm();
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
                purchaseTarget.value = null;
                deductAccountId.value = 'none';
            },
        },
    );
}

function reorderItem(item: WishlistItem, direction: 'up' | 'down') {
    router.post(`/wishlist/items/${item.id}/reorder`, { direction }, { preserveScroll: true });
}

function deleteItem(item: WishlistItem) {
    confirmAction.value = {
        title: 'Remove Wishlist Item',
        description: `Are you sure you want to remove "${item.name}" from your wishlist? This action cannot be undone.`,
        confirmLabel: 'Remove',
        run: () => {
            confirmLoading.value = true;
            router.delete(`/wishlist/items/${item.id}`, {
                preserveScroll: true,
                onFinish: () => {
                    confirmLoading.value = false;
                    confirmAction.value = null;
                },
            });
        },
    };
}

const householdCurrencies = computed(() => (auth.value.currencies?.length ? auth.value.currencies : CURRENCIES));
const currencyOptions = computed(() => householdCurrencies.value.map((c) => ({ label: c, value: c })));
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
const statusTabs = [
    { label: 'Planned', value: 'planned' },
    { label: 'Purchased', value: 'purchased' },
    { label: 'All', value: 'all' },
];

function groupMenuItems(group: WishlistGroup): DropdownMenuItem[][] {
    return [
        [
            {
                label: 'Add item to group',
                icon: 'i-lucide-plus',
                onSelect: () => openCreateItem(group.id),
            },
            {
                label: 'Edit group',
                icon: 'i-lucide-pencil',
                onSelect: () => openEditGroup(group),
            },
        ],
        [
            {
                label: 'Move up',
                icon: 'i-lucide-arrow-up',
                disabled: orderedGroups.value[0]?.id === group.id,
                onSelect: () => moveGroup(group, -1),
            },
            {
                label: 'Move down',
                icon: 'i-lucide-arrow-down',
                disabled: orderedGroups.value.at(-1)?.id === group.id,
                onSelect: () => moveGroup(group, 1),
            },
        ],
        [
            {
                label: 'Delete group',
                icon: 'i-lucide-trash-2',
                color: 'error',
                onSelect: () => deleteGroup(group),
            },
        ],
    ];
}
</script>

<template>
    <AppLayout title="Wishlist">
        <Head title="Wishlist" />

        <template #actions>
            <UButton
                size="md"
                variant="outline"
                color="neutral"
                icon="i-lucide-folder-plus"
                aria-label="New Group"
                class="sm:hidden"
                @click="openCreateGroup"
            />
            <UButton
                size="md"
                variant="outline"
                color="neutral"
                icon="i-lucide-folder-plus"
                label="New Group"
                class="hidden sm:inline-flex"
                @click="openCreateGroup"
            />
            <UButton size="md" color="primary" icon="i-lucide-plus" label="Add Item" @click="openCreateItem()" />
        </template>

        <!-- Filter Bar -->
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <UInput
                v-model="search"
                size="md"
                icon="i-lucide-search"
                placeholder="Search wishlist items..."
                aria-label="Search wishlist items"
                class="w-full sm:w-80"
            />
            <div class="flex items-center justify-between sm:justify-end gap-2">
                <SegmentedTabs
                    :model-value="statusFilter"
                    :items="statusTabs"
                    size="md"
                    @update:model-value="(val) => (statusFilter = val as 'planned' | 'purchased' | 'all')"
                />
                <UTooltip
                    v-if="orderedGroups.length > 1"
                    :text="allGroupsCollapsed ? 'Expand all groups' : 'Collapse all groups'"
                >
                    <UButton
                        size="md"
                        variant="ghost"
                        color="neutral"
                        :icon="allGroupsCollapsed ? 'i-lucide-chevrons-up-down' : 'i-lucide-chevrons-down-up'"
                        :aria-label="allGroupsCollapsed ? 'Expand all' : 'Collapse all'"
                        class="sm:hidden"
                        @click="toggleAllGroupsCollapsed"
                    />
                    <UButton
                        size="sm"
                        variant="ghost"
                        color="neutral"
                        :icon="allGroupsCollapsed ? 'i-lucide-chevrons-up-down' : 'i-lucide-chevrons-down-up'"
                        :label="allGroupsCollapsed ? 'Expand all' : 'Collapse all'"
                        class="hidden sm:inline-flex"
                        @click="toggleAllGroupsCollapsed"
                    />
                </UTooltip>
            </div>
        </div>

        <p class="sr-only" role="status">{{ reorderAnnouncement }}</p>

        <!-- Grouped Sections -->
        <div ref="groupsContainer" class="space-y-5">
            <UCard
                v-for="group in orderedGroups"
                :key="group.id"
                :ui="isGroupCollapsed(group.id) ? { body: 'hidden', header: 'border-b-0' } : undefined"
            >
                <template #header>
                    <div class="space-y-1.5 sm:space-y-0">
                        <div class="flex items-center justify-between gap-2">
                            <div class="flex items-center gap-1.5 sm:gap-2 min-w-0 flex-1">
                                <span
                                    class="group-drag-handle inline-flex items-center justify-center p-1 -ml-1 rounded text-muted hover:text-highlighted cursor-grab active:cursor-grabbing shrink-0"
                                    title="Drag to reorder group"
                                    aria-hidden="true"
                                >
                                    <UIcon name="i-lucide-grip-vertical" class="size-4" />
                                </span>
                                <UButton
                                    size="sm"
                                    variant="ghost"
                                    color="neutral"
                                    icon="i-lucide-chevron-down"
                                    :aria-label="isGroupCollapsed(group.id) ? 'Expand group' : 'Collapse group'"
                                    :aria-expanded="!isGroupCollapsed(group.id)"
                                    :ui="{
                                        leadingIcon: [
                                            'transition-transform duration-150',
                                            isGroupCollapsed(group.id) ? '-rotate-90' : '',
                                        ],
                                    }"
                                    class="shrink-0"
                                    @click="toggleGroupCollapsed(group.id)"
                                />
                                <button
                                    type="button"
                                    class="text-base sm:text-lg font-semibold text-highlighted hover:text-primary transition-colors text-left truncate"
                                    @click="toggleGroupCollapsed(group.id)"
                                >
                                    {{ group.name }}
                                </button>
                                <UBadge size="sm" color="neutral" variant="subtle" class="tabular-nums shrink-0">
                                    {{ (filteredItemsByGroup.get(group.id) ?? []).length }}
                                </UBadge>
                                <UBadge
                                    size="sm"
                                    :color="group.priority === 'must_have' ? 'primary' : 'neutral'"
                                    variant="subtle"
                                    class="hidden sm:inline-flex shrink-0"
                                >
                                    {{ group.priority === 'must_have' ? 'Must Have' : 'Optional' }}
                                </UBadge>
                                <UBadge
                                    v-if="group.target_date"
                                    size="sm"
                                    color="info"
                                    variant="subtle"
                                    icon="i-lucide-calendar"
                                    class="hidden md:inline-flex shrink-0"
                                >
                                    {{ group.target_date }}
                                </UBadge>
                            </div>

                            <div class="flex items-center gap-1.5 shrink-0">
                                <span
                                    class="hidden sm:inline-block text-base font-semibold text-highlighted tabular-nums mr-1"
                                >
                                    {{ formatMinor(groupSubtotalMinor(group.id), baseCurrency) }}
                                </span>
                                <UButton
                                    size="sm"
                                    variant="ghost"
                                    color="neutral"
                                    icon="i-lucide-plus"
                                    aria-label="Add item to group"
                                    class="hidden sm:inline-flex"
                                    @click="openCreateItem(group.id)"
                                />
                                <UDropdownMenu :items="groupMenuItems(group)">
                                    <UButton
                                        size="sm"
                                        variant="ghost"
                                        color="neutral"
                                        icon="i-lucide-ellipsis-vertical"
                                        :aria-label="`Group actions for ${group.name}`"
                                    />
                                </UDropdownMenu>
                            </div>
                        </div>

                        <!-- Mobile subtotal + priority row so group title never truncates -->
                        <div class="flex sm:hidden items-center justify-between gap-2 pl-7">
                            <UBadge
                                size="xs"
                                :color="group.priority === 'must_have' ? 'primary' : 'neutral'"
                                variant="subtle"
                            >
                                {{ group.priority === 'must_have' ? 'Must Have' : 'Optional' }}
                            </UBadge>
                            <span class="text-sm font-semibold text-highlighted tabular-nums">
                                {{ formatMinor(groupSubtotalMinor(group.id), baseCurrency) }}
                            </span>
                        </div>
                    </div>
                </template>

                <UEmpty
                    v-if="(filteredItemsByGroup.get(group.id) ?? []).length === 0"
                    variant="naked"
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
                    <WishlistItemRow
                        v-for="item in filteredItemsByGroup.get(group.id)"
                        :key="item.id"
                        :item="item"
                        :base-currency="baseCurrency"
                        @toggle-purchased="handleTogglePurchased"
                        @toggle-public="togglePublic"
                        @reorder="reorderItem"
                        @edit="openEditItem"
                        @delete="deleteItem"
                    />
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
                    <UFormField label="Priority" name="priority" :error="groupForm.errors.priority">
                        <USelect v-model="groupForm.priority" :items="priorityOptions" class="w-full" />
                    </UFormField>
                    <UFormField label="Target Date (optional)" name="target_date" :error="groupForm.errors.target_date">
                        <UInput v-model="groupForm.target_date" type="date" class="w-full" />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="groupModalOpen = false" />
                        <UButton type="submit" color="primary" :loading="groupForm.processing" label="Save" />
                    </div>
                </form>
            </template>
        </UModal>

        <!-- Item Slideover -->
        <USlideover
            v-model:open="itemModalOpen"
            inset
            :title="editingItemId ? 'Edit Wishlist Item' : 'Add Wishlist Item'"
            description="Paste a product link to autofill details and pick a photo, or enter manually."
        >
            <template #body>
                <form id="wishlist-item-form" class="space-y-6" @submit.prevent="saveItem">
                    <!-- Section 1: Product & Pricing -->
                    <div class="space-y-4">
                        <p class="text-xs font-semibold uppercase tracking-wide text-muted">Product &amp; Pricing</p>

                        <UFormField label="Product URL (optional)" name="url" :error="itemForm.errors.url">
                            <UFieldGroup class="w-full">
                                <UInput v-model="itemForm.url" type="url" placeholder="https://..." class="flex-1" />
                                <UButton
                                    type="button"
                                    variant="outline"
                                    color="neutral"
                                    icon="i-lucide-wand-2"
                                    :loading="fetchingMeta"
                                    label="Autofill"
                                    @click="autofillFromUrl('all')"
                                />
                                <UDropdownMenu :items="autofillMenuItems">
                                    <UButton
                                        type="button"
                                        variant="outline"
                                        color="neutral"
                                        icon="i-lucide-chevron-down"
                                        aria-label="Autofill options"
                                        :disabled="fetchingMeta"
                                    />
                                </UDropdownMenu>
                            </UFieldGroup>
                        </UFormField>

                        <UFormField label="Item Name" name="name" :error="itemForm.errors.name">
                            <UInput v-model="itemForm.name" placeholder="e.g. 4K Smart TV" class="w-full" required />
                        </UFormField>

                        <div class="grid grid-cols-3 gap-3">
                            <UFormField
                                label="Unit Price"
                                name="unit_price_minor"
                                :error="itemForm.errors.unit_price_minor"
                            >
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
                            <UFormField label="Currency" name="currency" :error="itemForm.errors.currency">
                                <USelect v-model="itemForm.currency" :items="currencyOptions" class="w-full" />
                            </UFormField>
                            <UFormField label="Qty" name="quantity" :error="itemForm.errors.quantity">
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

                        <UFormField
                            label="Product Image (optional)"
                            name="image_url"
                            :error="itemForm.errors.image_url"
                        >
                            <div class="space-y-2.5">
                                <UFieldGroup class="w-full">
                                    <UInput
                                        v-model="itemForm.image_url"
                                        type="url"
                                        placeholder="Paste image URL or pick from page below..."
                                        class="flex-1"
                                    />
                                    <UButton
                                        v-if="itemForm.url.trim()"
                                        type="button"
                                        variant="outline"
                                        color="neutral"
                                        icon="i-lucide-images"
                                        :loading="fetchingMeta"
                                        aria-label="Fetch images from product URL"
                                        @click="autofillFromUrl('images')"
                                    />
                                    <UButton
                                        v-if="itemForm.image_url.trim()"
                                        type="button"
                                        variant="outline"
                                        color="neutral"
                                        icon="i-lucide-x"
                                        aria-label="Clear image"
                                        @click="itemForm.image_url = ''"
                                    />
                                </UFieldGroup>

                                <div v-if="visibleCandidateImages.length > 0" class="space-y-1.5">
                                    <p class="text-xs text-muted">
                                        {{
                                            visibleCandidateImages.length > 1
                                                ? `Pick an image (${visibleCandidateImages.length} found):`
                                                : 'Selected preview:'
                                        }}
                                    </p>
                                    <div class="grid grid-cols-5 gap-2 max-h-40 overflow-y-auto p-0.5">
                                        <button
                                            v-for="(img, index) in visibleCandidateImages"
                                            :key="img"
                                            type="button"
                                            :aria-label="`Use image ${index + 1}`"
                                            :aria-pressed="itemForm.image_url.trim() === img"
                                            class="relative aspect-square rounded-lg overflow-hidden border bg-elevated transition-all focus:outline-none focus-visible:ring-2 focus-visible:ring-primary"
                                            :class="
                                                itemForm.image_url.trim() === img
                                                    ? 'border-primary ring-2 ring-primary'
                                                    : 'border-default hover:border-accented'
                                            "
                                            @click="itemForm.image_url = img"
                                        >
                                            <img
                                                :src="img"
                                                alt=""
                                                loading="lazy"
                                                class="w-full h-full object-cover"
                                                @error="markImageBroken(img)"
                                            />
                                            <span
                                                v-if="itemForm.image_url.trim() === img"
                                                class="absolute top-1 right-1 size-4 rounded-full bg-primary text-inverted flex items-center justify-center shadow-xs"
                                            >
                                                <UIcon name="i-lucide-check" class="size-3" />
                                            </span>
                                        </button>
                                    </div>
                                </div>
                            </div>
                        </UFormField>
                    </div>

                    <USeparator />

                    <!-- Section 2: Organization & Dependencies -->
                    <div class="space-y-4">
                        <p class="text-xs font-semibold uppercase tracking-wide text-muted">
                            Organization &amp; Dependencies
                        </p>

                        <div class="grid grid-cols-2 gap-3">
                            <UFormField label="Group" name="group_id" :error="itemForm.errors.group_id">
                                <USelect v-model="itemForm.group_id" :items="groupOptions" class="w-full" />
                            </UFormField>
                            <UFormField
                                label="For Member"
                                name="assigned_to_id"
                                :error="itemForm.errors.assigned_to_id"
                            >
                                <USelect v-model="itemForm.assigned_to_id" :items="memberOptions" class="w-full" />
                            </UFormField>
                        </div>

                        <UFormField
                            v-if="prerequisiteOptions.length > 0"
                            label="Requires items (optional)"
                            name="required_item_ids"
                            hint="Warn before buying without these"
                        >
                            <USelectMenu
                                v-model="itemForm.required_item_ids"
                                :items="prerequisiteOptions"
                                value-key="value"
                                multiple
                                placeholder="Select required items..."
                                class="w-full"
                            />
                        </UFormField>
                    </div>

                    <USeparator />

                    <!-- Section 3: Notes & Visibility -->
                    <div class="space-y-4">
                        <p class="text-xs font-semibold uppercase tracking-wide text-muted">Notes &amp; Visibility</p>

                        <UFormField label="Notes (optional)" name="notes" :error="itemForm.errors.notes">
                            <UTextarea
                                v-model="itemForm.notes"
                                :rows="2"
                                placeholder="Size, color, model variant..."
                                class="w-full"
                            />
                        </UFormField>

                        <div class="rounded-xl border border-default bg-elevated/50 p-3.5">
                            <USwitch
                                v-model="itemForm.is_public"
                                label="Show on my public gift wishlist"
                                description="Anyone with your /u/ link can view this item as a gift idea."
                            />
                        </div>
                    </div>
                </form>
            </template>
            <template #footer>
                <div class="flex justify-end gap-2 w-full">
                    <UButton variant="ghost" color="neutral" size="md" label="Cancel" @click="itemModalOpen = false" />
                    <UButton
                        type="submit"
                        form="wishlist-item-form"
                        color="primary"
                        size="md"
                        :loading="itemSaving"
                        label="Save"
                    />
                </div>
            </template>
        </USlideover>

        <!-- Purchase Confirm Modal -->
        <UModal v-model:open="purchaseModalOpen" title="Mark as Purchased">
            <template #body>
                <div class="space-y-4">
                    <p class="text-sm text-default">
                        Mark <strong class="text-highlighted">{{ purchaseTarget?.name }}</strong> as purchased?
                    </p>
                    <UAlert
                        v-if="purchaseTarget && unpurchasedDependencies(purchaseTarget).length > 0"
                        color="warning"
                        variant="soft"
                        icon="i-lucide-alert-triangle"
                        title="Required items not purchased yet"
                        :description="`This item requires: ${unpurchasedDependencies(purchaseTarget)
                            .map((r) => r.name)
                            .join(', ')}.`"
                    />
                    <UFormField label="Optionally deduct from a savings account">
                        <USelect v-model="deductAccountId" :items="savingsOptions" class="w-full" />
                    </UFormField>
                    <div class="flex justify-end gap-2">
                        <UButton variant="ghost" color="neutral" label="Cancel" @click="purchaseModalOpen = false" />
                        <UButton
                            :color="
                                purchaseTarget && unpurchasedDependencies(purchaseTarget).length > 0
                                    ? 'error'
                                    : 'success'
                            "
                            size="md"
                            icon="i-lucide-check"
                            :label="
                                purchaseTarget && unpurchasedDependencies(purchaseTarget).length > 0
                                    ? 'Purchase Anyway'
                                    : 'Confirm Purchase'
                            "
                            @click="confirmPurchase"
                        />
                    </div>
                </div>
            </template>
        </UModal>
        <ConfirmModal
            v-model:open="confirmModalOpen"
            :title="confirmAction?.title ?? 'Confirm'"
            :description="confirmAction?.description ?? ''"
            :confirm-label="confirmAction?.confirmLabel ?? 'Delete'"
            :loading="confirmLoading"
            @confirm="executeConfirmAction"
        />
    </AppLayout>
</template>
