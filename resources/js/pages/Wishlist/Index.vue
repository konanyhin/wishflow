<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import type { DropdownMenuItem } from '@nuxt/ui';
import { useLocalStorage } from '@vueuse/core';
import { moveArrayElement, useSortable } from '@vueuse/integrations/useSortable';
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue';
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
        nextTick(() => {
            router.post(
                '/wishlist/groups/reorder',
                { group_ids: orderedGroups.value.map((g) => g.id) },
                { preserveScroll: true },
            );
        });
    },
});

// Collapsible group state (persisted in browser localStorage via VueUse)
const collapsedGroups = useLocalStorage<Record<string, boolean>>('wishflow:wishlist:collapsed-groups', {});

function isGroupCollapsed(groupId: string): boolean {
    return Boolean(collapsedGroups.value[groupId]);
}

function toggleGroupCollapsed(groupId: string) {
    collapsedGroups.value = {
        ...collapsedGroups.value,
        [groupId]: !collapsedGroups.value[groupId],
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

function deleteGroup(group: WishlistGroup) {
    if (confirm(`Delete group "${group.name}" and all its items?`)) {
        router.delete(`/wishlist/groups/${group.id}`);
    }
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
                (CURRENCIES as readonly string[]).includes(meta.currency) &&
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
            <div class="flex items-center gap-2 flex-wrap">
                <UButton
                    v-if="orderedGroups.length > 1"
                    size="sm"
                    variant="ghost"
                    color="neutral"
                    :icon="allGroupsCollapsed ? 'i-lucide-chevrons-up-down' : 'i-lucide-chevrons-down-up'"
                    :label="allGroupsCollapsed ? 'Expand all' : 'Collapse all'"
                    @click="toggleAllGroupsCollapsed"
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
        </div>

        <!-- Grouped Sections -->
        <div ref="groupsContainer" class="space-y-6">
            <UCard
                v-for="group in orderedGroups"
                :key="group.id"
                :ui="isGroupCollapsed(group.id) ? { body: 'hidden', header: 'border-b-0' } : undefined"
            >
                <template #header>
                    <div class="flex items-center justify-between gap-3 flex-wrap min-h-9">
                        <div class="flex items-center gap-2 flex-wrap min-w-0">
                            <span
                                class="group-drag-handle inline-flex items-center justify-center p-1 -ml-1 rounded text-muted hover:text-highlighted cursor-grab active:cursor-grabbing"
                                title="Drag to reorder group"
                                aria-label="Drag to reorder group"
                            >
                                <UIcon name="i-lucide-grip-vertical" class="size-4" />
                            </span>
                            <UButton
                                size="xs"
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
                                @click="toggleGroupCollapsed(group.id)"
                            />
                            <button
                                type="button"
                                class="text-base font-semibold text-highlighted hover:text-primary transition-colors text-left"
                                @click="toggleGroupCollapsed(group.id)"
                            >
                                {{ group.name }}
                            </button>
                            <UBadge size="xs" color="neutral" variant="soft" class="tabular-nums">
                                {{ (filteredItemsByGroup.get(group.id) ?? []).length }}
                            </UBadge>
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
                                    <UBadge
                                        v-for="req in unpurchasedDependencies(item)"
                                        :key="req.id"
                                        size="xs"
                                        color="warning"
                                        variant="soft"
                                        icon="i-lucide-link-2"
                                    >
                                        Requires: {{ req.name }}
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

                    <UFormField label="Product Image (optional)" name="image_url">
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
                                        v-for="img in visibleCandidateImages"
                                        :key="img"
                                        type="button"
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

                    <div class="grid grid-cols-2 gap-3">
                        <UFormField label="Group" name="group_id">
                            <USelect v-model="itemForm.group_id" :items="groupOptions" class="w-full" />
                        </UFormField>
                        <UFormField label="For Member" name="assigned_to_id">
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
                                    ? 'warning'
                                    : 'success'
                            "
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
    </AppLayout>
</template>
