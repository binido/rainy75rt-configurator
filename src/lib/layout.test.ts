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
