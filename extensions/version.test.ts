import { describe, expect, test } from "bun:test";
import { extensionVersion } from "./version.ts";

describe("extensionVersion", () => {
  test("maps each stage", () => {
    expect(extensionVersion("0.1.0-alpha.10")).toEqual({ version: "0.1.10", preRelease: true });
    expect(extensionVersion("0.1.0-beta.1")).toEqual({ version: "0.1.301", preRelease: true });
    expect(extensionVersion("0.1.0-rc.2")).toEqual({ version: "0.1.602", preRelease: true });
    expect(extensionVersion("0.1.0")).toEqual({ version: "0.1.999", preRelease: false });
    expect(extensionVersion("0.1.0-lts")).toEqual({ version: "0.1.999", preRelease: false });
    expect(extensionVersion("0.1.1-alpha.1")).toEqual({ version: "0.1.1001", preRelease: true });
  });

  test("only grows along a release cycle", () => {
    const order = ["0.1.0-alpha.1", "0.1.0-alpha.299", "0.1.0-beta.0", "0.1.0-rc.9", "0.1.0", "0.1.1-alpha.0", "0.1.1", "0.2.0-alpha.1"];
    const keys = order.map((v) => extensionVersion(v).version.split(".").map(Number));
    for (let i = 1; i < keys.length; i++) {
      const [a, b] = [keys[i - 1], keys[i]];
      expect(a[0] * 1e12 + a[1] * 1e6 + a[2]).toBeLessThan(b[0] * 1e12 + b[1] * 1e6 + b[2]);
    }
  });

  test("rejects what it cannot map", () => {
    expect(() => extensionVersion("0.1.0-alpha.300")).toThrow();
    expect(() => extensionVersion("0.1.0-nightly.1")).toThrow();
    expect(() => extensionVersion("1.0")).toThrow();
  });
});
