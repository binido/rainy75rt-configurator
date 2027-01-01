<script lang="ts">
  import { m } from "../../paraglide/messages.js";
  import { formatUmAsMm } from "$lib/format.js";
  import {
    FAST_SELECT_ALPHAS,
    FAST_SELECT_NUMBERS,
    FAST_SELECT_WASD,
  } from "$lib/layout.js";
  import KeyboardGrid from "./KeyboardGrid.svelte";
  import type {
    GamePresetInfo,
    KeyEntry,
    KeyMode,
    PerformanceConfig,
    PerformanceUpdate,
  } from "$lib/types.js";

  interface Props {
    keys: KeyEntry[];
    performance: PerformanceConfig;
    presets: GamePresetInfo[];
    busy: boolean;
    onApplyPerformance: (update: PerformanceUpdate) => void;
    onApplyPreset: (presetId: string, enableSocdAd: boolean) => void;
  }

  let {
    keys,
    performance,
    presets,
    busy,
    onApplyPerformance,
    onApplyPreset,
  }: Props = $props();

  let selectedIndices = $state<number[]>([32, 46, 47, 48]);
  let modeKind = $state<"normal" | "rapidTrigger" | "rapidTriggerPro">(
    "normal",
  );
  let normalPressUm = $state(1600);
  let normalReturnUm = $state(800);
  let allowEqualNormal = $state(false);
  let allowSub01Mm = $state(false);
  let fineStep = $state(true);
  let linkedRt = $state(true);
  let rtPressUm = $state(50);
  let rtReturnUm = $state(30);
  let topDeadZoneUm = $state(1000);
  let bottomDeadZoneUm = $state(0);
  let rtProInitialPressUm = $state(1000);
  let presetSocdAd = $state<Record<string, boolean>>({});

  const rtStep = $derived(fineStep ? 5 : 10);
  const rtMinUm = $derived(allowSub01Mm ? 10 : 100);
  const showLowThresholdWarning = $derived(
    modeKind !== "normal" && (rtPressUm <= 100 || rtReturnUm <= 100),
  );

  function syncFromKey(index: number) {
    const mode = performance.modes[index];
    if (mode?.kind === "rapidTrigger") {
      modeKind = "rapidTrigger";
    } else if (mode?.kind === "rapidTriggerPro") {
      modeKind = "rapidTriggerPro";
    } else {
      modeKind = "normal";
    }

    const np = performance.normalPressUm[index] ?? 1600;
    const nr = performance.normalReturnUm[index] ?? 800;
    const rtp = performance.rtPressUm[index] ?? 50;
    const rtr = performance.rtReturnUm[index] ?? 30;
    normalPressUm = np;
    normalReturnUm = nr;
    allowEqualNormal = np < 150 || np - nr < 100;
    rtPressUm = rtp;
    rtReturnUm = rtr;
    allowSub01Mm = rtp < 100 || rtr < 100;
    linkedRt = rtp === rtr;
    topDeadZoneUm = performance.topDeadZoneUm[index] ?? 1000;
    bottomDeadZoneUm = performance.bottomDeadZoneUm[index] ?? 0;
    rtProInitialPressUm = performance.rtProInitialPressUm[index] ?? 1000;
  }

  $effect(() => {
    const rep = selectedIndices.length > 0 ? Math.min(...selectedIndices) : 0;
    syncFromKey(rep);
  });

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

  function handleNormalPressChange(nextPress: number) {
    normalPressUm = nextPress;
    if (nextPress < 150) {
      allowEqualNormal = true;
      normalReturnUm = nextPress;
      return;
    }
    const maxReturn = allowEqualNormal
      ? nextPress
      : Math.max(100, nextPress - 100);
    if (normalReturnUm > maxReturn) {
      normalReturnUm = maxReturn;
    }
  }

  function handleNormalReturnChange(nextReturn: number) {
    const maxReturn = allowEqualNormal
      ? normalPressUm
      : Math.max(100, normalPressUm - 100);
    normalReturnUm = Math.min(nextReturn, maxReturn);
  }

  function handleAllowEqualToggle(checked: boolean) {
    if (!checked && normalPressUm < 150) {
      allowEqualNormal = true;
      return;
    }
    allowEqualNormal = checked;
    if (!checked) {
      const maxReturn = Math.max(100, normalPressUm - 100);
      if (normalReturnUm > maxReturn) {
        normalReturnUm = maxReturn;
      }
    }
  }

  function handleAllowSub01Toggle(checked: boolean) {
    allowSub01Mm = checked;
    if (!checked) {
      if (rtPressUm < 100) rtPressUm = 100;
      if (rtReturnUm < 100) rtReturnUm = 100;
    }
  }

  function handleLinkedRtChange(val: number) {
    rtPressUm = val;
    rtReturnUm = val;
  }

  function buildKeyMode(): KeyMode {
    if (modeKind === "rapidTrigger") return { kind: "rapidTrigger" };
    if (modeKind === "rapidTriggerPro") return { kind: "rapidTriggerPro" };
    return { kind: "normal" };
  }

  function handleApplyModeOnly() {
    if (selectedIndices.length === 0) return;
    onApplyPerformance({
      keyIndices: [...selectedIndices],
      mode: buildKeyMode(),
    });
  }

  function handleApplyAll() {
    if (selectedIndices.length === 0) return;
    onApplyPerformance({
      keyIndices: [...selectedIndices],
      mode: buildKeyMode(),
      normalPressUm,
      normalReturnUm,
      allowEqualNormal,
      rtPressUm,
      rtReturnUm,
      topDeadZoneUm,
      bottomDeadZoneUm,
      rtProInitialPressUm,
    });
  }
</script>

<div class="space-y-4">
  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="text-sm font-semibold">{m.section_performance()}</h2>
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

    <p class="mt-2 text-xs text-muted-foreground">
      {m.perf_hint()}
      {m.drag_select_hint()}
    </p>

    <div class="mt-3">
      <KeyboardGrid
        {keys}
        mode="performance"
        {performance}
        {selectedIndices}
        onSelect={toggleKeySelection}
        onSelectMany={(indices) => (selectedIndices = indices)}
      />
    </div>

    <div class="mt-4 flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-2 text-xs">
        <span class="text-muted-foreground">
          {m.per_key_selected_count()}:
          <strong class="text-foreground">{selectedIndices.length}</strong>
        </span>
        <div class="flex gap-1.5">
          <button
            type="button"
            class={`rounded-md border px-2.5 py-1 font-medium ${
              modeKind === "normal"
                ? "border-primary bg-primary text-primary-foreground"
                : "border-border bg-background hover:bg-accent"
            }`}
            onclick={() => (modeKind = "normal")}
          >
            {m.perf_mode_normal()}
          </button>
          <button
            type="button"
            class={`rounded-md border px-2.5 py-1 font-medium ${
              modeKind === "rapidTrigger"
                ? "border-primary bg-primary text-primary-foreground"
                : "border-border bg-background hover:bg-accent"
            }`}
            onclick={() => (modeKind = "rapidTrigger")}
          >
            {m.perf_mode_rt()}
          </button>
          <button
            type="button"
            class={`rounded-md border px-2.5 py-1 font-medium ${
              modeKind === "rapidTriggerPro"
                ? "border-primary bg-primary text-primary-foreground"
                : "border-border bg-background hover:bg-accent"
            }`}
            onclick={() => (modeKind = "rapidTriggerPro")}
          >
            {m.perf_mode_rt_pro()}
          </button>
        </div>
      </div>

      <div class="flex flex-wrap gap-2">
        <button
          type="button"
          class="rounded-md border border-border bg-background px-3 py-1.5 text-xs font-medium hover:bg-accent disabled:opacity-50"
          disabled={busy || selectedIndices.length === 0}
          onclick={handleApplyModeOnly}
        >
          {m.perf_apply_mode_only()}
        </button>
        <button
          type="button"
          class="rounded-md bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
          disabled={busy || selectedIndices.length === 0}
          onclick={handleApplyAll}
        >
          {m.perf_apply_all()}
        </button>
      </div>
    </div>

    {#if showLowThresholdWarning}
      <div
        role="alert"
        class="mt-3 rounded-md border border-amber-500/40 bg-amber-500/10 p-2.5 text-xs text-amber-800 dark:text-amber-300"
      >
        {m.perf_low_threshold_warning()}
      </div>
    {/if}

    <div class="mt-4 grid grid-cols-1 gap-4 text-xs md:grid-cols-2">
      <div class="space-y-3 rounded-md border border-border/70 p-3">
        <div class="font-medium">{m.perf_mode_normal()}</div>

        <label class="block space-y-1">
          <span class="flex justify-between">
            <span class="text-muted-foreground">{m.perf_normal_press()}</span>
            <span class="font-mono">{formatUmAsMm(normalPressUm)}</span>
          </span>
          <input
            type="range"
            min="100"
            max="3300"
            step="10"
            value={normalPressUm}
            disabled={modeKind !== "normal"}
            oninput={(e) =>
              handleNormalPressChange(Number(e.currentTarget.value))}
            class="w-full"
          />
        </label>

        <label class="block space-y-1">
          <span class="flex justify-between">
            <span class="text-muted-foreground">{m.perf_normal_return()}</span>
            <span class="font-mono">{formatUmAsMm(normalReturnUm)}</span>
          </span>
          <input
            type="range"
            min="100"
            max={allowEqualNormal
              ? normalPressUm
              : Math.max(100, normalPressUm - 100)}
            step="10"
            value={normalReturnUm}
            disabled={modeKind !== "normal" || normalPressUm < 150}
            oninput={(e) =>
              handleNormalReturnChange(Number(e.currentTarget.value))}
            class="w-full"
          />
        </label>

        <label class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">{m.perf_allow_equal()}</span>
          <input
            type="checkbox"
            checked={allowEqualNormal}
            disabled={modeKind !== "normal" || normalPressUm < 150}
            onchange={(e) => handleAllowEqualToggle(e.currentTarget.checked)}
            class="size-4"
          />
        </label>
      </div>

      <div class="space-y-3 rounded-md border border-border/70 p-3">
        <div class="font-medium">
          {m.perf_mode_rt()} / {m.perf_mode_rt_pro()}
        </div>

        <div class="flex flex-wrap gap-x-4 gap-y-1.5">
          <label class="flex items-center gap-1.5">
            <input
              type="checkbox"
              checked={allowSub01Mm}
              onchange={(e) => handleAllowSub01Toggle(e.currentTarget.checked)}
              class="size-3.5"
            />
            <span class="text-muted-foreground">{m.perf_allow_sub_01()}</span>
          </label>
          <label class="flex items-center gap-1.5">
            <input type="checkbox" bind:checked={fineStep} class="size-3.5" />
            <span class="text-muted-foreground">{m.perf_fine_step()}</span>
          </label>
          <label class="flex items-center gap-1.5">
            <input type="checkbox" bind:checked={linkedRt} class="size-3.5" />
            <span class="text-muted-foreground">{m.perf_linked_rt()}</span>
          </label>
        </div>

        {#if modeKind === "rapidTriggerPro"}
          <label class="block space-y-1">
            <span class="flex justify-between">
              <span class="text-muted-foreground">
                {m.perf_rt_pro_initial()}
              </span>
              <span class="font-mono">{formatUmAsMm(rtProInitialPressUm)}</span>
            </span>
            <input
              type="range"
              min="100"
              max="3300"
              step="10"
              bind:value={rtProInitialPressUm}
              class="w-full"
            />
          </label>
        {/if}

        {#if linkedRt}
          <label class="block space-y-1">
            <span class="flex justify-between">
              <span class="text-muted-foreground">{m.perf_rt_combined()}</span>
              <span class="font-mono">{formatUmAsMm(rtPressUm)}</span>
            </span>
            <input
              type="range"
              min={rtMinUm}
              max="1000"
              step={rtStep}
              value={rtPressUm}
              oninput={(e) =>
                handleLinkedRtChange(Number(e.currentTarget.value))}
              class="w-full"
            />
          </label>
        {:else}
          <label class="block space-y-1">
            <span class="flex justify-between">
              <span class="text-muted-foreground">{m.perf_rt_press()}</span>
              <span class="font-mono">{formatUmAsMm(rtPressUm)}</span>
            </span>
            <input
              type="range"
              min={rtMinUm}
              max="1000"
              step={rtStep}
              bind:value={rtPressUm}
              class="w-full"
            />
          </label>
          <label class="block space-y-1">
            <span class="flex justify-between">
              <span class="text-muted-foreground">{m.perf_rt_return()}</span>
              <span class="font-mono">{formatUmAsMm(rtReturnUm)}</span>
            </span>
            <input
              type="range"
              min={rtMinUm}
              max="1000"
              step={rtStep}
              bind:value={rtReturnUm}
              class="w-full"
            />
          </label>
        {/if}

        <div class="grid grid-cols-2 gap-3">
          <label class="block space-y-1">
            <span class="flex justify-between">
              <span class="text-muted-foreground">{m.perf_top_dead()}</span>
              <span class="font-mono">{formatUmAsMm(topDeadZoneUm)}</span>
            </span>
            <input
              type="range"
              min="0"
              max="1000"
              step={rtStep}
              bind:value={topDeadZoneUm}
              class="w-full"
            />
          </label>
          <label class="block space-y-1">
            <span class="flex justify-between">
              <span class="text-muted-foreground">{m.perf_bottom_dead()}</span>
              <span class="font-mono">{formatUmAsMm(bottomDeadZoneUm)}</span>
            </span>
            <input
              type="range"
              min="0"
              max="1000"
              step={rtStep}
              bind:value={bottomDeadZoneUm}
              class="w-full"
            />
          </label>
        </div>
      </div>
    </div>
  </section>

  <section class="rounded-lg border border-border bg-card p-4">
    <h2 class="text-sm font-semibold">{m.perf_presets_title()}</h2>
    <div class="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2">
      {#each presets as preset (preset.id)}
        <div
          class="flex flex-col justify-between gap-2 rounded-md border border-border p-3 text-xs"
        >
          <div>
            <div class="font-medium">{preset.name}</div>
            <p class="mt-1 text-muted-foreground">{preset.description}</p>
          </div>
          <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
            {#if preset.supportsSocdAd}
              <label class="flex items-center gap-1.5 text-muted-foreground">
                <input
                  type="checkbox"
                  checked={Boolean(presetSocdAd[preset.id])}
                  onchange={(e) =>
                    (presetSocdAd = {
                      ...presetSocdAd,
                      [preset.id]: e.currentTarget.checked,
                    })}
                  class="size-3.5"
                />
                <span>{m.perf_preset_socd_ad()}</span>
              </label>
            {:else}
              <span></span>
            {/if}
            <button
              type="button"
              class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
              disabled={busy}
              onclick={() =>
                onApplyPreset(preset.id, Boolean(presetSocdAd[preset.id]))}
            >
              {m.perf_preset_apply()}
            </button>
          </div>
        </div>
      {/each}
    </div>
  </section>
</div>
