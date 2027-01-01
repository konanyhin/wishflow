import { createHmac } from 'node:crypto';
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { DEMO_EMAIL, DEMO_PASSWORD, loginAsDemo } from './helpers';

function authenticatorCode(key: string, stepOffset = 0) {
    const bits = (key.match(/[A-Z2-7]/g) ?? [])
        .map((char) => 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567'.indexOf(char).toString(2).padStart(5, '0'))
        .join('');
    const secret = Buffer.from((bits.match(/.{8}/g) ?? []).map((byte) => Number.parseInt(byte, 2)));
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000) + stepOffset));
    const digest = createHmac('sha1', secret).update(counter).digest();
    const offset = digest[digest.length - 1]! & 15;
    return String((digest.readUInt32BE(offset) & 0x7fffffff) % 1_000_000).padStart(6, '0');
}

test('Two-factor setup and sign-in take the whole code in one field', async ({ page, browser }) => {
    await loginAsDemo(page);
    await page.goto('/settings');
    await page.getByRole('tab', { name: 'Account' }).click();
    await page.getByRole('button', { name: 'Enable Two-Factor Auth' }).click();
    const key = await page.getByLabel('Setup key', { exact: true }).inputValue();
    await page.getByLabel('Authentication Code').fill(authenticatorCode(key, -1));
    await expect(page.getByRole('button', { name: 'Disable Two-Factor Auth' })).toBeVisible();

    try {
        const context = await browser.newContext();
        const visitor = await context.newPage();
        await visitor.goto('/login');
        await visitor.locator('input[type="email"]').fill(DEMO_EMAIL);
        await visitor.locator('input[type="password"]').fill(DEMO_PASSWORD);
        await visitor.getByRole('button', { name: /sign in/i }).click();
        await visitor.waitForURL('**/two-factor-challenge');

        const code = visitor.getByLabel('Authentication Code');
        await expect(code).toHaveCount(1);
        await expect(code).toHaveAttribute('autocomplete', 'one-time-code');
        // Bitwarden in Firefox finds the field only by this name.
        await expect(code).toHaveAttribute('name', 'totp');
        await expect(code).toBeFocused();

        await visitor.keyboard.type('12a3');
        await expect(code).toHaveValue('123');
        const { violations } = await new AxeBuilder({ page: visitor }).withTags(['wcag2a', 'wcag2aa']).analyze();
        expect(violations).toEqual([]);

        await code.fill('000000');
        await expect(visitor.getByText('code was invalid')).toBeVisible();
        await expect(visitor.getByText('Each code works only once')).toBeVisible();
        await expect(code).toHaveValue('');

        await code.fill(authenticatorCode(key));
        await visitor.waitForURL('**/dashboard');
        await context.close();
    } finally {
        await page.getByRole('button', { name: 'Disable Two-Factor Auth' }).click();
        await page.getByRole('dialog').getByRole('button', { name: 'Disable 2FA' }).click();
        await expect(page.getByRole('button', { name: 'Enable Two-Factor Auth' })).toBeVisible();
    }
});
