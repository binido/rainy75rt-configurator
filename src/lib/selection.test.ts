import { describe, expect, it } from "vitest";
import {
  mergeMarqueeSelection,
  normalizeRect,
  parseTabFromSearch,
  rectsIntersect,
} from "./selection.js";

describe("marquee selection and tab query helpers", () => {
  it("normalizes inverted drag coordinates and detects rectangle overlap", () => {
    const marquee = normalizeRect(120, 80, 40, 20);
    expect(marquee).toEqual({ left: 40, top: 20, right: 120, bottom: 80 });
    expect(
      rectsIntersect(marquee, { left: 100, top: 60, right: 150, bottom: 110 }),
    ).toBe(true);
    expect(
      rectsIntersect(marquee, { left: 121, top: 20, right: 160, bottom: 60 }),
    ).toBe(false);
  });

  it("merges marquee hits cleanly in replace and additive modes", () => {
    expect(mergeMarqueeSelection([1, 2], [48, 32, 46, 32], false)).toEqual([
      32, 46, 48,
    ]);
    expect(mergeMarqueeSelection([1, 46], [48, 32, 46], true)).toEqual([
      1, 32, 46, 48,
    ]);
  });

  it("parses valid URL tabs and falls back safely for unknown values", () => {
    expect(parseTabFromSearch("?tab=lighting")).toBe("lighting");
    expect(parseTabFromSearch("?tab=system")).toBe("system");
    expect(parseTabFromSearch("?tab=unknown", "keymap")).toBe("keymap");
    expect(parseTabFromSearch("", "performance")).toBe("performance");
  });
});
