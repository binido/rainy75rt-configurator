import { m } from "../paraglide/messages.js";
import type { DynamicEffect, KeyEntry, KeyMode, SwitchType } from "./types.js";

export function formatHex16(value: number): string {
  return value.toString(16).toUpperCase().padStart(4, "0");
}

export function formatHex8(value: number): string {
  return value.toString(16).toUpperCase().padStart(2, "0");
}

export function formatUmAsMm(um: number): string {
  return `${(um / 1000).toFixed(3)} mm`;
}

export function formatUmRange(values: number[]): string {
  if (values.length === 0) return "-";
  let min = values[0];
  let max = values[0];
  for (const val of values) {
    if (val < min) min = val;
    if (val > max) max = val;
  }
  if (min === max) return formatUmAsMm(min);
  return `${(min / 1000).toFixed(3)}..${(max / 1000).toFixed(3)} mm`;
}

export function formatIntRange(values: number[]): string {
  if (values.length === 0) return "-";
  let min = values[0];
  let max = values[0];
  for (const val of values) {
    if (val < min) min = val;
    if (val > max) max = val;
  }
  return min === max ? `${min}` : `${min}..${max}`;
}

const effectNames: Partial<Record<number, () => string>> = {
  1: m.effect_1,
  3: m.effect_3,
  5: m.effect_5,
  12: m.effect_12,
  13: m.effect_13,
  14: m.effect_14,
  16: m.effect_16,
  18: m.effect_18,
  21: m.effect_21,
  23: m.effect_23,
  24: m.effect_24,
  25: m.effect_25,
  29: m.effect_29,
  30: m.effect_30,
  32: m.effect_32,
  33: m.effect_33,
  35: m.effect_35,
  39: m.effect_39,
  43: m.effect_43,
  50: m.effect_50,
};

export function effectLabel(effect: DynamicEffect): string {
  return effect.optionId === null
    ? effect.name
    : (effectNames[effect.optionId]?.() ?? effect.name);
}

export function formatSleepTimeout(
  seconds: number,
  neverLabel: string,
): string {
  if (seconds === 0) return neverLabel;
  if (seconds % 60 === 0) return `${seconds / 60} min`;
  return `${seconds} s`;
}

export function modeLabel(mode: KeyMode): string {
  switch (mode.kind) {
    case "normal":
      return "Normal";
    case "rapidTrigger":
      return "RT";
    case "rapidTriggerPro":
      return "RT-Pro";
    case "unknown":
      return `Unknown(${mode.raw})`;
  }
}

export function switchLabel(sw: SwitchType): string {
  switch (sw.kind) {
    case "rgbMagneto":
      return "RGB Magneto (3.375 mm)";
    case "magneto":
      return "Magneto (3.375 mm)";
    case "ciYuPro":
      return "CiYu Pro (3.355 mm)";
    case "tianWangGaming":
      return "TianWang Gaming (3.344 mm)";
    case "unknown":
      return `Unknown(${sw.raw})`;
  }
}

export function countKeyModes(modes: KeyMode[]): {
  normal: number;
  rt: number;
  rtPro: number;
  unknown: number;
} {
  let normal = 0;
  let rt = 0;
  let rtPro = 0;
  let unknown = 0;
  for (const mode of modes) {
    if (mode.kind === "normal") normal += 1;
    else if (mode.kind === "rapidTrigger") rt += 1;
    else if (mode.kind === "rapidTriggerPro") rtPro += 1;
    else unknown += 1;
  }
  return { normal, rt, rtPro, unknown };
}

export function countSwitches(
  switches: SwitchType[],
): Array<{ label: string; count: number }> {
  const counts = new Map<string, number>();
  for (const sw of switches) {
    const label = switchLabel(sw);
    counts.set(label, (counts.get(label) ?? 0) + 1);
  }
  return Array.from(counts.entries()).map(([label, count]) => ({
    label,
    count,
  }));
}

export function summarizeKeymap(keys: KeyEntry[]): {
  fnBindings: number;
  socdOverrides: number;
  comboKeys: number;
  dksKeys: number;
} {
  let fnBindings = 0;
  let socdOverrides = 0;
  let comboKeys = 0;
  let dksKeys = 0;
  for (const key of keys) {
    if (key.fnCode !== 1000) fnBindings += 1;
    if (key.socdOverrideCode !== 1000) socdOverrides += 1;
    if (key.bindMode.kind === "combo") comboKeys += 1;
    if (key.bindMode.kind === "dks") dksKeys += 1;
  }
  return { fnBindings, socdOverrides, comboKeys, dksKeys };
}
