import { formatMinor } from '@/lib/money';
import type { PublicWishlistItem } from '@/types';

/** Gifts that need the same item, such as one delivery for three toys, shown as one entry. */
export interface PublicWishlistBundle {
    id: string;
    name: string;
    /** Gifts first, then the items they share. */
    items: PublicWishlistItem[];
    total_base_minor: number;
    price: string;
}

export interface PublicWishlistEntry {
    id: string;
    name: string;
    total_base_minor: number;
    item?: PublicWishlistItem;
    bundle?: PublicWishlistBundle;
}

/** How many of `items` need the item with this id. */
export function dependentCount(id: string, items: PublicWishlistItem[]): number {
    return items.filter((item) => item.required_items.some((required) => required.id === id)).length;
}

function bundlePrice(items: PublicWishlistItem[], totalBaseMinor: number): string {
    const { currency, base_currency } = items[0]!;
    return items.every((item) => item.currency === currency)
        ? formatMinor(
              items.reduce((sum, item) => sum + item.unit_price_minor * item.quantity, 0),
              currency,
          )
        : `≈ ${formatMinor(totalBaseMinor, base_currency)}`;
}

function createBundle(items: PublicWishlistItem[]): PublicWishlistBundle {
    const shared = items.filter((item) => dependentCount(item.id, items) > 1);
    const gifts = items.filter((item) => !shared.includes(item));
    const total = items.reduce((sum, item) => sum + item.total_base_minor, 0);
    return {
        id: shared[0]!.id,
        name: `${gifts.length} Gifts + ${shared.map((item) => item.name).join(', ')}`,
        items: [...gifts, ...shared],
        total_base_minor: total,
        price: bundlePrice(items, total),
    };
}

/**
 * Puts an item and everything that needs it into one bundle when at least two listed items need it.
 * Bundles with an item in common become one, so no item is listed twice.
 */
export function groupIntoEntries(items: PublicWishlistItem[]): PublicWishlistEntry[] {
    let bundles: Set<PublicWishlistItem>[] = [];
    for (const shared of items) {
        const dependents = items.filter((item) => item.required_items.some((required) => required.id === shared.id));
        if (dependents.length < 2) continue;

        const members = new Set([shared, ...dependents]);
        const overlapping = bundles.filter((bundle) => [...bundle].some((item) => members.has(item)));
        for (const item of overlapping.flatMap((bundle) => [...bundle])) members.add(item);
        bundles = [...bundles.filter((bundle) => !overlapping.includes(bundle)), members];
    }

    const bundled = new Set(bundles.flatMap((bundle) => [...bundle]));
    return [
        ...items
            .filter((item) => !bundled.has(item))
            .map((item) => ({ id: item.id, name: item.name, total_base_minor: item.total_base_minor, item })),
        ...bundles.map((members) => {
            const bundle = createBundle(items.filter((item) => members.has(item)));
            return { id: bundle.id, name: bundle.name, total_base_minor: bundle.total_base_minor, bundle };
        }),
    ];
}
