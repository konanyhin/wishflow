import { expect, test } from '@playwright/test';

test.describe('Guest landing & public wishlist', () => {
    test('landing page renders for guests and dashboard redirects to login', async ({ page }) => {
        await page.goto('/');
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        await expect(page.getByRole('link', { name: /sign in/i }).first()).toBeVisible();

        await page.goto('/dashboard');
        await expect(page).toHaveURL(/\/login$/);
    });

    test('public wishlist shows public items, prerequisites, sorting, and details modal', async ({ page }) => {
        await page.goto('/u/alex');
        await expect(page.getByText('Standing Desk Frame')).toBeVisible();
        await expect(page.getByText('Espresso Burr Grinder')).toBeVisible();

        // Private / purchased / archived items are never exposed
        await expect(page.getByText('Smart Floor Lamp')).toHaveCount(0);
        await expect(page.getByText('Ergonomic Mesh Chair')).toHaveCount(0);
        await expect(page.getByText('Mechanical Keycap Set')).toHaveCount(0);

        // Prerequisite indicator is visible on dependent item
        await expect(page.getByText('Requires 1')).toBeVisible();

        // Two items that need the same desk share one card, and its dialog lists all three
        await expect(page.getByText('27" 4K USB-C Monitor')).toHaveCount(0);
        await page.getByRole('button', { name: 'View 3 Items: 2 Gifts + Standing Desk Frame' }).click();
        const bundle = page.getByRole('dialog', { name: '2 Gifts + Standing Desk Frame' });
        await expect(bundle.getByRole('listitem')).toHaveCount(3);
        await expect(bundle.getByText('27" 4K USB-C Monitor')).toBeVisible();
        await expect(bundle.getByText('Clamp-On Desk Drawer')).toBeVisible();
        await expect(bundle.getByText('Needed for 2 items')).toBeVisible();
        await expect(bundle.getByText('$1,606.00')).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(bundle).toBeHidden();

        // Open item details modal
        await page
            .getByRole('button', { name: /^Details for/ })
            .first()
            .click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.keyboard.press('Escape');

        // Unknown username returns 404
        const missing = await page.goto('/u/definitely-not-a-real-user-404');
        expect(missing?.status()).toBe(404);
    });
});
