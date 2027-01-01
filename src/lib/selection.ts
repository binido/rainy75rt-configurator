export type AppTab =
  | "keymap"
  | "performance"
  | "advanced"
  | "lighting"
  | "profiles"
  | "diagnostics"
  | "system";

const VALID_TABS: readonly AppTab[] = [
  "keymap",
  "performance",
  "advanced",
  "lighting",
  "profiles",
  "diagnostics",
  "system",
];

export interface SelectionRect {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** Normalizes two pointer coordinates into an ordered bounding rectangle. */
export function normalizeRect(
  x1: number,
  y1: number,
  x2: number,
  y2: number,
): SelectionRect {
  return {
    left: Math.min(x1, x2),
    top: Math.min(y1, y2),
    right: Math.max(x1, x2),
    bottom: Math.max(y1, y2),
  };
}

/** Returns whether two axis-aligned rectangles overlap. */
export function rectsIntersect(a: SelectionRect, b: SelectionRect): boolean {
  return (
    a.left <= b.right &&
    a.right >= b.left &&
    a.top <= b.bottom &&
    a.bottom >= b.top
  );
}

/** Computes sorted unique key indices from a drag marquee hit list. */
export function mergeMarqueeSelection(
  base: readonly number[],
  hit: readonly number[],
  additive: boolean,
): number[] {
  const merged = new Set<number>(additive ? base : []);
  for (const idx of hit) {
    merged.add(idx);
  }
  return Array.from(merged).sort((a, b) => a - b);
}

/** Parses an active workspace tab from a URL query string. */
export function parseTabFromSearch(
  search: string,
  fallback: AppTab = "keymap",
): AppTab {
  const params = new URLSearchParams(search);
  const candidate = params.get("tab");
  if (candidate && (VALID_TABS as readonly string[]).includes(candidate)) {
    return candidate as AppTab;
  }
  return fallback;
}
