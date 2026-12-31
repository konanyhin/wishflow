import { expect, test } from '@playwright/test';
import { loginAsDemo } from './helpers';

test.describe('Dashboard & Goal Simulator', () => {
    test('displays KPIs with readable Monthly Surplus subtitle, currency toggle, simulator, and debt modal', async ({
        page,
    }) => {
        await loginAsDemo(page);

        // KPI cards & text-based Monthly Surplus subtitle (no raw +income/-expense amounts)
        await expect(page.getByText('Total Saved')).toBeVisible();
        await expect(page.getByText('Remaining to Save')).toBeVisible();
        await expect(page.getByText('Monthly Surplus', { exact: true })).toBeVisible();
        await expect(page.getByText('Available for savings & goals')).toBeVisible();
        await expect(page.getByText('Time to Goal')).toBeVisible();

        // Currency switcher tabs
        await page.getByRole('tab', { name: 'EUR', exact: true }).click();
        await expect(page.locator('main')).toContainText('€');
        await page.getByRole('tab', { name: 'USD', exact: true }).click();
        await expect(page.locator('main')).toContainText('$');

        // Goal Simulator switches
        await expect(page.getByText('Goal Simulator')).toBeVisible();
        const optionalSwitch = page.getByRole('switch', { name: /include optional items/i });
        await optionalSwitch.click();
        await optionalSwitch.click();

        // Debt modal opens and updates cleanly
        await page.getByRole('button', { name: /debt:/i }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByRole('button', { name: 'Cancel' }).click();
        await expect(page.getByRole('dialog')).toHaveCount(0);

        // Waterfall & Activity feed expand/collapse
        const showAllActivity = page.getByRole('button', { name: /show all \(\d+\)/i }).first();
        if (await showAllActivity.isVisible()) {
            await showAllActivity.click();
            await expect(page.getByRole('button', { name: /show less/i }).first()).toBeVisible();
        }
    });
});
