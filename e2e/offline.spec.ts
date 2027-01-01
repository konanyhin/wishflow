import { expect, test } from '@playwright/test';
import { loginAsDemo } from './helpers';

test('the app loads fonts and icons without contacting other hosts', async ({ page, baseURL }) => {
    const externalRequests: string[] = [];
    page.on('request', (request) => {
        const url = new URL(request.url());
        if (url.protocol.startsWith('http') && url.origin !== new URL(baseURL!).origin) {
            externalRequests.push(request.url());
        }
    });

    await page.goto('/');
    await loginAsDemo(page);
    for (const path of ['/dashboard', '/wishlist', '/cashflow', '/savings', '/settings']) {
        await page.goto(path);
        await page.waitForLoadState('networkidle');
    }

    const loadedFonts = await page.evaluate(() =>
        [...document.fonts].filter((font) => font.status === 'loaded').map((font) => font.family.replaceAll('"', '')),
    );
    expect(loadedFonts).toContain('Inter Variable');
    expect(loadedFonts).toContain('JetBrains Mono Variable');
    expect(externalRequests).toEqual([]);
});
