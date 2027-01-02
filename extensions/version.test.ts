import { describe, expect, test } from "bun:test";
import { extensionVersion } from "./version.ts";

describe("extensionVersion", () => {
  test("maps dated pre-releases and releases to major.minor.patch", () => {
    expect(extensionVersion("0.1.0-alpha.20270104.1")).toEqual({ version: "0.1.301", preRelease: true });
    expect(extensionVersion("0.1.0-beta.20270110.2")).toEqual({ version: "0.1.400902", preRelease: true });
    expect(extensionVersion("0.1.0-rc.20270101.1")).toEqual({ version: "0.1.800001", preRelease: true });
    expect(extensionVersion("0.1.0")).toEqual({ version: "0.1.1199999", preRelease: false });
    expect(extensionVersion("0.1.0-lts")).toEqual({ version: "0.1.1199999", preRelease: false });
    expect(extensionVersion("0.1.1-alpha.20270201.1")).toEqual({ version: "0.1.1203101", preRelease: true });
    expect(extensionVersion("1.0.0")).toEqual({ version: "1.0.1199999", preRelease: false });
  });

  test("only grows along a release cycle, including same-day steps and label changes", () => {
    const order = [
      "0.1.0-alpha.20270103.1",
      "0.1.0-alpha.20270103.2",
      "0.1.0-alpha.20270103.99",
      "0.1.0-alpha.20270104.1",
      "0.1.0-alpha.20371212.99",
      "0.1.0-beta.20270101.1",
      "0.1.0-beta.20270104.1",
      "0.1.0-rc.20270104.1",
      "0.1.0-rc.20371212.99",
      "0.1.0",
      "0.1.1-alpha.20270105.1",
      "0.1.1",
      "0.2.0-alpha.20270106.1",
      "1.0.0-alpha.20270107.1",
    ];
    const keys = order.map((v) => extensionVersion(v).version.split(".").map(Number));
    for (let i = 1; i < keys.length; i++) {
      const [a, b] = [keys[i - 1], keys[i]];
      const cmp = a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
      expect(cmp, `${order[i - 1]} < ${order[i]}`).toBeLessThan(0);
    }
    expect(Number(extensionVersion("0.1.1788").version.split(".")[2])).toBeLessThan(2 ** 31);
  });

  test("rejects what it cannot map", () => {
    expect(() => extensionVersion("0.1.0-alpha.20270103.100")).toThrow();
    expect(() => extensionVersion("0.1.0-alpha.20261231.1")).toThrow();
    expect(() => extensionVersion("0.1.0-alpha.20371213.1")).toThrow();
    expect(() => extensionVersion("0.1.0-alpha.20270231.1")).toThrow();
    expect(() => extensionVersion("0.1.0-alpha.1")).toThrow();
    expect(() => extensionVersion("0.1.0-nightly.20270103.1")).toThrow();
    expect(() => extensionVersion("1.0")).toThrow();
  });
});
