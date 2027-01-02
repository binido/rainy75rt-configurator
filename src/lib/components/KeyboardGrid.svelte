<script lang="ts">
  import { RAINY75RT_ROWS, rgbToHex } from "$lib/layout.js";
  import {
    mergeMarqueeSelection,
    normalizeRect,
    rectsIntersect,
    type SelectionRect,
  } from "$lib/selection.js";
  import type {
    CalibrationKeyProgress,
    CalibrationSessionSnapshot,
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
      | "switches"
      | "calibration";
    layer?: KeyLayer;
    perKeyRgb?: KeyRgb[];
    performance?: PerformanceConfig;
    switches?: SwitchType[];
    switchPresets?: SwitchPresetInfo[];
    telemetry?: TelemetryFrame | null;
    calibrationSession?: CalibrationSessionSnapshot | null;
    selectedIndices: number[];
    onSelect: (index: number) => void;
    onSelectMany?: (indices: number[]) => void;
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
    calibrationSession = null,
    selectedIndices,
    onSelect,
    onSelectMany,
    onClear,
  }: Props = $props();

  const selectedSet = $derived(new Set(selectedIndices));

  interface DeckElement {
    getBoundingClientRect: () => SelectionRect;
    querySelectorAll: (selector: string) => ArrayLike<{
      getAttribute: (name: string) => string | null;
      getBoundingClientRect: () => SelectionRect;
    }>;
    setPointerCapture: (id: number) => void;
    releasePointerCapture: (id: number) => void;
  }

  let deckEl: DeckElement | null = $state(null);
  let dragPointerId = $state<number | null>(null);
  let dragActive = $state(false);
  let dragAdditive = $state(false);
  let dragBaseSelection = $state<number[]>([]);
  let dragOrigin = $state<{ x: number; y: number } | null>(null);
  let dragCurrent = $state<{ x: number; y: number } | null>(null);
  let suppressNextClick = false;

  const marqueeBox = $derived.by(() => {
    if (!dragActive || !dragOrigin || !dragCurrent || !deckEl) return null;
    const deckRect = deckEl.getBoundingClientRect();
    const r = normalizeRect(
      dragOrigin.x,
      dragOrigin.y,
      dragCurrent.x,
      dragCurrent.y,
    );
    return {
      left: r.left - deckRect.left,
      top: r.top - deckRect.top,
      width: r.right - r.left,
      height: r.bottom - r.top,
    };
  });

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
        detail: `${formatMmShort(performance.rtPressUm[index])}`,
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
        const cal: CalibrationKeyProgress | null =
          mode === "calibration"
            ? (calibrationSession?.keys[slot.index] ?? null)
            : null;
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
          cal,
        };
      }),
    ),
  );

  function computeMarqueeHits(x1: number, y1: number, x2: number, y2: number) {
    if (!deckEl || !onSelectMany) return;
    const box = normalizeRect(x1, y1, x2, y2);
    const nodes = deckEl.querySelectorAll("[data-key-index]");
    const hits: number[] = [];
    for (let i = 0; i < nodes.length; i += 1) {
      const node = nodes[i];
      const rawIdx = node.getAttribute("data-key-index");
      if (rawIdx === null) continue;
      if (rectsIntersect(box, node.getBoundingClientRect())) {
        hits.push(Number(rawIdx));
      }
    }
    onSelectMany(mergeMarqueeSelection(dragBaseSelection, hits, dragAdditive));
  }

  function handlePointerDown(event: {
    button: number;
    pointerId: number;
    clientX: number;
    clientY: number;
    shiftKey: boolean;
  }) {
    if (!onSelectMany || event.button !== 0) return;
    dragPointerId = event.pointerId;
    dragActive = false;
    dragAdditive = event.shiftKey;
    dragBaseSelection = [...selectedIndices];
    dragOrigin = { x: event.clientX, y: event.clientY };
    dragCurrent = { x: event.clientX, y: event.clientY };
  }

  function handlePointerMove(event: {
    pointerId: number;
    clientX: number;
    clientY: number;
  }) {
    if (!onSelectMany || dragPointerId !== event.pointerId || !dragOrigin) {
      return;
    }
    const dx = Math.abs(event.clientX - dragOrigin.x);
    const dy = Math.abs(event.clientY - dragOrigin.y);
    if (!dragActive && dx < 6 && dy < 6) {
      return;
    }
    if (!dragActive) {
      dragActive = true;
      deckEl?.setPointerCapture(event.pointerId);
    }
    dragCurrent = { x: event.clientX, y: event.clientY };
    computeMarqueeHits(
      dragOrigin.x,
      dragOrigin.y,
      event.clientX,
      event.clientY,
    );
  }

  function handlePointerEnd(event: { pointerId: number }) {
    if (dragPointerId !== event.pointerId) return;
    if (dragActive) {
      suppressNextClick = true;
      try {
        deckEl?.releasePointerCapture(event.pointerId);
      } catch {
        // Ignore if pointer capture already released by the browser.
      }
      globalThis.setTimeout(() => {
        suppressNextClick = false;
      }, 0);
    }
    dragPointerId = null;
    dragActive = false;
    dragOrigin = null;
    dragCurrent = null;
  }

  function handleKeyClick(index: number) {
    if (suppressNextClick) return;
    onSelect(index);
  }

  function handleContext(event: { preventDefault: () => void }, index: number) {
    if (!onClear) return;
    event.preventDefault();
    onClear(index);
  }
</script>

<div
  bind:this={deckEl}
  role="application"
  aria-label="Rainy 75 RT keyboard layout"
  class="relative overflow-x-auto rounded-xl border border-border bg-muted/70 p-3.5 select-none dark:bg-zinc-900/80"
  onpointerdown={handlePointerDown}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerEnd}
  onpointercancel={handlePointerEnd}
>
  <div class="flex min-w-[740px] flex-col gap-1.5">
    {#each renderedRows as row, rowIdx (rowIdx)}
      <div class={`flex gap-1.5 ${rowIdx === 0 ? "mb-1" : ""}`}>
        {#each row as cell (cell.slot.index)}
          <button
            type="button"
            data-key-index={cell.slot.index}
            style={`flex: ${cell.slot.widthU} 1 0%;`}
            class={`relative flex h-12 min-w-0 flex-col items-center justify-center overflow-hidden rounded-md border px-1 text-center shadow-[0_2px_0_0_rgba(0,0,0,0.08)] transition-colors dark:shadow-[0_2px_0_0_rgba(0,0,0,0.45)] ${
              cell.isSelected
                ? "border-primary bg-primary/15 ring-2 ring-primary/70"
                : cell.cal?.calibrated
                  ? "border-emerald-500/60 bg-emerald-500/15 hover:bg-emerald-500/20"
                  : "border-border bg-card hover:border-foreground/30 hover:bg-accent"
            } ${cell.isFixedFn ? "opacity-65" : ""}`}
            onclick={() => handleKeyClick(cell.slot.index)}
            oncontextmenu={(event) => handleContext(event, cell.slot.index)}
            title={cell.entry
              ? `#${cell.entry.index} ${cell.entry.mainLabel} (Fn: ${cell.entry.fnLabel})`
              : `#${cell.slot.index}`}
          >
            {#if mode === "tester" && cell.live && cell.live.pct > 0}
              <span
                class="pointer-events-none absolute inset-x-0 bottom-0 bg-emerald-500/25"
                style={`height: ${cell.live.pct}%;`}
              ></span>
            {/if}

            {#if mode === "lighting" && cell.rgb}
              <span
                class="pointer-events-none absolute inset-x-1 bottom-0.5 h-1 rounded-full"
                style={`background-color: ${rgbToHex(cell.rgb.color)};`}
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
              <span
                class="relative mb-1 font-mono text-[9px] text-muted-foreground"
              >
                {cell.rgb.mode.kind === "static" ? "ST" : "DL"}
              </span>
            {:else if mode === "performance" && cell.perf}
              <span
                class={`relative max-w-full truncate font-mono text-[9px] ${
                  cell.perf.accent ? "text-primary" : "text-muted-foreground"
                }`}
              >
                {cell.perf.badge}
                {cell.perf.detail}
              </span>
            {:else if mode === "advanced" && cell.adv}
              <span
                class="relative max-w-full truncate font-mono text-[9px] text-primary"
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
                {cell.live.pct}%
              </span>
            {:else if mode === "calibration" && cell.cal}
              <span
                class={`relative max-w-full truncate font-mono text-[9px] ${
                  cell.cal.calibrated
                    ? "text-emerald-700 dark:text-emerald-300"
                    : "text-muted-foreground"
                }`}
              >
                {cell.cal.calibrated ? "OK" : cell.cal.currentAdc >> 4}
              </span>
            {:else}
              <span
                class="relative font-mono text-[9px] text-muted-foreground/70"
              >
                {cell.slot.index}
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/each}
  </div>

  {#if marqueeBox}
    <div
      class="pointer-events-none absolute rounded-sm border border-primary bg-primary/10"
      style={`left: ${marqueeBox.left}px; top: ${marqueeBox.top}px; width: ${marqueeBox.width}px; height: ${marqueeBox.height}px;`}
    ></div>
  {/if}
</div>
