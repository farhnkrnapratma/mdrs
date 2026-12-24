// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

export function encodeSource(text: string): string {
    let binary = '';
    for (const byte of new TextEncoder().encode(text)) binary += String.fromCharCode(byte);
    return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

export function decodeSource(value: string): string {
    const bytes = Uint8Array.from(atob(value.replace(/-/g, '+').replace(/_/g, '/')), c =>
        c.charCodeAt(0)
    );
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
}

export function sharedSource(hash: string): string | null {
    const code = new URLSearchParams(hash.replace(/^#/, '')).get('code');
    return code === null ? null : decodeSource(code);
}
