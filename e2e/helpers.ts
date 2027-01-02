import { expect, type Page } from '@playwright/test';

export const DEMO_EMAIL = 'test@example.com';
export const DEMO_PASSWORD = 'password';

export async function loginAsDemo(page: Page, email = DEMO_EMAIL) {
    await page.goto('/login');
    await page.locator('input[type="email"]').fill(email);
    await page.locator('input[type="password"]').fill(DEMO_PASSWORD);
    await page.getByRole('button', { name: /sign in/i }).click();
    await page.waitForURL('**/dashboard');
    await expect(page.getByText('Financial Overview')).toBeVisible();
}

export async function switchHousehold(page: Page, householdName: string) {
    // A profile picture request still running would save the old session again and undo the switch.
    await page.waitForLoadState('networkidle');
    const switcher = page.getByRole('button', { name: /Home Sweet Home|Japan Trip 2027|Maya's Studio/ }).first();
    await switcher.click();
    await page.getByRole('menuitemcheckbox', { name: householdName }).click();
    // The switcher shows the new household only once the server has switched.
    await expect(page.getByRole('button', { name: householdName }).first()).toBeVisible();
}
