<script setup lang="ts">
import { router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { useLocalStorage, useTimeoutFn } from '@vueuse/core';
import { moveArrayElement, useSortable } from '@vueuse/integrations/useSortable';
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue';
import ConfirmModal from '@/components/ConfirmModal.vue';
import ItemFact from '@/components/ItemFact.vue';
import TargetStatusBadge from '@/components/TargetStatusBadge.vue';
import WishlistItemRow from '@/components/WishlistItemRow.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { avatarSrc } from '@/lib/avatar';
import { CURRENCIES, amountInputProps, formatMinor, minorToInput, parseToMinor } from '@/lib/money';
import { checkTargets, currentPlan, describeTarget, formatTargetDate, localToday } from '@/lib/timeline';
import { disclosureButton } from '@/lib/ui';
import type { DashboardSummary, SavingsAccount, SharedAuth, WishlistGroup, WishlistItem } from '@/types';

const props = defineProps<{
    groups: WishlistGroup[];
    items: WishlistItem[];
    savings: SavingsAccount[];
    summary: DashboardSummary;
}>();

const page = usePage();
const toast = useToast();
const auth = computed(() => page.props.auth as SharedAuth);
const baseCurrency = computed(() => auth.value.currentHousehold?.base_currency ?? 'USD');

const search = ref('');
const statusFilter = ref<WishlistItem['status'] | 'all'>('planned');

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

const itemsById = computed(() => new Map(props.items.map((i) => [i.id, i])));
const groupsById = computed(() => new Map(props.groups.map((g) => [g.id, g])));

function requiredItemsOf(item: WishlistItem) {
    return item.required_item_ids.flatMap((id) => {
        const required = itemsById.value.get(id);
        return required ? [{ item: required, group: groupsById.value.get(required.group_id) }] : [];
    });
}

// Opens the item's group, clears any filter that hides it, and scrolls to it.
const locatedItemId = ref<string | null>(null);
const { start: clearLocatedItem } = useTimeoutFn(() => (locatedItemId.value = null), 2500, { immediate: false });
const { start: scrollToLocatedItem } = useTimeoutFn(
    () => {
        const row = document.getElementById(`item-${locatedItemId.value}`);
        row?.scrollIntoView({ block: 'center' });
        row?.querySelector<HTMLElement>('[data-item-name]')?.focus({ preventScroll: true });
        clearLocatedItem();
    },
    250, // after the group has finished opening
    { immediate: false },
);

function locateItem(item: WishlistItem) {
    if (!filteredItemsByGroup.value.get(item.group_id)?.includes(item)) {
        search.value = '';
        if (statusFilter.value !== 'all' && statusFilter.value !== item.status) statusFilter.value = 'all';
    }
    if (isGroupCollapsed(item.group_id)) toggleGroupCollapsed(item.group_id);
    locatedItemId.value = item.id;
    scrollToLocatedItem();
}

const visibleItemCount = computed(() =>
    [...filteredItemsByGroup.value.values()].reduce((count, items) => count + items.length, 0),
);

const hasNoMatches = computed(() => search.value.trim().length > 0 && visibleItemCount.value === 0);

const targetsByGroup = computed(
    () =>
        new Map(
            checkTargets(props.groups, props.summary, currentPlan, localToday()).map((target) => [
                target.group.id,
                target,
            ]),
        ),
);

function targetWarning(groupId: string): string | null {
    const target = targetsByGroup.value.get(groupId);
    if (!target || target.status === 'funded' || target.status === 'on_track') return null;
    return describeTarget(target, (minor) => formatMinor(minor, baseCurrency.value));
}

function itemCountLabel(groupId: string): string {
    const count = filteredItemsByGroup.value.get(groupId)?.length ?? 0;
    return `${count} ${count === 1 ? 'item' : 'items'}`;
}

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
        confirmLabel: 'Delete',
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
    currency: 'USD',
    url: '',
    image_url: '',
    assigned_to_id: null as number | null,
    is_public: false,
    notes: '',
    required_item_ids: [] as string[],
});

const itemSaving = computed(() => itemForm.processing);

const statusSuffixes = { planned: '', purchased: ' (Purchased)', archived: ' (Archived)' };

const prerequisiteOptions = computed(() => {
    const candidates = props.items.filter((i) => i.id !== editingItemId.value);
    return [
        {
            label: groupsById.value.get(itemForm.group_id)?.name ?? 'This Group',
            items: candidates.filter((i) => i.group_id === itemForm.group_id),
        },
        { label: 'Other Groups', items: candidates.filter((i) => i.group_id !== itemForm.group_id) },
    ]
        .filter(({ items }) => items.length > 0)
        .map(({ label, items }) => [
            { type: 'label' as const, label, value: '' },
            ...items.map((i) => ({
                label: `${i.name}${statusSuffixes[i.status]}`,
                value: i.id,
            })),
        ]);
});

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
    priceInput.value = minorToInput(item.unit_price_minor, item.currency);
    candidateImages.value = item.image_url ? [item.image_url] : [];
    brokenImages.value = {};
    itemModalOpen.value = true;
}

function togglePublic(item: WishlistItem) {
    router.post(`/wishlist/items/${item.id}/public`, {}, { preserveScroll: true });
}

function toggleArchived(item: WishlistItem) {
    const url = `/wishlist/items/${item.id}/archive`;
    if (item.status === 'archived') router.delete(url, { preserveScroll: true });
    else router.post(url, {}, { preserveScroll: true });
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
            if (
                meta.currency &&
                householdCurrencies.value.includes(meta.currency) &&
                (mode === 'all' || currentPriceMinor === 0)
            ) {
                itemForm.currency = meta.currency;
            }

            if (meta.price_minor && meta.price_minor > 0 && (mode === 'all' || currentPriceMinor === 0)) {
                priceInput.value = minorToInput(meta.price_minor, itemForm.currency);
                filledParts.push('price');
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
const purchaseBlockers = computed(() =>
    (purchaseTarget.value?.required_items ?? []).filter((req) => req.status !== 'purchased'),
);
const deductAccount = computed(() => props.savings.find((s) => s.id === deductAccountId.value));
const accountHoldsTooLittle = computed(() => {
    const item = purchaseTarget.value;
    const account = deductAccount.value;
    if (!item || !account) return false;
    if (item.currency === account.currency) return item.unit_price_minor * item.quantity > account.balance_minor;
    return item.total_base_minor > (account.base_minor ?? 0);
});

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
        title: 'Delete Wishlist Item',
        description: `Are you sure you want to delete "${item.name}"? This action cannot be undone.`,
        confirmLabel: 'Delete',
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
    { label: 'Anyone / Household', value: null, icon: 'i-lucide-users' },
    ...auth.value.members.map((m) => ({
        label: m.name,
        description: m.email,
        value: m.id,
        avatar: { src: avatarSrc(m), alt: m.name },
    })),
]);
const assignee = computed(() => auth.value.members.find((m) => m.id === itemForm.assigned_to_id));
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
    { label: 'Archived', value: 'archived' },
    { label: 'All', value: 'all' },
];

function groupMenuItems(group: WishlistGroup): DropdownMenuItem[][] {
    return [
        [
            {
                label: 'Add item',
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
    <AppLayout
        title="Wishlist"
        heading="Household Wishlist"
        description="Plan purchases in groups and decide what to buy next"
    >
        <template #actions>
            <UButton
                variant="outline"
                color="neutral"
                icon="i-lucide-folder-plus"
                label="New Group"
                aria-label="New Group"
                class="max-sm:px-2"
                :ui="{ label: 'max-sm:hidden' }"
                @click="openCreateGroup"
            />
            <UButton
                icon="i-lucide-plus"
                label="Add Item"
                :disabled="props.groups.length === 0"
                @click="openCreateItem()"
            />
        </template>

        <template #controls>
            <UTabs v-model="statusFilter" :items="statusTabs" :content="false" />
        </template>

        <div v-if="orderedGroups.length > 0" class="flex gap-2">
            <UInput
                v-model="search"
                icon="i-lucide-search"
                placeholder="Search wishlist items..."
                aria-label="Search wishlist items"
                class="min-w-0 flex-1"
            />
            <UButton
                v-if="orderedGroups.length > 1"
                variant="outline"
                color="neutral"
                :icon="allGroupsCollapsed ? 'i-lucide-chevrons-up-down' : 'i-lucide-chevrons-down-up'"
                :label="allGroupsCollapsed ? 'Expand All' : 'Collapse All'"
                :aria-label="allGroupsCollapsed ? 'Expand All' : 'Collapse All'"
                class="max-sm:px-2"
                :ui="{ label: 'max-sm:hidden' }"
                @click="toggleAllGroupsCollapsed"
            />
        </div>

        <p class="sr-only" role="status">{{ reorderAnnouncement }}</p>

        <UEmpty
            v-if="orderedGroups.length === 0"
            icon="i-lucide-folder-plus"
            title="No wishlist groups yet"
            description="Groups hold your wishes, like Living Room or Hobbies. Create one to add your first item."
            :actions="[{ label: 'New Group', icon: 'i-lucide-plus', variant: 'soft', onClick: openCreateGroup }]"
        />
        <UEmpty
            v-else-if="hasNoMatches"
            icon="i-lucide-search-x"
            title="No matching items"
            description="Try another search or status."
        />

        <!-- Always rendered, because drag and drop attaches to this element once. -->
        <div v-show="orderedGroups.length > 0 && !hasNoMatches" ref="groupsContainer" class="space-y-4">
            <UCard
                v-for="group in orderedGroups"
                :key="group.id"
                :ui="{ header: isGroupCollapsed(group.id) ? 'border-b-0' : '', body: 'p-0 sm:p-0' }"
            >
                <template #header>
                    <div class="flex items-center gap-2">
                        <span
                            class="group-drag-handle -ms-1.5 inline-flex shrink-0 cursor-grab p-1.5 text-muted hover:text-highlighted active:cursor-grabbing"
                            title="Drag to reorder group"
                            aria-hidden="true"
                        >
                            <UIcon name="i-lucide-grip-vertical" class="size-4" />
                        </span>

                        <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1 lg:flex-nowrap">
                            <h2 class="flex min-w-0 max-lg:basis-full">
                                <button
                                    type="button"
                                    class="truncate rounded-sm text-left text-lg font-semibold text-highlighted transition-colors hover:text-primary"
                                    :title="group.name"
                                    @click="toggleGroupCollapsed(group.id)"
                                >
                                    {{ group.name }}
                                </button>
                            </h2>
                            <div class="flex flex-wrap items-center gap-x-3 gap-y-1 lg:shrink-0">
                                <UBadge v-if="group.priority === 'must_have'" color="secondary" label="Must Have" />
                                <TargetStatusBadge
                                    v-if="targetsByGroup.get(group.id)"
                                    :status="targetsByGroup.get(group.id)!.status"
                                />
                                <ItemFact v-if="group.priority === 'optional'" label="Optional" />
                                <ItemFact :label="itemCountLabel(group.id)" />
                                <ItemFact
                                    v-if="group.target_date"
                                    icon="i-lucide-calendar"
                                    :label="formatTargetDate(group.target_date)"
                                    class="max-sm:hidden"
                                />
                            </div>
                            <span class="text-base font-semibold text-primary tabular-nums sm:ms-auto">
                                <span class="me-1 text-sm font-normal text-muted">Total</span>
                                {{ formatMinor(groupSubtotalMinor(group.id), baseCurrency) }}
                            </span>
                        </div>

                        <div class="-me-1.5 flex shrink-0 items-center">
                            <UButton
                                size="sm"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-plus"
                                aria-label="Add item to group"
                                class="max-sm:hidden"
                                @click="openCreateItem(group.id)"
                            />
                            <UButton
                                v-bind="disclosureButton"
                                size="sm"
                                variant="ghost"
                                color="neutral"
                                icon="i-lucide-chevron-down"
                                :aria-label="isGroupCollapsed(group.id) ? 'Expand group' : 'Collapse group'"
                                :aria-expanded="!isGroupCollapsed(group.id)"
                                @click="toggleGroupCollapsed(group.id)"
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
                    <p v-if="targetWarning(group.id)" class="mt-2 text-sm text-muted tabular-nums">
                        {{ targetWarning(group.id) }}
                    </p>
                </template>

                <UCollapsible :open="!isGroupCollapsed(group.id)">
                    <template #content>
                        <div class="p-4 sm:p-6">
                            <UEmpty
                                v-if="(filteredItemsByGroup.get(group.id) ?? []).length === 0"
                                variant="naked"
                                icon="i-lucide-package-open"
                                title="No items here"
                                description="Nothing in this group matches the current view."
                                :actions="[
                                    {
                                        label: 'Add Item',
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
                                    :required-items="requiredItemsOf(item)"
                                    :highlighted="item.id === locatedItemId"
                                    :base-currency="baseCurrency"
                                    @toggle-purchased="handleTogglePurchased"
                                    @toggle-public="togglePublic"
                                    @toggle-archived="toggleArchived"
                                    @reorder="reorderItem"
                                    @edit="openEditItem"
                                    @delete="deleteItem"
                                    @locate="locateItem"
                                />
                            </div>
                        </div>
                    </template>
                </UCollapsible>
            </UCard>
        </div>

        <UModal
            v-model:open="groupModalOpen"
            :title="editingGroupId ? 'Edit Wishlist Group' : 'New Wishlist Group'"
            description="Must Have groups are funded before Optional ones."
        >
            <template #body>
                <form id="wishlist-group-form" class="space-y-4" @submit.prevent="saveGroup">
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
                    <UFormField
                        label="Target Date"
                        hint="Optional"
                        name="target_date"
                        :error="groupForm.errors.target_date"
                    >
                        <UInput v-model="groupForm.target_date" type="date" class="w-full" />
                    </UFormField>
                </form>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="groupModalOpen = false" />
                <UButton type="submit" form="wishlist-group-form" :loading="groupForm.processing" label="Save" />
            </template>
        </UModal>

        <USlideover
            v-model:open="itemModalOpen"
            inset
            :title="editingItemId ? 'Edit Wishlist Item' : 'Add Wishlist Item'"
            description="Paste a product link to autofill details and pick a photo, or enter them manually."
        >
            <template #body>
                <form id="wishlist-item-form" class="space-y-6" @submit.prevent="saveItem">
                    <div class="space-y-4">
                        <p class="text-base font-semibold text-highlighted">Product &amp; Pricing</p>

                        <UFormField label="Product URL" hint="Optional" name="url" :error="itemForm.errors.url">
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

                        <div class="grid grid-cols-2 gap-4 sm:grid-cols-3">
                            <UFormField
                                class="max-sm:col-span-2"
                                label="Unit Price"
                                name="unit_price_minor"
                                :error="itemForm.errors.unit_price_minor"
                            >
                                <UInput
                                    v-model="priceInput"
                                    type="number"
                                    v-bind="amountInputProps(itemForm.currency, itemForm.unit_price_minor)"
                                    min="0"
                                    class="w-full"
                                    required
                                />
                            </UFormField>
                            <UFormField label="Currency" name="currency" :error="itemForm.errors.currency">
                                <USelect v-model="itemForm.currency" :items="currencyOptions" class="w-full" />
                            </UFormField>
                            <UFormField label="Quantity" name="quantity" :error="itemForm.errors.quantity">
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
                            label="Product Image"
                            hint="Optional"
                            name="image_url"
                            :error="itemForm.errors.image_url"
                        >
                            <div class="space-y-4">
                                <UFieldGroup class="w-full">
                                    <UInput
                                        v-model="itemForm.image_url"
                                        type="url"
                                        placeholder="https://..."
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

                                <div v-if="visibleCandidateImages.length > 0" class="space-y-2">
                                    <p class="text-xs text-muted">
                                        {{
                                            visibleCandidateImages.length > 1
                                                ? `Pick an image (${visibleCandidateImages.length} found):`
                                                : 'Selected preview:'
                                        }}
                                    </p>
                                    <div class="grid grid-cols-4 gap-2 sm:grid-cols-5">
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

                    <div class="space-y-4">
                        <p class="text-base font-semibold text-highlighted">Organization &amp; Dependencies</p>

                        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <UFormField label="Group" name="group_id" :error="itemForm.errors.group_id">
                                <USelect v-model="itemForm.group_id" :items="groupOptions" class="w-full" />
                            </UFormField>
                            <UFormField
                                label="For Member"
                                name="assigned_to_id"
                                :error="itemForm.errors.assigned_to_id"
                            >
                                <USelect
                                    v-model="itemForm.assigned_to_id"
                                    :items="memberOptions"
                                    :icon="assignee ? undefined : 'i-lucide-users'"
                                    :avatar="assignee ? { src: avatarSrc(assignee), alt: assignee.name } : undefined"
                                    class="w-full"
                                />
                            </UFormField>
                        </div>

                        <UFormField
                            v-if="prerequisiteOptions.length > 0"
                            label="Required Items"
                            hint="Optional"
                            help="You get a warning if you buy this item before them."
                            name="required_item_ids"
                        >
                            <USelectMenu
                                v-model="itemForm.required_item_ids"
                                :items="prerequisiteOptions"
                                value-key="value"
                                multiple
                                placeholder="Select items"
                                class="w-full"
                            />
                        </UFormField>
                    </div>

                    <USeparator />

                    <div class="space-y-4">
                        <p class="text-base font-semibold text-highlighted">Notes &amp; Visibility</p>

                        <UFormField label="Notes" hint="Optional" name="notes" :error="itemForm.errors.notes">
                            <UTextarea
                                v-model="itemForm.notes"
                                :rows="2"
                                placeholder="e.g. size, color, model"
                                class="w-full"
                            />
                        </UFormField>

                        <USwitch
                            v-model="itemForm.is_public"
                            label="Show on my public gift wishlist"
                            description="Anyone with your /u/ link can view this item as a gift idea."
                        />
                    </div>
                </form>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="itemModalOpen = false" />
                <UButton type="submit" form="wishlist-item-form" :loading="itemSaving" label="Save" />
            </template>
        </USlideover>

        <UModal
            v-model:open="purchaseModalOpen"
            title="Mark as Purchased"
            :description="`Mark &quot;${purchaseTarget?.name ?? ''}&quot; as purchased?`"
        >
            <template #body>
                <div class="space-y-4">
                    <UAlert
                        v-if="purchaseBlockers.length > 0"
                        color="warning"
                        variant="subtle"
                        icon="i-lucide-triangle-alert"
                        title="Required items not purchased yet"
                        :description="`This item requires: ${purchaseBlockers.map((r) => r.name).join(', ')}.`"
                    />
                    <UFormField label="Deduct From Savings" hint="Optional" name="savings_account_id">
                        <USelect v-model="deductAccountId" :items="savingsOptions" class="w-full" />
                    </UFormField>
                    <UAlert
                        v-if="deductAccount && accountHoldsTooLittle"
                        color="warning"
                        variant="subtle"
                        icon="i-lucide-triangle-alert"
                        title="Not enough in this account"
                        :description="
                            deductAccount.balance_minor > 0
                                ? `Only ${formatMinor(deductAccount.balance_minor, deductAccount.currency)} will be deducted, and the balance will drop to zero.`
                                : 'Nothing will be deducted, because this account is empty.'
                        "
                    />
                </div>
            </template>
            <template #footer>
                <UButton variant="ghost" color="neutral" label="Cancel" @click="purchaseModalOpen = false" />
                <UButton
                    :color="purchaseBlockers.length > 0 ? 'warning' : 'primary'"
                    icon="i-lucide-check"
                    :label="purchaseBlockers.length > 0 ? 'Purchase Anyway' : 'Confirm Purchase'"
                    @click="confirmPurchase"
                />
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
