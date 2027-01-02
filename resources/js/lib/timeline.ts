import type { DashboardSummary, WaterfallItem, WishlistGroup } from '@/types';

export interface SimulatorOptions {
    includeOptional: boolean;
    includeDebt: boolean;
    extraMonthlyMinor: number;
}

export interface TimelineItem extends WaterfallItem {
    /** What still has to be saved before this item is affordable, including everything ahead of it. */
    needed_minor: number;
}

export type TargetStatus = 'funded' | 'on_track' | 'late' | 'no_surplus' | 'past';

export interface GroupTarget {
    group: WishlistGroup;
    date: string;
    status: TargetStatus;
    etaMonths: number | null;
    /** Extra savings that would make the date: each month, or once when less than a month is left. */
    extraMinor: number;
    isExtraMonthly: boolean;
}

export const currentPlan: SimulatorOptions = { includeOptional: true, includeDebt: true, extraMonthlyMinor: 0 };

const DAYS_PER_MONTH = 365.25 / 12;
const MS_PER_DAY = 86_400_000;

export function simulateTimeline(summary: DashboardSummary, options: SimulatorOptions): TimelineItem[] {
    const debt = options.includeDebt ? summary.debt_minor : 0;
    const surplus = summary.monthly_surplus_minor + options.extraMonthlyMinor;
    let remainingSavings = Math.max(0, summary.total_saved_minor - debt);
    let cumulativeShortfall = Math.max(0, debt - summary.total_saved_minor);

    return summary.waterfall
        .filter((item) => options.includeOptional || item.priority === 'must_have')
        .map((item) => {
            const funded = Math.min(remainingSavings, item.total_base_minor);
            remainingSavings = Math.max(0, remainingSavings - funded);
            const shortfall = Math.max(0, item.total_base_minor - funded);
            cumulativeShortfall += shortfall;
            const needed = shortfall === 0 ? 0 : cumulativeShortfall;

            return {
                ...item,
                funded_minor: funded,
                funding_percent:
                    item.total_base_minor <= 0
                        ? 100
                        : Math.min(100, Math.round((funded * 100) / item.total_base_minor)),
                eta_months: etaMonths(needed, surplus),
                needed_minor: needed,
            };
        });
}

/** Checks each group that has a target date and something left to buy. `today` is a YYYY-MM-DD date. */
export function checkTargets(
    groups: WishlistGroup[],
    summary: DashboardSummary,
    options: SimulatorOptions,
    today: string,
): GroupTarget[] {
    const timeline = simulateTimeline(summary, options);
    const surplus = summary.monthly_surplus_minor + options.extraMonthlyMinor;

    return groups.flatMap((group) => {
        const items = timeline.filter((item) => item.group_id === group.id);
        const isExcluded = group.priority === 'optional' && !options.includeOptional;
        if (!group.target_date || isExcluded || items.length === 0) return [];

        const date = group.target_date.slice(0, 10);
        const needed = Math.max(...items.map((item) => item.needed_minor));
        const monthsLeft = (Date.parse(date) - Date.parse(today)) / MS_PER_DAY / DAYS_PER_MONTH;
        const isExtraMonthly = monthsLeft >= 1;
        const missing = Math.max(0, needed - surplus * Math.max(0, monthsLeft));

        return [
            {
                group,
                date,
                status: targetStatus(needed, surplus, monthsLeft),
                etaMonths: etaMonths(needed, surplus),
                // Rounded up to a whole unit, so saving the amount shown is always enough.
                extraMinor: Math.ceil(missing / (isExtraMonthly ? monthsLeft : 1) / 100) * 100,
                isExtraMonthly,
            },
        ];
    });
}

function targetStatus(needed: number, surplus: number, monthsLeft: number): TargetStatus {
    if (needed === 0) return 'funded';
    if (monthsLeft <= 0) return 'past';
    if (surplus <= 0) return 'no_surplus';
    return needed <= surplus * monthsLeft ? 'on_track' : 'late';
}

function etaMonths(needed: number, surplus: number): number | null {
    if (needed === 0) return 0;
    return surplus > 0 ? Math.round((needed / surplus) * 10) / 10 : null;
}

export function describeTarget(target: GroupTarget, format: (minor: number) => string): string {
    const ready = `ready in ~${target.etaMonths} mo`;
    const extra = `Save ${format(target.extraMinor)} more ${target.isExtraMonthly ? 'a month' : 'by then'} to make it`;

    switch (target.status) {
        case 'funded':
            return 'Your savings cover everything planned';
        case 'on_track':
            return `On your current plan, ${ready}`;
        case 'late':
            return `${extra}. On your current plan, ${ready}.`;
        case 'no_surplus':
            return `Nothing is left over each month. ${extra}.`;
        case 'past':
            return target.etaMonths === null
                ? 'This date has passed, and nothing is left over each month to save.'
                : `This date has passed. On your current plan, ${ready}.`;
    }
}

const targetDateFormat = new Intl.DateTimeFormat('en-US', {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    timeZone: 'UTC',
});

export function formatTargetDate(date: string): string {
    return targetDateFormat.format(new Date(`${date.slice(0, 10)}T00:00:00Z`));
}

/** Today in the user's own time zone. */
export function localToday(): string {
    const now = new Date();
    const pad = (value: number) => String(value).padStart(2, '0');
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}
