import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { loginAsDemo } from './helpers';

async function expectAccessible(page: Page) {
    const { violations } = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
        .analyze();
    expect(violations.map((v) => ({ id: v.id, nodes: v.nodes.map((n) => n.html) }))).toEqual([]);
}

for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(`Accessibility (${colorScheme})`, () => {
        test.use({ colorScheme, contextOptions: { reducedMotion: 'reduce' } });

        test('guest pages have no detectable WCAG AA violations', async ({ page }) => {
            for (const path of [
                '/',
                '/login',
                '/register',
                '/forgot-password',
                '/reset-password/1/expired',
                '/u/alex',
            ]) {
                await page.goto(path);
                await expectAccessible(page);
            }
        });

        test('household pages have no detectable WCAG AA violations', async ({ page }) => {
            await loginAsDemo(page);
            for (const path of ['/dashboard', '/cashflow', '/savings', '/settings', '/wishlist']) {
                await page.goto(path);
                await expectAccessible(page);
            }
            await page.getByRole('button', { name: 'Expand all' }).click();
            await page
                .getByRole('button', { name: /show item details/i })
                .first()
                .click();
            await expectAccessible(page);
        });
    });
}

test('wishlist groups can be reordered with the keyboard', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/wishlist');

    const actions = page.getByRole('button', { name: /^Group actions for/ });
    const label = (await actions.first().getAttribute('aria-label'))!;

    const moveWithKeyboard = async (item: string, position: number) => {
        await page.getByRole('button', { name: label }).focus();
        await page.keyboard.press('Enter');
        await page.getByRole('menuitem', { name: item }).focus();
        await Promise.all([
            page.waitForResponse((r) => r.url().endsWith('/wishlist/groups/reorder')),
            page.keyboard.press('Enter'),
        ]);
        await expect(page.getByRole('status').filter({ hasText: `moved to position ${position} of` })).toHaveCount(1);
        await expect(page.getByRole('button', { name: label })).toBeFocused();
        await page.reload();
        await expect(actions.nth(position - 1)).toHaveAccessibleName(label);
    };

    await moveWithKeyboard('Move down', 2);
    await moveWithKeyboard('Move up', 1);
});

test('wishlist item form explains why a product link was rejected', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'Add Item', exact: true }).click();

    await page.getByRole('textbox', { name: 'Product URL' }).fill('ftp://example.com/lamp');
    await page.getByLabel('Item Name').fill('Rejected Link');
    await page.getByLabel('Unit Price').fill('10');
    await page.keyboard.press('Enter');

    await expect(page.getByText('Only http:// and https:// URLs are allowed')).toBeVisible();
    await expect(page.getByRole('textbox', { name: 'Product URL' })).toHaveAttribute('aria-invalid', 'true');
});
