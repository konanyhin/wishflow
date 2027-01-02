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
        await expect(page.getByText('For savings & goals')).toBeVisible();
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
        const showAllActivity = page.getByRole('button', { name: /show \d+ more/i }).first();
        if (await showAllActivity.isVisible()) {
            await showAllActivity.click();
            await expect(page.getByRole('button', { name: /show less/i }).first()).toBeVisible();
        }
    });

    test('an optional item moves up when a must-have item requires it', async ({ page }) => {
        await loginAsDemo(page);
        const itemName = `E2E Mount ${Date.now()}`;
        await page.goto('/wishlist');
        await page.getByRole('button', { name: 'Add Item' }).first().click();
        const form = page.getByRole('dialog');
        await form.getByLabel('Name').fill(itemName);
        await form.getByLabel('Unit Price').fill('25.00');
        await form.getByLabel('Required Items').click();
        await page.getByRole('option', { name: '65" OLED TV' }).click();
        await page.keyboard.press('Escape');
        await form.getByRole('button', { name: 'Save' }).click();
        await expect(form).toHaveCount(0);

        await page.goto('/dashboard');
        await page.getByRole('switch', { name: /include optional items/i }).click();
        await expect(page.getByText('Smart Floor Lamp')).toHaveCount(0);
        await expect(page.getByText(`Required by ${itemName}`)).toBeVisible();

        await page.goto('/wishlist');
        await page.getByLabel('Search wishlist items').fill(itemName);
        const actions = page.getByRole('button', { name: `Item actions for ${itemName}` });
        if (!(await actions.isVisible())) {
            await page.getByRole('button', { name: 'Home Office Upgrade', exact: true }).click();
        }
        await actions.click();
        await page.getByRole('menuitem', { name: /delete/i }).click();
        await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
        await expect(page.getByText(itemName)).toHaveCount(0);
    });
});
