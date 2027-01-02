import { expect, test } from '@playwright/test';
import { loginAsDemo } from './helpers';

test.describe('Wishlist management', () => {
    test('groups start collapsed, search & status tabs work, and group + item CRUD uses ConfirmModal', async ({
        page,
    }) => {
        await loginAsDemo(page);
        await page.goto('/wishlist');

        // Seeded groups are visible and start collapsed on first visit
        await expect(page.getByText('Home Office Upgrade')).toBeVisible();
        await expect(page.getByText('Standing Desk Frame')).toBeHidden();

        // Expand first group to reveal items and prerequisite badges
        await page.getByText('Home Office Upgrade').click();
        await expect(page.getByText('Standing Desk Frame')).toBeVisible();
        await expect(page.getByText('27" 4K USB-C Monitor')).toBeVisible();

        // Status filter: Purchased shows Ergonomic Mesh Chair
        await page.getByRole('tab', { name: 'Purchased', exact: true }).click();
        await expect(page.getByText('Ergonomic Mesh Chair')).toBeVisible();
        await page.getByRole('tab', { name: 'Planned', exact: true }).click();

        // Create a temporary group
        const groupName = `E2E Group ${Date.now()}`;
        await page.getByRole('button', { name: 'New Group' }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByRole('dialog').locator('input').first().fill(groupName);
        await page
            .getByRole('dialog')
            .getByRole('button', { name: /save|create/i })
            .click();
        await expect(page.getByText(groupName)).toBeVisible();

        // Create a temporary item inside the new group
        const itemName = `E2E Item ${Date.now()}`;
        const groupCard = page
            .locator('div')
            .filter({ has: page.getByText(groupName, { exact: true }) })
            .filter({ has: page.getByRole('button', { name: 'Add item to group' }) })
            .last();
        await groupCard.getByRole('button', { name: 'Add item to group' }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByLabel('Name').fill(itemName);
        await page.getByLabel('Unit Price').fill('42.50');
        await page.getByRole('dialog').getByRole('button', { name: /save/i }).click();
        await expect(page.getByRole('dialog')).toHaveCount(0);

        // Expand new group if collapsed and verify item appears
        if (!(await page.getByText(itemName).isVisible())) {
            await page.getByRole('button', { name: groupName, exact: true }).click();
        }
        await expect(page.getByText(itemName)).toBeVisible();

        // Delete the temporary group via group menu -> ConfirmModal (no native window.confirm)
        const groupMenuBtn = groupCard.getByRole('button', { name: 'Group actions' });
        await groupMenuBtn.click();
        await page.getByRole('menuitem', { name: /delete group/i }).click();
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
        await expect(page.getByText(groupName)).toHaveCount(0);
    });
});

test('a required item shows where it is and leads to it', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'Living Room Refresh', exact: true }).click();
    await page.getByRole('button', { name: 'Dolby Atmos Soundbar', exact: true }).click();

    await page.getByRole('button', { name: '65" OLED TV', exact: true }).last().click();
    const popover = page.getByRole('dialog');
    await expect(popover).toContainText('Living Room Refresh');
    await expect(popover).toContainText('Planned');

    await popover.getByRole('button', { name: 'Show in Wishlist' }).click();
    await expect(popover).toHaveCount(0);
    await expect(page.getByRole('button', { name: '65" OLED TV', exact: true }).first()).toBeFocused();
});

test('required items are listed by group, with the current group first', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'Add Item' }).first().click();
    const form = page.getByRole('dialog');
    await form.getByLabel('Required Items').click();

    const groups = page.getByRole('listbox').getByRole('group');
    await expect(groups).toHaveCount(2);
    await expect(groups.nth(0)).toContainText('Home Office Upgrade');
    await expect(groups.nth(0).getByRole('option', { name: 'Standing Desk Frame' })).toBeVisible();
    await expect(groups.nth(1)).toContainText('Other Groups');
    await expect(groups.nth(1).getByRole('option', { name: '65" OLED TV' })).toBeAttached();
    await expect(groups.nth(1).getByRole('option', { name: 'Standing Desk Frame' })).toHaveCount(0);
});

test('a purchase warns when the account holds too little, and undoing it returns the money', async ({ page }) => {
    await loginAsDemo(page);
    const accountName = `E2E Account ${Date.now()}`;
    await page.goto('/savings');
    await page.getByRole('button', { name: 'Add Account' }).first().click();
    await page.getByRole('dialog').getByLabel('Account Name').fill(accountName);
    await page.getByRole('dialog').getByLabel('Balance').fill('10.00');
    await page.getByRole('dialog').getByRole('button', { name: 'Save' }).click();
    await expect(page.getByText(accountName).first()).toBeVisible();

    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'Home Office Upgrade', exact: true }).click();
    await page.getByRole('button', { name: 'Toggle purchased: Standing Desk Frame' }).click();
    const dialog = page.getByRole('dialog');
    await expect(dialog.getByText('Not enough in this account')).toHaveCount(0);
    await dialog.getByLabel('Deduct From Savings').click();
    await page.getByRole('option', { name: accountName }).click();
    await expect(dialog.getByText('Not enough in this account')).toBeVisible();
    await dialog.getByRole('button', { name: /Confirm Purchase|Purchase Anyway/ }).click();
    await expect(dialog).toHaveCount(0);

    await page.getByRole('tab', { name: 'Purchased', exact: true }).click();
    await page.getByRole('button', { name: 'Toggle purchased: Standing Desk Frame' }).click();
    await expect(page.getByText(new RegExp(`^Returned 10\\.00 \\w+ to ${accountName}$`))).toBeVisible();

    await page.goto('/savings');
    await page.getByRole('button', { name: `Account actions for ${accountName}` }).click();
    await page.getByRole('menuitem', { name: /delete/i }).click();
    await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
    await expect(page.getByText(accountName)).toHaveCount(0);
});

test('an item can be archived, found in its own tab, and restored', async ({ page }) => {
    await loginAsDemo(page);
    await page.goto('/wishlist');
    await page.getByRole('button', { name: 'Home Office Upgrade', exact: true }).click();
    const desk = page.getByRole('button', { name: 'Standing Desk Frame', exact: true }).first();
    const actions = page.getByRole('button', { name: 'Item actions for Standing Desk Frame' });

    await actions.click();
    await page.getByRole('menuitem', { name: 'Archive item' }).click();
    await expect(desk).toHaveCount(0);

    // An item that requires it says where it went.
    await page.getByRole('button', { name: '27" 4K USB-C Monitor', exact: true }).first().click();
    await page.getByRole('button', { name: 'Standing Desk Frame', exact: true }).click();
    await expect(page.getByRole('dialog')).toContainText('Archived');
    await page.keyboard.press('Escape');

    await page.getByRole('tab', { name: 'Archived', exact: true }).click();
    await expect(desk).toBeVisible();
    await expect(page.getByRole('button', { name: /^Toggle purchased/ })).toHaveCount(0);
    await actions.click();
    await expect(page.getByRole('menuitem', { name: 'Mark as purchased' })).toHaveCount(0);
    await page.getByRole('menuitem', { name: 'Restore item' }).click();
    await expect(desk).toHaveCount(0);

    await page.getByRole('tab', { name: 'Planned', exact: true }).click();
    await expect(desk).toBeVisible();
});
