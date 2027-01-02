import { expect, test } from '@playwright/test';
import { checkTargets, currentPlan, describeTarget, type GroupTarget } from '../resources/js/lib/timeline';
import type { DashboardSummary, WaterfallItem, WishlistGroup } from '../resources/js/types';
import { loginAsDemo } from './helpers';

const TODAY = '2027-01-01';
const IN_A_YEAR = '2028-01-01';

function group(id: string, targetDate: string | null, priority: WishlistGroup['priority'] = 'must_have') {
    return { id, name: id, priority, target_date: targetDate } as WishlistGroup;
}

function item(groupId: string, total: number, priority: WaterfallItem['priority'] = 'must_have') {
    return { group_id: groupId, total_base_minor: total, priority } as WaterfallItem;
}

function summary(surplus: number, waterfall: WaterfallItem[], saved = 0, debt = 0) {
    return {
        total_saved_minor: saved,
        debt_minor: debt,
        monthly_surplus_minor: surplus,
        waterfall,
    } as DashboardSummary;
}

function describe(target: GroupTarget) {
    return describeTarget(target, (minor) => `$${minor / 100}`);
}

test.describe('Target date check', () => {
    const office = [group('office', IN_A_YEAR)];

    test('says when a group is funded, on track, or late', () => {
        const check = (surplus: number, saved = 0) =>
            checkTargets(office, summary(surplus, [item('office', 120_000)], saved), currentPlan, TODAY)[0];

        expect(check(5_000, 120_000).status).toBe('funded');
        expect(check(20_000).status).toBe('on_track');

        const late = check(5_000);
        expect(late.status).toBe('late');
        expect(describe(late)).toBe('Save $51 more a month to make it. On your current plan, ready in ~24 mo.');
    });

    test('saving the extra amount it asks for is always enough', () => {
        for (const surplus of [-7_777, 0, 5_000]) {
            const figures = summary(surplus, [item('office', 123_457)]);
            const { extraMinor } = checkTargets(office, figures, currentPlan, TODAY)[0];
            const plan = { ...currentPlan, extraMonthlyMinor: extraMinor };
            expect(checkTargets(office, figures, plan, TODAY)[0].status).toBe('on_track');
        }
    });

    test('explains a missing surplus and a date that has passed', () => {
        const check = (surplus: number, today: string) =>
            checkTargets(office, summary(surplus, [item('office', 120_000)]), currentPlan, today)[0];

        expect(describe(check(0, TODAY))).toBe('Nothing is left over each month. Save $101 more a month to make it.');
        expect(describe(check(-1_000, TODAY))).toContain('Save $111 more a month');
        expect(describe(check(10_000, IN_A_YEAR))).toBe('This date has passed. On your current plan, ready in ~12 mo.');
        expect(describe(check(0, '2028-02-01'))).toBe(
            'This date has passed, and nothing is left over each month to save.',
        );
    });

    test('asks for one amount when less than a month is left', () => {
        const figures = summary(0, [item('office', 120_000)], 20_000);
        expect(describe(checkTargets(office, figures, currentPlan, '2027-12-25')[0])).toContain(
            'Save $1000 more by then',
        );
    });

    test('counts debt and everything ahead of the group, and follows the simulator', () => {
        const groups = [group('first', null), group('second', IN_A_YEAR, 'optional')];
        const figures = summary(10_000, [item('first', 60_000), item('second', 50_000, 'optional')], 0, 60_000);

        const targets = checkTargets(groups, figures, currentPlan, TODAY);
        expect(targets.map((target) => [target.group.id, target.status])).toEqual([['second', 'late']]);

        const withoutDebt = { ...currentPlan, includeDebt: false };
        expect(checkTargets(groups, figures, withoutDebt, TODAY)[0].status).toBe('on_track');
        expect(checkTargets(groups, figures, { ...currentPlan, includeOptional: false }, TODAY)).toEqual([]);
    });
});

test('a group shows its target status on the wishlist and the dashboard', async ({ page }) => {
    await loginAsDemo(page);
    const groupName = `E2E Target ${Date.now()}`;
    const dialog = page.getByRole('dialog');
    const nextYear = new Date().getFullYear() + 1;

    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'New Group' }).click();
    await dialog.getByLabel('Name').fill(groupName);
    await dialog.getByLabel('Target Date').fill(`${nextYear}-06-15`);
    await dialog.getByRole('button', { name: /save|create/i }).click();
    await expect(dialog).toHaveCount(0);

    const card = page
        .locator('[data-slot="root"]')
        .filter({ has: page.getByRole('heading', { name: groupName }) })
        .last();
    await card.getByRole('button', { name: 'Add item to group' }).click();
    await dialog.getByLabel('Name').fill(`${groupName} boat`);
    await dialog.getByLabel('Unit Price').fill('900000.00');
    await dialog.getByRole('button', { name: 'Save' }).click();
    await expect(dialog).toHaveCount(0);

    await expect(card.getByText('Late', { exact: true })).toBeVisible();
    await expect(card.getByText(/more a month to make it/)).toBeVisible();

    await page.goto('/dashboard');
    const row = page.getByRole('listitem').filter({ hasText: groupName }).filter({ hasText: 'On your current plan' });
    await expect(row.getByText('Late', { exact: true })).toBeVisible();
    const before = await row.getByText(/more a month/).textContent();
    await page.getByRole('slider', { name: 'Extra monthly savings' }).press('End');
    await expect(row.getByText(/more a month/)).not.toHaveText(before ?? '');

    await page.goto('/wishlist');
    await page.getByRole('button', { name: `Group actions for ${groupName}` }).click();
    await page.getByRole('menuitem', { name: /delete/i }).click();
    await dialog.getByRole('button', { name: /delete/i }).click();
    await expect(page.getByRole('heading', { name: groupName })).toHaveCount(0);
});
