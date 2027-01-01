<script lang="ts">
  import { RAINY75RT_ROWS, rgbToHex } from "$lib/layout.js";
  import type {
    KeyEntry,
    KeyLayer,
    KeyRgb,
    PerformanceConfig,
    SwitchPresetInfo,
    SwitchType,
    TelemetryFrame,
  } from "$lib/types.js";

  interface Props {
    keys: KeyEntry[];
    mode:
      | "keymap"
      | "lighting"
      | "performance"
      | "advanced"
      | "tester"
      | "switches";
    layer?: KeyLayer;
    perKeyRgb?: KeyRgb[];
    performance?: PerformanceConfig;
    switches?: SwitchType[];
    switchPresets?: SwitchPresetInfo[];
    telemetry?: TelemetryFrame | null;
    selectedIndices: number[];
    onSelect: (index: number) => void;
    onClear?: (index: number) => void;
  }

  let {
    keys,
    mode,
    layer = "main",
    perKeyRgb = [],
    performance,
    switches = [],
    switchPresets = [],
    telemetry = null,
    selectedIndices,
    onSelect,
    onClear,
  }: Props = $props();

  const selectedSet = $derived(new Set(selectedIndices));

  function keyLabel(entry: KeyEntry): string {
    if (mode === "keymap" && layer === "fn") {
      return entry.fnCode === 1000 ? "-" : entry.fnLabel;
    }
    return entry.mainCode === 1000 ? "-" : entry.mainLabel;
  }

  function formatMmShort(um: number): string {
    return (um / 1000).toFixed(2);
  }

  function switchTravelUm(sw: SwitchType | undefined): number {
    if (!sw) return 3375;
    const match = switchPresets.find((p) => p.switchType.kind === sw.kind);
    return match?.travelUm ?? 3375;
  }

  function switchOverlay(
    sw: SwitchType | undefined,
  ): { short: string; colorHex: string } | null {
    if (!sw) return null;
    const preset = switchPresets.find((p) => p.switchType.kind === sw.kind);
    const short =
      sw.kind === "rgbMagneto"
        ? "RGBM"
        : sw.kind === "magneto"
          ? "MAG"
          : sw.kind === "ciYuPro"
            ? "CIYU"
            : sw.kind === "tianWangGaming"
              ? "TW"
              : "?";
    return {
      short,
      colorHex: preset ? rgbToHex(preset.color) : "#888888",
    };
  }

  function travelPercent(heightUm: number, maxTravelUm: number): number {
    if (heightUm <= 0 || maxTravelUm <= 0) return 0;
    if (heightUm > maxTravelUm - 3) return 100;
    return Math.min(100, Math.ceil((heightUm * 100) / maxTravelUm));
  }

  function testerOverlay(
    index: number,
  ): { pct: number; rawShifted: number } | null {
    if (!telemetry) return null;
    const raw = telemetry.rawAdc[index] ?? 0;
    const height = telemetry.heightsUm[index] ?? 0;
    const pct = telemetry.averaged
      ? 0
      : travelPercent(height, switchTravelUm(switches[index]));
    return { pct, rawShifted: raw >> 4 };
  }

  function perfOverlay(index: number): {
    badge: string;
    detail: string;
    accent: boolean;
  } | null {
    if (!performance) return null;
    const keyMode = performance.modes[index];
    if (!keyMode) return null;
    if (keyMode.kind === "rapidTrigger") {
      return {
        badge: "RT",
        detail: `${formatMmShort(performance.rtPressUm[index])}/${formatMmShort(performance.rtReturnUm[index])}`,
        accent: true,
      };
    }
    if (keyMode.kind === "rapidTriggerPro") {
      return {
        badge: "PRO",
        detail: `${formatMmShort(performance.rtProInitialPressUm[index])}`,
        accent: true,
      };
    }
    return {
      badge: "N",
      detail: `${formatMmShort(performance.normalPressUm[index])}`,
      accent: false,
    };
  }

  function advancedBadge(entry: KeyEntry | undefined): string | null {
    if (!entry) return null;
    const parts: string[] = [];
    if (entry.socdOverrideCode !== 1000) {
      parts.push(`>${entry.socdOverrideLabel}`);
    }
    if (entry.bindMode.kind === "combo") {
      parts.push("MK");
    } else if (entry.bindMode.kind === "dks") {
      parts.push("DKS");
    }
    return parts.length > 0 ? parts.join(" ") : null;
  }

  const renderedRows = $derived(
    RAINY75RT_ROWS.map((row) =>
      row.map((slot) => {
        const entry = keys[slot.index];
        const rgb = perKeyRgb[slot.index];
        const isSelected = selectedSet.has(slot.index);
        const isFixedFn =
          mode === "keymap" && layer === "fn" && Boolean(entry?.fnFixed);
        const perf = mode === "performance" ? perfOverlay(slot.index) : null;
        const adv = mode === "advanced" ? advancedBadge(entry) : null;
        const sw =
          mode === "switches" ? switchOverlay(switches[slot.index]) : null;
        const live = mode === "tester" ? testerOverlay(slot.index) : null;
        return {
          slot,
          entry,
          rgb,
          isSelected,
          isFixedFn,
          perf,
          adv,
          sw,
          live,
        };
      }),
    ),
  );

  function handleContext(event: { preventDefault: () => void }, index: number) {
    if (!onClear) return;
    event.preventDefault();
    onClear(index);
  }
</script>

<div class="overflow-x-auto rounded-md border border-border bg-muted/40 p-3">
  <div class="flex min-w-[740px] flex-col gap-1.5">
    {#each renderedRows as row, rowIdx (rowIdx)}
      <div class="flex gap-1.5">
        {#each row as cell (cell.slot.index)}
          <button
            type="button"
            style={`flex: ${cell.slot.widthU} 1 0%;`}
            class={`relative flex h-12 min-w-0 flex-col items-center justify-center overflow-hidden rounded border px-1 text-center transition-colors ${
              cell.isSelected
                ? "border-primary bg-primary/15 ring-1 ring-primary"
                : "border-border bg-background hover:bg-accent"
            } ${cell.isFixedFn ? "opacity-75" : ""}`}
            onclick={() => onSelect(cell.slot.index)}
            oncontextmenu={(event) => handleContext(event, cell.slot.index)}
            title={cell.entry
              ? `#${cell.entry.index} Main: ${cell.entry.mainLabel} | Fn: ${cell.entry.fnLabel}`
              : `#${cell.slot.index}`}
          >
            {#if mode === "tester" && cell.live && cell.live.pct > 0}
              <span
                class="pointer-events-none absolute inset-x-0 bottom-0 bg-emerald-500/25"
                style={`height: ${cell.live.pct}%;`}
              ></span>
            {/if}

            <span
              class="relative max-w-full truncate font-mono text-[11px] leading-tight font-medium"
            >
              {cell.entry ? keyLabel(cell.entry) : cell.slot.index}
            </span>

            {#if mode === "keymap" && cell.isFixedFn}
              <span class="relative text-[9px] text-muted-foreground">
                LOCK
              </span>
            {:else if mode === "lighting" && cell.rgb}
              <span class="relative mt-0.5 flex items-center gap-1">
                <span
                  class="inline-block size-2.5 rounded-full border border-border"
                  style={`background-color: ${rgbToHex(cell.rgb.color)};`}
                ></span>
                <span class="font-mono text-[9px] text-muted-foreground">
                  {cell.rgb.mode.kind === "static" ? "ST" : "DL"}
                </span>
              </span>
            {:else if mode === "performance" && cell.perf}
              <span
                class={`relative max-w-full truncate font-mono text-[9px] ${
                  cell.perf.accent
                    ? "font-semibold text-primary"
                    : "text-muted-foreground"
                }`}
              >
                {cell.perf.badge}
                {cell.perf.detail}
              </span>
            {:else if mode === "advanced" && cell.adv}
              <span
                class="relative max-w-full truncate font-mono text-[9px] font-semibold text-primary"
              >
                {cell.adv}
              </span>
            {:else if mode === "switches" && cell.sw}
              <span class="relative mt-0.5 flex items-center gap-1">
                <span
                  class="inline-block size-2 rounded-full border border-border"
                  style={`background-color: ${cell.sw.colorHex};`}
                ></span>
                <span class="font-mono text-[9px] text-muted-foreground">
                  {cell.sw.short}
                </span>
              </span>
            {:else if mode === "tester" && cell.live}
              <span class="relative font-mono text-[9px] text-muted-foreground">
                {cell.live.pct}% · {cell.live.rawShifted}
              </span>
            {:else}
              <span class="relative font-mono text-[9px] text-muted-foreground">
                {cell.slot.index}
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/each}
  </div>
</div>
