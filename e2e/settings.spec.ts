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

        // Owner sees Pin or Override a Rate form
        await expect(page.getByText('Pin or Override a Rate')).toBeVisible();

        // Switch to Maya's Studio where Alex is a Member (not Owner)
        await switchHousehold(page, "Maya's Studio");
        await page.goto('/settings');
        await expect(page.getByText('Pin or Override a Rate')).toHaveCount(0);

        // Switch back to Home Sweet Home
        await switchHousehold(page, 'Home Sweet Home');
    });

    test('changing the base currency converts the debt', async ({ page }) => {
        await loginAsDemo(page);
        await page.goto('/settings');
        const base = page.getByRole('button', { name: 'Base What is Base currency?', exact: true });
        const original = (await base.innerText()).slice(0, 3);

        for (const [from, to] of [
            [original, 'CHF'],
            ['CHF', original],
        ]) {
            await base.click();
            await page.getByPlaceholder(/search/i).fill(to);
            await page.getByRole('option', { name: to }).first().click();
            await page.getByRole('button', { name: 'Save Household' }).click();
            await expect(
                page.getByText(new RegExp(`^Debt converted from [\\d.]+ ${from} to [\\d.]+ ${to}$`)).first(),
            ).toBeVisible();
        }
    });

    test('a member can leave after confirming, and an owner cannot', async ({ page }) => {
        await loginAsDemo(page);
        await page.goto('/settings');
        await expect(page.getByRole('button', { name: 'Delete Household' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Leave Household' })).toHaveCount(0);

        await switchHousehold(page, "Maya's Studio");
        await page.goto('/settings');
        await page.getByRole('button', { name: 'Leave Household' }).click();
        const dialog = page.getByRole('dialog');
        await expect(dialog).toContainText('you cannot rejoin with this account');
        await expect(dialog).toContainText('You will switch to another household you belong to.');

        // The demo data is shared with other tests, so the request is checked but not sent.
        let leaveRequest = '';
        await page.route('**/membership', (route) => {
            leaveRequest = `${route.request().method()} ${new URL(route.request().url()).pathname}`;
            return route.abort();
        });
        await dialog.getByRole('button', { name: 'Leave', exact: true }).click();
        await expect.poll(() => leaveRequest).toMatch(/^DELETE \/settings\/households\/[\w-]+\/membership$/);
        await switchHousehold(page, 'Home Sweet Home');
    });

    test('an owner can hand the household over, and get it back', async ({ page, browser }) => {
        const handOver = async (owner: typeof page, name: string) => {
            await owner.goto('/settings');
            await owner.getByRole('button', { name: `Member actions for ${name}` }).click();
            await owner.getByRole('menuitem', { name: 'Make owner' }).click();
            await expect(owner.getByRole('dialog')).toContainText(`only ${name} can undo this`);
            await owner.getByRole('dialog').getByRole('button', { name: 'Make Owner' }).click();
            await expect(owner.getByText(`${name} is now the owner`).first()).toBeVisible();
            await expect(owner.getByRole('button', { name: 'Leave Household' })).toBeVisible();
        };

        await loginAsDemo(page);
        await switchHousehold(page, 'Japan Trip 2027');
        await handOver(page, 'Maya Lin');

        const mayaContext = await browser.newContext();
        const maya = await mayaContext.newPage();
        await loginAsDemo(maya, 'maya@example.com');
        await switchHousehold(maya, 'Japan Trip 2027');
        await handOver(maya, 'Alex Mercer');
        await mayaContext.close();

        await switchHousehold(page, 'Home Sweet Home');
    });

    test('Account settings tab shows Profile, Public Gift Wishlist, Password, and 2FA setup', async ({ page }) => {
        await loginAsDemo(page);
        await page.goto('/settings');

        await page.getByRole('tab', { name: 'Account' }).click();
        await expect(page.getByText('Profile & Avatar')).toBeVisible();
        await expect(page.getByText('Public Gift Wishlist')).toBeVisible();
        await expect(page.getByText('Change Password')).toBeVisible();
        await expect(page.getByText('Two-Factor Authentication (TOTP)')).toBeVisible();

        // Initiate 2FA setup and verify QR code + code field render
        await page.getByRole('button', { name: 'Enable Two-Factor Auth' }).click();
        await expect(page.getByText('Scan this QR code with your authenticator app')).toBeVisible();
        await expect(page.getByLabel('Authentication Code')).toHaveAttribute('autocomplete', 'one-time-code');
    });
});
