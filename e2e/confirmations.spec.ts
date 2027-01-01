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
