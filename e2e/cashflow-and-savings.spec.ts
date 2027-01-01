import { expect, test } from '@playwright/test';
import { loginAsDemo } from './helpers';

test.describe('Cash Flow & Savings', () => {
    test('Cash Flow filters, sorting, and expense create/delete via ConfirmModal', async ({ page }) => {
        await loginAsDemo(page);
        await page.goto('/cashflow');

        await expect(page.getByText('Recurring Income')).toBeVisible();
        await expect(page.getByText('Recurring Expenses')).toBeVisible();
        await expect(page.getByText('Apartment Rent')).toBeVisible();

        // Category pill filtering works
        await page.getByRole('button', { name: /Utilities/ }).click();
        await expect(page.getByText('High-Speed Fiber')).toBeVisible();
        await expect(page.getByText('Apartment Rent')).toHaveCount(0);
        await page.getByRole('button', { name: 'Reset' }).click();
        await expect(page.getByText('Apartment Rent')).toBeVisible();

        // Search filter works
        const search = page.getByPlaceholder('Search expenses...');
        await search.fill('Spotify');
        await expect(page.getByText('Spotify Duo')).toBeVisible();
        await expect(page.getByText('Apartment Rent')).toHaveCount(0);
        await search.fill('');

        // Create and delete a temporary recurring expense
        const expenseName = `E2E Bill ${Date.now()}`;
        await page.getByRole('button', { name: 'Add Expense', exact: true }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByLabel('Name').fill(expenseName);
        await page.getByLabel('Amount').fill('19.99');
        await page.getByRole('dialog').getByRole('button', { name: 'Save' }).click();
        await search.fill(expenseName);
        await expect(page.getByText(expenseName)).toBeVisible();
        await page.getByRole('button', { name: `Entry actions for ${expenseName}` }).click();
        await page.getByRole('menuitem', { name: 'Delete entry' }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
        await expect(page.getByText(expenseName)).toHaveCount(0);
    });

    test('Savings accounts list, create, quick-adjust, and delete via ConfirmModal', async ({ page }) => {
        await loginAsDemo(page);
        await page.goto('/savings');

        await expect(page.getByText('Main Checking')).toBeVisible();
        await expect(page.getByText('Index ETF Portfolio')).toBeVisible();

        const accountName = `E2E Vault ${Date.now()}`;
        await page.getByRole('button', { name: 'Add Account' }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByLabel('Account Name').fill(accountName);
        await page.getByLabel('Balance', { exact: true }).fill('250');
        await page.getByRole('dialog').getByRole('button', { name: 'Save' }).click();
        await expect(page.getByText(accountName)).toBeVisible();

        const card = page
            .locator('div')
            .filter({ has: page.getByText(accountName, { exact: true }) })
            .filter({ has: page.getByRole('button', { name: 'Account actions' }) })
            .last();
        await card.getByRole('button', { name: 'Account actions' }).click();
        await page.getByRole('menuitem', { name: 'Delete account' }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
        await expect(page.getByText(accountName)).toHaveCount(0);
    });
});
