import { expect, test } from "vitest";
import {
  countKeyModes,
  countSwitches,
  formatHex16,
  formatSleepTimeout,
  formatUmRange,
  summarizeKeymap,
} from "./format.js";
import type { KeyEntry } from "./types.js";

test("formats USB IDs, micrometer ranges, and sleep timeout values", () => {
  expect(formatHex16(0x36b0)).toBe("36B0");
  expect(formatUmRange([1600, 1600])).toBe("1.600 mm");
  expect(formatUmRange([50, 1000])).toBe("0.050..1.000 mm");
  expect(formatUmRange([])).toBe("-");
  expect(formatSleepTimeout(0, "Never")).toBe("Never");
  expect(formatSleepTimeout(300, "Never")).toBe("5 min");
  expect(formatSleepTimeout(45, "Never")).toBe("45 s");
});

test("aggregates key modes, switches, and keymap counts", () => {
  const modeCounts = countKeyModes([
    { kind: "normal" },
    { kind: "rapidTrigger" },
    { kind: "rapidTriggerPro" },
    { kind: "unknown", raw: 9 },
  ]);
  expect(modeCounts).toEqual({ normal: 1, rt: 1, rtPro: 1, unknown: 1 });

  const switchCounts = countSwitches([
    { kind: "magneto" },
    { kind: "magneto" },
    { kind: "ciYuPro" },
  ]);
  expect(switchCounts).toEqual([
    { label: "Magneto (3.375 mm)", count: 2 },
    { label: "CiYu Pro (3.355 mm)", count: 1 },
  ]);

  const sampleKeys: KeyEntry[] = [
    {
      index: 0,
      mainCode: 41,
      mainLabel: "Esc",
      fnCode: 319,
      fnLabel: "5sReset",
      fnFixed: true,
      socdOverrideCode: 1000,
      socdOverrideLabel: "Empty",
      bindMode: { kind: "normal" },
    },
    {
      index: 46,
      mainCode: 4,
      mainLabel: "A",
      fnCode: 1000,
      fnLabel: "Empty",
      fnFixed: false,
      socdOverrideCode: 7,
      socdOverrideLabel: "D",
      bindMode: { kind: "dks" },
    },
  ];
  expect(summarizeKeymap(sampleKeys)).toEqual({
    fnBindings: 1,
    socdOverrides: 1,
    comboKeys: 0,
    dksKeys: 1,
  });
});
