// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import type { NavLink } from '@farhnkrnapratma/docs-ui';

export const siteName = 'Mdrs';
export const siteUrl = 'https://mdrs.fkp.my.id';
export const repositoryUrl = 'https://github.com/farhnkrnapratma/mdrs';
export const packageName = '@mdrs/core';

export const headerLinks: NavLink[] = [
    { href: '/docs/usage', label: 'Docs' },
    { href: '/playground', label: 'Playground' },
    { href: repositoryUrl, label: 'GitHub', external: true }
];

export const footerLinks: NavLink[] = [
    { href: repositoryUrl, label: 'Source' },
    { href: `https://www.npmjs.com/package/${packageName}`, label: 'npm' },
    { href: 'https://crates.io/crates/mdrs', label: 'crates.io' }
];

export function pageTitle(title: string): string {
    return title.startsWith(siteName) ? title : `${title} · ${siteName}`;
}
