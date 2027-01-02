import { expect, test } from "vitest";
import {
  FAST_SELECT_ALPHAS,
  FAST_SELECT_NUMBERS,
  FAST_SELECT_WASD,
  RAINY75RT_ROWS,
  hexToRgb,
  rgbToHex,
} from "./layout.js";

test("ANSI 75% row layout covers every key index 0..80 exactly once", () => {
  const indices = RAINY75RT_ROWS.flatMap((row) =>
    row.map((slot) => slot.index),
  );
  expect(indices).toHaveLength(81);
  expect(new Set(indices).size).toBe(81);
  expect(indices[0]).toBe(0);
  expect(indices[80]).toBe(80);
});

test("fast-select groups reference valid Rainy 75 RT key indices", () => {
  for (const group of [
    FAST_SELECT_WASD,
    FAST_SELECT_NUMBERS,
    FAST_SELECT_ALPHAS,
  ]) {
    expect(group.length).toBeGreaterThan(0);
    for (const idx of group) {
      expect(idx).toBeGreaterThanOrEqual(0);
      expect(idx).toBeLessThan(81);
    }
  }
});

test("converts RGB triplets and hex strings cleanly", () => {
  expect(rgbToHex({ r: 10, g: 160, b: 255 })).toBe("#0aa0ff");
  expect(hexToRgb("#0aa0ff")).toEqual({ r: 10, g: 160, b: 255 });
  expect(hexToRgb("invalid")).toBeNull();
});

test("Rainy 75 RT keeps Up directly above Down and leaves the logo space empty", () => {
  const starts: number[] = [];
  const widths = RAINY75RT_ROWS.map((row) => {
    let x = 0;
    for (const key of row) {
      x += key.gapBeforeU ?? 0;
      starts[key.index] = x;
      x += key.widthU;
    }
    return x;
  });
  expect(widths).toEqual([16, 16, 16, 16, 15, 16]);
  expect(starts[71]).toBe(starts[79]);
  expect([1, 5, 9, 13].map((index) => starts[index])).toEqual([
    1.25, 5.5, 9.75, 14,
  ]);
});
