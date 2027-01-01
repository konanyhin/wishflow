import { expect, test } from '@playwright/test';
import { DEMO_PASSWORD, loginAsDemo } from './helpers';

test('an owner creates a reset link and the member chooses a new password', async ({ page, browser }) => {
    await loginAsDemo(page);
    await page.goto('/settings');
    await page.getByRole('button', { name: 'Member actions for Maya Lin' }).click();
    await page.getByRole('menuitem', { name: 'Reset password' }).click();
    await page.getByRole('button', { name: 'Create Link' }).click();
    const link = await page.getByRole('textbox', { name: 'Password reset link' }).inputValue();

    const memberPage = await (await browser.newContext()).newPage();
    await memberPage.goto(link);
    await expect(memberPage.getByLabel('Email')).toHaveValue('maya@example.com');
    await memberPage.getByLabel('New Password', { exact: true }).fill(DEMO_PASSWORD);
    await memberPage.getByLabel('Repeat new password').fill(DEMO_PASSWORD);
    await memberPage.getByRole('button', { name: 'Change password' }).click();
    await expect(memberPage.getByRole('status')).toContainText('Your password has been changed');

    await memberPage.goto(link);
    await expect(memberPage.getByRole('heading', { name: 'This link no longer works' })).toBeVisible();
});
