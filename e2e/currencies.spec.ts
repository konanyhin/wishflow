import { expect, test } from '@playwright/test';

import { loginAsDemo, switchHousehold } from './helpers';

test('yen amounts are shown and entered without decimals', async ({ page }) => {
    await loginAsDemo(page);
    await switchHousehold(page, 'Japan Trip 2027');

    const withDecimals = page.getByText(/¥[\d,]+\.\d/);
    await page.getByRole('tab', { name: 'JPY' }).click();
    await expect(page.getByText(/¥[\d,]+/).first()).toBeVisible();
    await expect(withDecimals).toHaveCount(0);

    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'Expand group' }).click();
    await page.getByRole('button', { name: /Item actions for JR Pass/ }).click();
    await page.getByRole('menuitem', { name: 'View details' }).click();
    await expect(page.getByText('3 × ¥80,000', { exact: true }).first()).toBeVisible();

    await page.goto('/savings');
    await page.getByRole('button', { name: 'Add Account' }).first().click();
    const account = page.getByRole('dialog');
    await account.getByLabel('Account Name').fill('Yen Wallet');
    await account.getByLabel('Currency').click();
    await page.getByRole('option', { name: 'JPY' }).click();
    const balance = account.getByLabel('Balance');
    await balance.fill('1500.5');
    await account.getByRole('button', { name: 'Save' }).click();
    expect(await balance.evaluate((input: HTMLInputElement) => input.validity.stepMismatch)).toBe(true);
    await balance.fill('-20');
    expect(await balance.evaluate((input: HTMLInputElement) => input.validity.valid)).toBe(true);
    await balance.fill('1500');
    await account.getByRole('button', { name: 'Save' }).click();
    await expect(page.getByText('¥1,500', { exact: true })).toBeVisible();

    await page.getByRole('button', { name: 'Deposit or withdraw: Yen Wallet' }).click();
    const adjust = page.getByRole('dialog');
    await adjust.getByLabel('Amount (JPY)').fill('0.5');
    await adjust.getByRole('button', { name: 'Withdraw' }).click();
    await expect(adjust).toBeVisible();
    await adjust.getByLabel('Amount (JPY)').fill('300');
    await adjust.getByRole('button', { name: 'Withdraw' }).click();
    await expect(page.getByText('¥1,200', { exact: true })).toBeVisible();

    await page.getByRole('button', { name: 'Account actions for Yen Wallet' }).click();
    await page.getByRole('menuitem', { name: 'Edit account' }).click();
    await expect(page.getByRole('dialog').getByLabel('Balance')).toHaveValue('1200');

    await page.goto('/dashboard');
    await expect(page.getByText('Adjusted "Yen Wallet" by -300 JPY (now 1200 JPY)')).toBeVisible();
});
