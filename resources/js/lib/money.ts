export const CURRENCIES: string[] = ['USD', 'EUR', 'GBP', 'PLN', 'UAH'];

/** ISO 4217 currencies without a smaller unit. Keep in sync with `ZERO_DECIMAL_CURRENCIES` in `services/finance.rs`. */
const ZERO_DECIMAL_CURRENCIES = new Set(
    'BIF CLP DJF GNF ISK JPY KMF KRW PYG RWF UGX UYI VND VUV XAF XOF XPF'.split(' '),
);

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

function decimalsOf(currency: string): number {
    return ZERO_DECIMAL_CURRENCIES.has(currency.toUpperCase()) ? 0 : 2;
}

/** Amounts are stored in hundredths in every currency, also in those that have no smaller unit. */
export function formatMinor(minor: number, currency: string): string {
    const amount = minor / 100;
    const decimals = decimalsOf(currency);
    try {
        return new Intl.NumberFormat('en-US', {
            style: 'currency',
            currency,
            minimumFractionDigits: decimals,
            maximumFractionDigits: decimals,
        }).format(amount);
    } catch {
        return `${amount.toFixed(decimals)} ${currency}`;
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

export function minorToInput(minor: number, currency: string): string {
    return (minor / 100).toFixed(inputDecimals(currency, minor));
}

/** The `step` and `placeholder` of an amount field that started with `minor`. */
export function amountInputProps(currency: string, minor = 0): { step: string; placeholder: string } {
    return inputDecimals(currency, minor) === 0
        ? { step: '1', placeholder: '0' }
        : { step: '0.01', placeholder: '0.00' };
}

/** An older amount may hold a fraction its currency doesn't have. It stays editable, so that saving doesn't change it. */
function inputDecimals(currency: string, minor: number): number {
    return minor % 100 === 0 ? decimalsOf(currency) : 2;
}

/** Lets a long amount break after its currency code ("UAH 1,250.00"), never inside the number. */
export function wrappable(amount: string): string {
    return amount.replaceAll('\u00a0', ' ');
}
