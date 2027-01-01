import { expect, test } from '@playwright/test';
import { loginAsDemo } from './helpers';

test('saving shows one confirmation each time', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/settings');
    const confirmation = page.getByRole('listitem').filter({ hasText: 'Household updated' });

    for (let attempt = 0; attempt < 2; attempt++) {
        await page.getByRole('button', { name: 'Save Household' }).click();
        await expect(confirmation).toHaveCount(1);
        await confirmation.getByRole('button', { name: 'Close' }).click();
        await expect(confirmation).toHaveCount(0);
    }
});

test('a confirmation is not shown again on the next page', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/settings');
    await page.getByRole('button', { name: 'Save Household' }).click();
    const confirmation = page.getByRole('listitem').filter({ hasText: 'Household updated' });
    await expect(confirmation).toBeVisible();
    await confirmation.evaluate((toast) => toast.setAttribute('data-shown', ''));

    await page.getByRole('link', { name: 'Savings' }).click();
    await expect(page.getByText('Savings Accounts')).toBeVisible();
    // The same element stays until it times out. A new one would be a repeated toast.
    await expect(page.locator('[data-shown]')).toHaveCount(1);
    await expect(confirmation).toHaveCount(1);
});
