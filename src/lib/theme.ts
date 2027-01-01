export type ThemePreference = "system" | "light" | "dark";

const THEME_STORAGE_KEY = "rainy75rt.theme";

/** Reads persisted theme preference, falling back to system when missing or invalid. */
export function loadThemePreference(): ThemePreference {
  if (typeof globalThis.localStorage === "undefined") {
    return "system";
  }
  const raw = globalThis.localStorage.getItem(THEME_STORAGE_KEY);
  if (raw === "light" || raw === "dark" || raw === "system") {
    return raw;
  }
  return "system";
}

/** Saves theme preference to local storage when available. */
export function saveThemePreference(pref: ThemePreference): void {
  if (typeof globalThis.localStorage === "undefined") {
    return;
  }
  globalThis.localStorage.setItem(THEME_STORAGE_KEY, pref);
}

/** Cycles theme preference through system, light, and dark modes. */
export function nextThemePreference(current: ThemePreference): ThemePreference {
  if (current === "system") return "light";
  if (current === "light") return "dark";
  return "system";
}

/** Resolves whether dark mode should be active given preference and OS scheme. */
export function resolveIsDark(
  pref: ThemePreference,
  systemPrefersDark: boolean,
): boolean {
  if (pref === "dark") return true;
  if (pref === "light") return false;
  return systemPrefersDark;
}
