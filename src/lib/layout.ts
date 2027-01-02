import type { RgbColor } from "./types.js";

export interface KeyLayoutSlot {
  index: number;
  widthU: number;
  gapBeforeU?: number;
}

/** Physical 81-key ANSI 75% row layout matching Rainy 75 RT key indices 0..80. */
export const RAINY75RT_ROWS: KeyLayoutSlot[][] = [
  // Row 0: Esc, F1-F12, Del, Home (indices 0..14)
  Array.from({ length: 15 }, (_, i) => ({
    index: i,
    widthU: 1,
    gapBeforeU: [1, 5, 9, 13].includes(i) ? 0.25 : 0,
  })),
  // Row 1: `, 1-0, -, =, Backspace (2u), End (indices 15..29)
  [
    ...Array.from({ length: 13 }, (_, i) => ({ index: 15 + i, widthU: 1 })),
    { index: 28, widthU: 2 },
    { index: 29, widthU: 1 },
  ],
  // Row 2: Tab (1.5u), Q-], \ (1.5u), PgUp (indices 30..44)
  [
    { index: 30, widthU: 1.5 },
    ...Array.from({ length: 12 }, (_, i) => ({ index: 31 + i, widthU: 1 })),
    { index: 43, widthU: 1.5 },
    { index: 44, widthU: 1 },
  ],
  // Row 3: Caps (1.75u), A-', Enter (2.25u), PgDn (indices 45..58)
  [
    { index: 45, widthU: 1.75 },
    ...Array.from({ length: 11 }, (_, i) => ({ index: 46 + i, widthU: 1 })),
    { index: 57, widthU: 2.25 },
    { index: 58, widthU: 1 },
  ],
  // Row 4: LShift (2.25u), Z-/, RShift (1.75u), Up (indices 59..71)
  [
    { index: 59, widthU: 2.25 },
    ...Array.from({ length: 10 }, (_, i) => ({ index: 60 + i, widthU: 1 })),
    { index: 70, widthU: 1.75 },
    { index: 71, widthU: 1 },
  ],
  // Row 5: LCtrl, LWin, LAlt (1.25u), Space (6.25u), Fn, RCtrl, Left, Down, Right (indices 72..80)
  [
    { index: 72, widthU: 1.25 },
    { index: 73, widthU: 1.25 },
    { index: 74, widthU: 1.25 },
    { index: 75, widthU: 6.25 },
    { index: 76, widthU: 1.25 },
    { index: 77, widthU: 1.25 },
    { index: 78, widthU: 1, gapBeforeU: 0.5 },
    { index: 79, widthU: 1 },
    { index: 80, widthU: 1 },
  ],
];

export const FAST_SELECT_WASD = [32, 46, 47, 48];
export const FAST_SELECT_NUMBERS = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25];
export const FAST_SELECT_ALPHAS = [
  31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 46, 47, 48, 49, 50, 51, 52, 53, 54,
  60, 61, 62, 63, 64, 65, 66,
];

export const SLEEP_TIMEOUT_OPTIONS = [
  0, 60, 120, 180, 300, 600, 900, 1200, 1500, 1800,
];

export function rgbToHex(color: RgbColor): string {
  const part = (n: number) =>
    Math.max(0, Math.min(255, Math.round(n)))
      .toString(16)
      .padStart(2, "0");
  return `#${part(color.r)}${part(color.g)}${part(color.b)}`;
}

export function hexToRgb(hex: string): RgbColor | null {
  const cleaned = hex.trim().replace(/^#/, "");
  if (!/^[0-9a-fA-F]{6}$/.test(cleaned)) return null;
  return {
    r: Number.parseInt(cleaned.slice(0, 2), 16),
    g: Number.parseInt(cleaned.slice(2, 4), 16),
    b: Number.parseInt(cleaned.slice(4, 6), 16),
  };
}
