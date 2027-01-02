<script lang="ts">
  import Select from "$lib/components/ui/select.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";

  import { m } from "../../paraglide/messages.js";
  import { effectLabel, formatSleepTimeout } from "$lib/format.js";
  import {
    FAST_SELECT_ALPHAS,
    FAST_SELECT_NUMBERS,
    FAST_SELECT_WASD,
    SLEEP_TIMEOUT_OPTIONS,
  } from "$lib/layout.js";
  import ColorPicker from "./ColorPicker.svelte";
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
  <section class="surface">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="text-lg font-medium">{m.section_per_key_lighting()}</h2>
      <div class="flex flex-wrap gap-1.5 text-xs">
        <Button
          variant="outline"
          size="sm"
          onclick={() => (selectedIndices = keys.map((k) => k.index))}
        >
          {m.select_all()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => (selectedIndices = [...FAST_SELECT_WASD])}
        >
          {m.select_wasd()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => (selectedIndices = [...FAST_SELECT_NUMBERS])}
        >
          {m.select_numbers()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => (selectedIndices = [...FAST_SELECT_ALPHAS])}
        >
          {m.select_alphas()}
        </Button>
        <Button variant="outline" size="sm" onclick={invertSelection}>
          {m.select_invert()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => (selectedIndices = [])}
        >
          {m.select_none()}
        </Button>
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

    <div class="@container mt-4">
      <div
        class="flex flex-col gap-3 @min-[55rem]:flex-row @min-[55rem]:items-center @min-[55rem]:justify-between"
      >
        <div class="flex items-center justify-between gap-4">
          <div class="flex rounded-full bg-muted p-1">
            {#each ["dynamic", "static"] as const as mode (mode)}
              <Button
                size="sm"
                variant="ghost"
                class="px-4 aria-pressed:bg-secondary aria-pressed:text-secondary-foreground"
                aria-pressed={perKeyMode === mode}
                onclick={() => (perKeyMode = mode)}
              >
                {mode === "dynamic"
                  ? m.per_key_mode_dynamic()
                  : m.per_key_mode_static()}
              </Button>
            {/each}
          </div>

          <div class="flex h-10 items-center rounded-full bg-muted pr-1">
            <ColorPicker bind:value={perKeyColor} />
            {#each ["r", "g", "b"] as const as channel (channel)}
              <label
                class="flex items-center gap-1 border-l border-border px-2"
              >
                <span class="text-xs font-medium text-muted-foreground">
                  {channel.toUpperCase()}
                </span>
                <Input
                  type="number"
                  min="0"
                  max="255"
                  value={perKeyColor[channel]}
                  oninput={(e) =>
                    (perKeyColor[channel] = clampByte(
                      Number(e.currentTarget.value),
                    ))}
                  class="h-7 w-9 [appearance:textfield] rounded-sm border-0 px-0 text-center tabular-nums hover:bg-card focus:bg-card [&::-webkit-inner-spin-button]:appearance-none"
                />
              </label>
            {/each}
          </div>
        </div>

        <div class="flex items-center justify-between gap-4">
          <span class="text-xs text-muted-foreground" aria-live="polite">
            {m.per_key_selected_count()}:
            <strong class="font-medium text-foreground tabular-nums">
              {selectedIndices.length}
            </strong>
          </span>
          <Button
            disabled={busy || selectedIndices.length === 0}
            onclick={handleApplyPerKey}
          >
            {m.per_key_apply()}
          </Button>
        </div>
      </div>
    </div>
  </section>

  <section class="surface">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="text-lg font-medium">{m.section_lighting()}</h2>
      <Button disabled={busy} onclick={() => handleApplyGlobal(false)}>
        {m.action_apply()}
      </Button>
    </div>

    {#if pendingHighBrightness}
      <div
        role="alert"
        class="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-xs"
      >
        <span>{m.brightness_warning()}</span>
        <div class="flex gap-2">
          <Button size="sm" onclick={() => handleApplyGlobal(true)}>
            {m.action_confirm_high_brightness()}
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={() => (pendingHighBrightness = false)}
          >
            {m.action_cancel()}
          </Button>
        </div>
      </div>
    {/if}

    <div class="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
      <div class="space-y-3 text-xs">
        <label class="flex items-center justify-between gap-2">
          <span class="font-medium">{m.label_backlight()}</span>
          <input type="checkbox" bind:checked={enabled} />
        </label>

        <div class="flex flex-col gap-2">
          <span class="text-muted-foreground">{m.label_effect()}</span>
          <Select
            label={m.label_effect()}
            value={effectOptionId}
            onchange={(next) => (effectOptionId = next)}
            options={effects.map((preset) => ({
              value: preset.optionId,
              label: `#${preset.optionId} ${effectLabel(preset)}`,
            }))}
          />
        </div>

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
          <input type="checkbox" bind:checked={capsIndicator} />
        </label>
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_fn_indicator()}</span>
          <input type="checkbox" bind:checked={fnIndicator} />
        </label>
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_win_indicator()}</span>
          <input type="checkbox" bind:checked={winLockIndicator} />
        </label>
        <label class="flex items-center justify-between gap-2">
          <span>{m.label_tactile_light()}</span>
          <input type="checkbox" bind:checked={tactileLight} />
        </label>

        <div class="flex flex-col gap-2 pt-2">
          <span class="text-muted-foreground">{m.label_sleep_timeout()}</span>
          <Select
            label={m.label_sleep_timeout()}
            value={sleepTimeoutSecs}
            onchange={(next) => (sleepTimeoutSecs = next)}
            options={SLEEP_TIMEOUT_OPTIONS.map((secs) => ({
              value: secs,
              label: formatSleepTimeout(secs, m.value_never()),
            }))}
          />
        </div>
      </div>
    </div>
  </section>
</div>
