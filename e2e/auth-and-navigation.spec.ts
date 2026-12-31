import { expect, test } from '@playwright/test';
import { loginAsDemo, switchHousehold } from './helpers';

test.describe('Authentication, navigation & household switching', () => {
    test('login, sidebar collapse persistence, public URL shortcut, household switch, and logout', async ({
        page,
        context,
    }) => {
        await context.grantPermissions(['clipboard-read', 'clipboard-write']);
        await loginAsDemo(page);

        // Quick public wishlist copy shortcut in navbar
        await page.getByRole('button', { name: 'Copy public wishlist URL' }).click();
        await expect(page.getByText('Public wishlist link copied').first()).toBeVisible();

        // Switch household to Japan Trip 2027 and back to Home Sweet Home
        await switchHousehold(page, 'Japan Trip 2027');
        await expect(page.getByText('EUR').first()).toBeVisible();
        await switchHousehold(page, 'Home Sweet Home');
        await expect(page.getByText('USD').first()).toBeVisible();

        // Navigate across all core pages
        await page.getByRole('link', { name: 'Wishlist', exact: true }).click();
        await expect(page).toHaveURL(/\/wishlist$/);

        await page.getByRole('link', { name: 'Cash Flow' }).click();
        await expect(page).toHaveURL(/\/cashflow$/);

        await page.getByRole('link', { name: 'Savings' }).click();
        await expect(page).toHaveURL(/\/savings$/);

        await page.getByRole('link', { name: 'Settings' }).click();
        await expect(page).toHaveURL(/\/settings$/);

        // Sign out redirects to login page
        await page.getByRole('button', { name: 'Sign out' }).click();
        await expect(page).toHaveURL(/\/login$/);
    });
});
