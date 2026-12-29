export const CURRENCIES: string[] = ['PLN', 'USD', 'EUR', 'UAH', 'GBP'];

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
