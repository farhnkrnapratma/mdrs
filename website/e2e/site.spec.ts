// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import pages from '../src/lib/generated/pages.json' with { type: 'json' };

const paths = ['/', '/playground', ...pages.docs.map(page => `/docs/${page.slug}`)];

for (const path of paths) {
    test(`${path} has no accessibility violations or console errors`, async ({ page }) => {
        const errors: string[] = [];
        page.on('console', message => {
            if (message.type() === 'error') errors.push(message.text());
        });
        page.on('pageerror', error => errors.push(error.message));
        await page.goto(path);
        await page.waitForLoadState('networkidle');
        await expect(page.locator('#main, main').first()).toBeVisible();
        const { violations } = await new AxeBuilder({ page })
            .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
            .analyze();
        expect(
            violations.map(({ id, nodes }) => `${id}: ${nodes.map(node => node.target).join(', ')}`)
        ).toEqual([]);
        expect(errors).toEqual([]);
    });
}

test('docs pages link between each other', async ({ page }) => {
    await page.goto('/docs/usage');
    await expect(page.getByRole('navigation', { name: 'Documentation' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Usage', exact: true }).first()).toHaveAttribute(
        'aria-current',
        'page'
    );
});

test('the playground renders as you type, shares links and strips event handlers', async ({
    page
}) => {
    await page.goto('/playground');
    const editor = page.getByRole('textbox', { name: 'MDRS source' });
    const preview = page.getByRole('tab', { name: 'Preview' });
    const source = page.getByRole('tab', { name: 'MDRS' });
    const showPreview = async () => {
        if (await preview.isVisible()) await preview.click();
    };
    const showSource = async () => {
        if (await source.isVisible()) await source.click();
    };
    await editor.fill('# Shared title\n\nBody');
    await expect(page).toHaveURL(/#code=/);
    await showPreview();
    await expect(page.getByRole('heading', { name: 'Shared title' })).toBeVisible();
    await showSource();
    const shared = page.url();
    await page.goto('about:blank');
    await page.goto(shared);
    await expect(page.getByRole('textbox', { name: 'MDRS source' })).toHaveValue(/Shared title/);
    await page
        .getByRole('textbox', { name: 'MDRS source' })
        .fill('# Unsafe\n\n<img src=x onerror=alert(1)>');
    await showPreview();
    await expect(page.getByRole('heading', { name: 'Unsafe' })).toBeVisible();
    await expect(page.locator('img[src="x"]')).toHaveCount(1);
    await expect(page.locator('[onerror]')).toHaveCount(0);
});
