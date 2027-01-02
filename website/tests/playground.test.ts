// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import { describe, expect, test } from 'bun:test';
import { decodeSource, encodeSource, sharedSource } from '../src/lib/playground.ts';

describe('shared links', () => {
    test('round-trip Unicode source text through URL-safe base64', () => {
        const text = '# Héllo ✓\n\n- [x] done';
        const encoded = encodeSource(text);
        expect(encoded).not.toMatch(/[+/=]/);
        expect(decodeSource(encoded)).toBe(text);
        expect(sharedSource(`#code=${encoded}`)).toBe(text);
        expect(sharedSource('#other=1')).toBeNull();
        expect(sharedSource('')).toBeNull();
    });

    test('reject text that is not base64 or not UTF-8', () => {
        expect(() => sharedSource('#code=%%%')).toThrow();
        expect(() => decodeSource(btoa('\xff\xfe'))).toThrow();
    });
});
