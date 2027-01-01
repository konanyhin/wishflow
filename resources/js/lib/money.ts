export const CURRENCIES: string[] = ['USD', 'EUR', 'GBP', 'PLN', 'UAH'];

let currencyDisplayNames: Intl.DisplayNames | null | undefined;

export function currencyName(code: string): string {
    const upper = code.toUpperCase();
    try {
        if (currencyDisplayNames === undefined) {
            currencyDisplayNames =
                typeof Intl !== 'undefined' && 'DisplayNames' in Intl
                    ? new Intl.DisplayNames(['en'], { type: 'currency' })
                    : null;
        }
        const name = currencyDisplayNames?.of(upper);
        if (name && name.toUpperCase() !== upper) {
            return name;
        }
    } catch {
        // Fallback to plain ISO code
    }
    return upper;
}

export function formatCurrencyLabel(code: string): string {
    const upper = code.toUpperCase();
    const name = currencyName(upper);
    return name !== upper ? `${upper} — ${name}` : upper;
}

export function formatMinor(minor: number, currency: string): string {
    const amount = minor / 100;
    try {
        return new Intl.NumberFormat('en-US', {
            style: 'currency',
            currency,
            minimumFractionDigits: 2,
            maximumFractionDigits: 2,
        }).format(amount);
    } catch {
        return `${amount.toFixed(2)} ${currency}`;
    }
}

export function parseToMinor(input: string | number): number {
    if (typeof input === 'number') {
        return Math.round(input * 100);
    }
    const normalized = input.replace(/\s+/g, '').replace(',', '.');
    const parsed = Number.parseFloat(normalized);
    if (Number.isNaN(parsed)) {
        return 0;
    }
    return Math.round(parsed * 100);
}

export function minorToInput(minor: number): string {
    return (minor / 100).toFixed(2);
}

/** Lets a long amount break after its currency code ("UAH 1,250.00"), never inside the number. */
export function wrappable(amount: string): string {
    return amount.replaceAll('\u00a0', ' ');
}
