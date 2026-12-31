import { expect, test } from '@playwright/test';
import { loginAsDemo, switchHousehold } from './helpers';

test.describe('Settings — Household & Account', () => {
    test('Household settings shows currency help popovers, FX info, and hides rate override from non-owners', async ({
        page,
    }) => {
        await loginAsDemo(page);
        await page.goto('/settings');

        // Household tab is active by default
        await expect(page.getByText('Household Currencies & Name')).toBeVisible();
        await expect(page.getByText('Currencies & Exchange Rates')).toBeVisible();
        await expect(page.getByText(/ExchangeRate-API Open/i)).toBeVisible();

        // Currency help ? button opens popover
        await page.getByRole('button', { name: 'What is Base currency?', exact: true }).click();
        await expect(page.getByText('Base Currency')).toBeVisible();

        // Owner sees Pin or override a rate form
        await expect(page.getByText('Pin or override a rate')).toBeVisible();

        // Switch to Maya's Studio where Alex is a Member (not Owner)
        await switchHousehold(page, "Maya's Studio");
        await page.goto('/settings');
        await expect(page.getByText('Pin or override a rate')).toHaveCount(0);

        // Switch back to Home Sweet Home
        await switchHousehold(page, 'Home Sweet Home');
    });

    test('Account settings tab shows Profile, Public Gift Wishlist, Password, and 2FA setup with UPinInput', async ({
        page,
    }) => {
        await loginAsDemo(page);
        await page.goto('/settings');

        await page.getByRole('tab', { name: 'Account' }).click();
        await expect(page.getByText('Profile & Avatar')).toBeVisible();
        await expect(page.getByText('Public Gift Wishlist')).toBeVisible();
        await expect(page.getByText('Change Password')).toBeVisible();
        await expect(page.getByText('Two-Factor Authentication (TOTP)')).toBeVisible();

        // Initiate 2FA setup and verify QR code + 6-digit PIN inputs render
        await page.getByRole('button', { name: 'Enable Two-Factor Auth' }).click();
        await expect(page.getByText('Scan this QR code with your authenticator app')).toBeVisible();
        await expect(page.locator('input[autocomplete="one-time-code"]')).toHaveCount(6);
    });
});
