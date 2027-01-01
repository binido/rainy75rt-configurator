<script lang="ts">
  import { m } from "../../paraglide/messages.js";
  import { formatSleepTimeout } from "$lib/format.js";
  import {
    FAST_SELECT_ALPHAS,
    FAST_SELECT_NUMBERS,
    FAST_SELECT_WASD,
    SLEEP_TIMEOUT_OPTIONS,
    hexToRgb,
    rgbToHex,
  } from "$lib/layout.js";
  import KeyboardGrid from "./KeyboardGrid.svelte";
  import type {
    DynamicEffectPreset,
    KeyEntry,
    LightingConfig,
    LightingGlobalUpdate,
    PerKeyLightingUpdate,
    RgbColor,
  } from "$lib/types.js";

  interface Props {
    keys: KeyEntry[];
    lighting: LightingConfig;
    effects: DynamicEffectPreset[];
    busy: boolean;
    onUpdateGlobal: (update: LightingGlobalUpdate) => void;
    onUpdatePerKey: (updates: PerKeyLightingUpdate[]) => void;
  }

  let { keys, lighting, effects, busy, onUpdateGlobal, onUpdatePerKey }: Props =
    $props();

  let enabled = $state(true);
  let effectOptionId = $state(21);
  let hue = $state(144);
  let saturation = $state(255);
  let brightness = $state(10);
  let speed = $state(26);
  let capsIndicator = $state(true);
  let fnIndicator = $state(true);
  let winLockIndicator = $state(true);
  let tactileLight = $state(false);
  let sleepTimeoutSecs = $state(0);
  let pendingHighBrightness = $state(false);

  let selectedIndices = $state<number[]>([]);
  let perKeyMode = $state<"dynamic" | "static">("static");
  let perKeyColor = $state<RgbColor>({ r: 255, g: 255, b: 255 });

  $effect(() => {
    enabled = lighting.enabled;
    effectOptionId = lighting.effect.optionId ?? effects[0]?.optionId ?? 21;
    hue = lighting.hue;
    saturation = lighting.saturation;
    brightness = lighting.brightness;
    speed = lighting.speed;
    capsIndicator = lighting.capsIndicator;
    fnIndicator = lighting.fnIndicator;
    winLockIndicator = lighting.winLockIndicator;
    tactileLight = lighting.tactileLight;
    sleepTimeoutSecs = lighting.sleepTimeoutSecs;
    pendingHighBrightness = false;
  });

  function buildGlobalUpdate(): LightingGlobalUpdate {
    return {
      enabled,
      effectOptionId,
      hue,
      saturation,
      brightness,
      speed,
      capsIndicator,
      fnIndicator,
      winLockIndicator,
      tactileLight,
      sleepTimeoutSecs,
    };
  }

  function handleApplyGlobal(confirmHighBrightness = false) {
    if (
      brightness > 10 &&
      brightness > lighting.brightness &&
      !confirmHighBrightness
    ) {
      pendingHighBrightness = true;
      return;
    }
    pendingHighBrightness = false;
    onUpdateGlobal(buildGlobalUpdate());
  }

  function toggleKeySelection(index: number) {
    if (selectedIndices.includes(index)) {
      selectedIndices = selectedIndices.filter((i) => i !== index);
    } else {
      selectedIndices = [...selectedIndices, index];
    }
  }

  function invertSelection() {
    const current = new Set(selectedIndices);
    selectedIndices = keys
      .map((k) => k.index)
      .filter((idx) => !current.has(idx));
  }

  function handleColorHex(value: string) {
    const parsed = hexToRgb(value);
    if (parsed) {
      perKeyColor = parsed;
    }
  }

  function clampByte(n: number): number {
    if (!Number.isFinite(n)) return 0;
    return Math.max(0, Math.min(255, Math.round(n)));
  }

  function handleApplyPerKey() {
    if (selectedIndices.length === 0) return;
    const mode =
      perKeyMode === "static"
        ? ({ kind: "static" } as const)
        : ({ kind: "dynamic" } as const);
    const updates: PerKeyLightingUpdate[] = selectedIndices.map((keyIndex) => ({
      keyIndex,
      mode,
      color: { ...perKeyColor },
    }));
    onUpdatePerKey(updates);
  }
</script>

<div class="space-y-4">
  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="text-sm font-semibold">{m.section_lighting()}</h2>
      <button
        type="button"
        class="rounded-md bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
        disabled={busy}
        onclick={() => handleApplyGlobal(false)}
      >
        {m.action_apply()}
      </button>
    </div>

    {#if pendingHighBrightness}
      <div
        role="alert"
        class="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-xs"
      >
        <span>{m.brightness_warning()}</span>
        <div class="flex gap-2">
          <button
            type="button"
            class="rounded bg-primary px-2.5 py-1 font-medium text-primary-foreground"
            onclick={() => handleApplyGlobal(true)}
          >
            {m.action_confirm_high_brightness()}
          </button>
          <button
            type="button"
            class="rounded border border-border bg-background px-2.5 py-1"
            onclick={() => (pendingHighBrightness = false)}
          >
            {m.action_cancel()}
          </button>
        </div>
      </div>
    {/if}

    <div class="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
      <div class="space-y-3 text-xs">
        <label class="flex items-center justify-between gap-2">
          <span class="font-medium">{m.label_backlight()}</span>
          <input type="checkbox" bind:checked={enabled} class="size-4" />
        </label>

        <label class="block space-y-1">
          <span class="text-muted-foreground">{m.label_effect()}</span>
          <select
            bind:value={effectOptionId}
            class="w-full rounded-md border border-input bg-background px-2.5 py-1.5 text-xs"
          >
            {#each effects as preset (preset.optionId)}
              <option value={preset.optionId}>
                #{preset.optionId}
                {preset.name}
              </option>
            {/each}
          </select>
        </label>

        <label class="block space-y-1">
          <span class="flex justify-between">
            <span class="text-muted-foreground">{m.label_brightness()}</span>
            <span class="font-mono">{brightness} / 40</span>
          </span>
          <input
            type="range"
            min="0"
            max="40"
            step="1"
            bind:value={brightness}
            class="w-full"
          />
        </label>

        <label class="block space-y-1">
          <span class="flex justify-between">
            <span class="text-muted-foreground">{m.label_hue()}</span>
            <span class="font-mono">{hue}</span>
          </span>
          <input
            type="range"
            min="0"
            max="255"
            step="1"
            bind:value={hue}
            class="w-full"
          />
        </label>

        <label class="block space-y-1">
          <span class="flex justify-between">
            <span class="text-muted-foreground">{m.label_saturation()}</span>
            <span class="font-mono">{saturation}</span>
          </span>
          <input
            type="range"
            min="0"
            max="255"
            step="1"
            bind:value={saturation}
            class="w-full"
          />
        </label>

        <label class="block space-y-1">
          <span class="flex justify-between">
            <span class="text-muted-foreground">{m.label_speed()}</span>
            <span class="font-mono">{speed}</span>
          </span>
          <input
            type="range"
            min="0"
            max="255"
            step="1"
            bind:value={speed}
            class="w-full"
          />
        </label>
      </div>

      <div class="space-y-3 text-xs">
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_caps_indicator()}</span>
          <input type="checkbox" bind:checked={capsIndicator} class="size-4" />
        </label>
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_fn_indicator()}</span>
          <input type="checkbox" bind:checked={fnIndicator} class="size-4" />
        </label>
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_win_indicator()}</span>
          <input
            type="checkbox"
            bind:checked={winLockIndicator}
            class="size-4"
          />
        </label>
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_tactile_light()}</span>
          <input type="checkbox" bind:checked={tactileLight} class="size-4" />
        </label>

        <label class="block space-y-1 pt-2">
          <span class="text-muted-foreground">{m.label_sleep_timeout()}</span>
          <select
            bind:value={sleepTimeoutSecs}
            class="w-full rounded-md border border-input bg-background px-2.5 py-1.5 text-xs"
          >
            {#each SLEEP_TIMEOUT_OPTIONS as secs (secs)}
              <option value={secs}>
                {formatSleepTimeout(secs, m.value_never())}
              </option>
            {/each}
          </select>
        </label>
      </div>
    </div>
  </section>

  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="text-sm font-semibold">{m.section_per_key_lighting()}</h2>
      <div class="flex flex-wrap gap-1.5 text-xs">
        <button
          type="button"
          class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
          onclick={() => (selectedIndices = keys.map((k) => k.index))}
        >
          {m.select_all()}
        </button>
        <button
          type="button"
          class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
          onclick={() => (selectedIndices = [...FAST_SELECT_WASD])}
        >
          {m.select_wasd()}
        </button>
        <button
          type="button"
          class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
          onclick={() => (selectedIndices = [...FAST_SELECT_NUMBERS])}
        >
          {m.select_numbers()}
        </button>
        <button
          type="button"
          class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
          onclick={() => (selectedIndices = [...FAST_SELECT_ALPHAS])}
        >
          {m.select_alphas()}
        </button>
        <button
          type="button"
          class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
          onclick={invertSelection}
        >
          {m.select_invert()}
        </button>
        <button
          type="button"
          class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
          onclick={() => (selectedIndices = [])}
        >
          {m.select_none()}
        </button>
      </div>
    </div>

    <p class="mt-1.5 text-xs text-muted-foreground">{m.drag_select_hint()}</p>

    <div class="mt-3">
      <KeyboardGrid
        {keys}
        mode="lighting"
        perKeyRgb={lighting.perKey}
        {selectedIndices}
        onSelect={toggleKeySelection}
        onSelectMany={(indices) => (selectedIndices = indices)}
      />
    </div>

    <div class="mt-3 flex flex-wrap items-center justify-between gap-3 text-xs">
      <div class="flex flex-wrap items-center gap-3">
        <span class="text-muted-foreground">
          {m.per_key_selected_count()}:
          <strong class="text-foreground">{selectedIndices.length}</strong>
        </span>

        <div class="flex gap-1">
          <button
            type="button"
            class={`rounded border px-2.5 py-1 font-medium ${
              perKeyMode === "dynamic"
                ? "border-primary bg-primary text-primary-foreground"
                : "border-border bg-background hover:bg-accent"
            }`}
            onclick={() => (perKeyMode = "dynamic")}
          >
            {m.per_key_mode_dynamic()}
          </button>
          <button
            type="button"
            class={`rounded border px-2.5 py-1 font-medium ${
              perKeyMode === "static"
                ? "border-primary bg-primary text-primary-foreground"
                : "border-border bg-background hover:bg-accent"
            }`}
            onclick={() => (perKeyMode = "static")}
          >
            {m.per_key_mode_static()}
          </button>
        </div>

        <input
          type="color"
          value={rgbToHex(perKeyColor)}
          oninput={(e) => handleColorHex(e.currentTarget.value)}
          class="h-7 w-10 cursor-pointer rounded border border-border bg-background p-0.5"
        />

        <label class="flex items-center gap-1 font-mono">
          R
          <input
            type="number"
            min="0"
            max="255"
            value={perKeyColor.r}
            oninput={(e) =>
              (perKeyColor = {
                ...perKeyColor,
                r: clampByte(Number(e.currentTarget.value)),
              })}
            class="w-14 rounded border border-input bg-background px-1.5 py-1"
          />
        </label>
        <label class="flex items-center gap-1 font-mono">
          G
          <input
            type="number"
            min="0"
            max="255"
            value={perKeyColor.g}
            oninput={(e) =>
              (perKeyColor = {
                ...perKeyColor,
                g: clampByte(Number(e.currentTarget.value)),
              })}
            class="w-14 rounded border border-input bg-background px-1.5 py-1"
          />
        </label>
        <label class="flex items-center gap-1 font-mono">
          B
          <input
            type="number"
            min="0"
            max="255"
            value={perKeyColor.b}
            oninput={(e) =>
              (perKeyColor = {
                ...perKeyColor,
                b: clampByte(Number(e.currentTarget.value)),
              })}
            class="w-14 rounded border border-input bg-background px-1.5 py-1"
          />
        </label>
      </div>

      <button
        type="button"
        class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
        disabled={busy || selectedIndices.length === 0}
        onclick={handleApplyPerKey}
      >
        {m.per_key_apply()}
      </button>
    </div>
  </section>
</div>
