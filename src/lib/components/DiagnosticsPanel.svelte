<script lang="ts">
  import { m } from "../../paraglide/messages.js";
  import { formatUmAsMm } from "$lib/format.js";
  import {
    FAST_SELECT_ALPHAS,
    FAST_SELECT_NUMBERS,
    FAST_SELECT_WASD,
    rgbToHex,
  } from "$lib/layout.js";
  import KeyboardGrid from "./KeyboardGrid.svelte";
  import type {
    CalibrationApplyResult,
    CalibrationConfig,
    CalibrationSessionSnapshot,
    KeyEntry,
    SwitchPresetInfo,
    SwitchType,
    TelemetryFrame,
  } from "$lib/types.js";

  interface Props {
    keys: KeyEntry[];
    switches: SwitchType[];
    switchPresets: SwitchPresetInfo[];
    calibration: CalibrationConfig;
    testerRunning: boolean;
    telemetry: TelemetryFrame | null;
    telemetryFrames: number;
    calibrationRunning: boolean;
    calibrationProgress: CalibrationSessionSnapshot | null;
    lastCalibrationResult: CalibrationApplyResult | null;
    busy: boolean;
    onStartTester: () => void;
    onStopTester: () => void;
    onSetSwitchBodies: (keyIndices: number[], switchType: SwitchType) => void;
    onSetAutoCalibration: (enabled: boolean, save: boolean) => void;
    onStartCalibration: () => void;
    onCancelCalibration: () => void;
    onFinishCalibration: (save: boolean) => void;
    onUndoCalibration: () => void;
  }

  let {
    keys,
    switches,
    switchPresets,
    calibration,
    testerRunning,
    telemetry,
    telemetryFrames,
    calibrationRunning,
    calibrationProgress,
    lastCalibrationResult,
    busy,
    onStartTester,
    onStopTester,
    onSetSwitchBodies,
    onSetAutoCalibration,
    onStartCalibration,
    onCancelCalibration,
    onFinishCalibration,
    onUndoCalibration,
  }: Props = $props();

  let subTab = $state<"tester" | "switches" | "calibration">("tester");
  let inspectedKey = $state<number>(32); // W
  let selectedSwitchKeys = $state<number[]>([32, 46, 47, 48]);
  let chosenSwitchRaw = $state<number>(1);
  let pendingSwitchConfirm = $state(false);
  let saveAutoCalibImmediately = $state(true);
  let saveManualCalibToFlash = $state(true);
  let showCalibTable = $state(false);

  const inspectedCalKey = $derived(
    calibrationProgress?.keys[inspectedKey] ?? null,
  );

  const inspectedEntry = $derived(keys[inspectedKey] ?? null);
  const inspectedPreset = $derived.by(() => {
    const sw = switches[inspectedKey];
    return (
      switchPresets.find((p) => p.switchType.kind === sw?.kind) ??
      switchPresets[1] ??
      null
    );
  });
  const inspectedHeightUm = $derived(telemetry?.heightsUm[inspectedKey] ?? 0);
  const inspectedRaw = $derived(telemetry?.rawAdc[inspectedKey] ?? 0);
  const inspectedPct = $derived.by(() => {
    if (!telemetry || telemetry.averaged) return 0;
    const maxUm = inspectedPreset?.travelUm ?? 3375;
    if (inspectedHeightUm <= 0 || maxUm <= 0) return 0;
    if (inspectedHeightUm > maxUm - 3) return 100;
    return Math.min(100, Math.ceil((inspectedHeightUm * 100) / maxUm));
  });

  function switchSubTab(next: "tester" | "switches" | "calibration") {
    if (subTab === "tester" && next !== "tester" && testerRunning) {
      onStopTester();
    }
    if (
      subTab === "calibration" &&
      next !== "calibration" &&
      calibrationRunning
    ) {
      onCancelCalibration();
    }
    subTab = next;
  }

  function toggleSwitchKey(index: number) {
    if (selectedSwitchKeys.includes(index)) {
      selectedSwitchKeys = selectedSwitchKeys.filter((i) => i !== index);
    } else {
      selectedSwitchKeys = [...selectedSwitchKeys, index];
    }
  }

  function invertSwitchKeys() {
    const current = new Set(selectedSwitchKeys);
    selectedSwitchKeys = keys
      .map((k) => k.index)
      .filter((idx) => !current.has(idx));
  }

  function handleApplySwitch(confirmed: boolean) {
    if (selectedSwitchKeys.length === 0) return;
    if (!confirmed) {
      pendingSwitchConfirm = true;
      return;
    }
    const preset = switchPresets.find((p) => p.rawId === chosenSwitchRaw);
    if (!preset) return;
    pendingSwitchConfirm = false;
    onSetSwitchBodies([...selectedSwitchKeys], preset.switchType);
  }
</script>

<div class="space-y-4">
  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex gap-1.5 text-xs">
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 font-medium ${
            subTab === "tester"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => switchSubTab("tester")}
        >
          {m.diag_subtab_tester()}
        </button>
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 font-medium ${
            subTab === "switches"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => switchSubTab("switches")}
        >
          {m.diag_subtab_switches()}
        </button>
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 font-medium ${
            subTab === "calibration"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => switchSubTab("calibration")}
        >
          {m.diag_subtab_calibration()}
        </button>
      </div>

      {#if subTab === "tester"}
        <div class="flex items-center gap-3 text-xs">
          <span class="font-mono text-muted-foreground">
            {m.tester_frames_label()}: {telemetryFrames}
          </span>
          {#if testerRunning}
            <button
              type="button"
              class="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-1.5 font-medium text-destructive hover:bg-destructive/20"
              onclick={onStopTester}
            >
              {m.tester_stop()}
            </button>
          {:else}
            <button
              type="button"
              class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
              disabled={busy}
              onclick={onStartTester}
            >
              {m.tester_start()}
            </button>
          {/if}
        </div>
      {/if}
    </div>

    {#if subTab === "tester"}
      <p class="mt-2 text-xs text-muted-foreground">{m.tester_hint()}</p>

      <div class="mt-3">
        <KeyboardGrid
          {keys}
          mode="tester"
          {switches}
          {switchPresets}
          {telemetry}
          selectedIndices={[inspectedKey]}
          onSelect={(idx) => (inspectedKey = idx)}
        />
      </div>

      {#if inspectedEntry}
        <div
          class="mt-4 grid grid-cols-1 gap-3 rounded-md border border-border/70 p-3 text-xs sm:grid-cols-3"
        >
          <div>
            <div class="text-muted-foreground">{m.tester_selected_key()}</div>
            <div class="mt-1 font-mono font-semibold">
              #{inspectedEntry.index}
              {inspectedEntry.mainLabel}
              ({inspectedPreset?.name ?? "-"})
            </div>
          </div>
          <div>
            <div class="text-muted-foreground">{m.tester_live_depth()}</div>
            <div class="mt-1 font-mono font-semibold">
              {formatUmAsMm(inspectedHeightUm)} ({inspectedPct}%)
            </div>
            <div class="mt-1.5 h-2 w-full overflow-hidden rounded bg-muted">
              <div
                class="h-full bg-emerald-500 transition-[width] duration-75"
                style={`width: ${inspectedPct}%;`}
              ></div>
            </div>
          </div>
          <div>
            <div class="text-muted-foreground">{m.tester_live_raw()}</div>
            <div class="mt-1 font-mono">
              {inspectedRaw} / {inspectedRaw >> 4}
            </div>
            <div class="mt-1 text-muted-foreground">
              {m.tester_calib_bounds()}:
              <span class="font-mono text-foreground">
                {calibration.topAdc[inspectedKey] ?? 0} /
                {calibration.bottomAdc[inspectedKey] ?? 0}
              </span>
            </div>
          </div>
        </div>
      {/if}
    {:else if subTab === "switches"}
      <div class="mt-3 flex flex-wrap items-center justify-between gap-2">
        <p class="text-xs text-muted-foreground">
          {m.switches_hint()}
          {m.drag_select_hint()}
        </p>
        <div class="flex flex-wrap gap-1.5 text-xs">
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
            onclick={() => (selectedSwitchKeys = keys.map((k) => k.index))}
          >
            {m.select_all()}
          </button>
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
            onclick={() => (selectedSwitchKeys = [...FAST_SELECT_WASD])}
          >
            {m.select_wasd()}
          </button>
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
            onclick={() => (selectedSwitchKeys = [...FAST_SELECT_NUMBERS])}
          >
            {m.select_numbers()}
          </button>
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
            onclick={() => (selectedSwitchKeys = [...FAST_SELECT_ALPHAS])}
          >
            {m.select_alphas()}
          </button>
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
            onclick={invertSwitchKeys}
          >
            {m.select_invert()}
          </button>
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1 hover:bg-accent"
            onclick={() => (selectedSwitchKeys = [])}
          >
            {m.select_none()}
          </button>
        </div>
      </div>

      <div class="mt-3">
        <KeyboardGrid
          {keys}
          mode="switches"
          {switches}
          {switchPresets}
          selectedIndices={selectedSwitchKeys}
          onSelect={toggleSwitchKey}
          onSelectMany={(indices) => (selectedSwitchKeys = indices)}
        />
      </div>

      {#if pendingSwitchConfirm}
        <div
          role="alert"
          class="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-xs"
        >
          <span>{m.switches_warning()}</span>
          <div class="flex gap-2">
            <button
              type="button"
              class="rounded bg-primary px-2.5 py-1 font-medium text-primary-foreground"
              disabled={busy}
              onclick={() => handleApplySwitch(true)}
            >
              {m.switches_confirm_apply()}
            </button>
            <button
              type="button"
              class="rounded border border-border bg-background px-2.5 py-1"
              onclick={() => (pendingSwitchConfirm = false)}
            >
              {m.action_cancel()}
            </button>
          </div>
        </div>
      {/if}

      <div
        class="mt-3 grid grid-cols-1 gap-2 text-xs sm:grid-cols-2 lg:grid-cols-4"
      >
        {#each switchPresets as preset (preset.rawId)}
          <button
            type="button"
            class={`flex items-center justify-between rounded-md border p-2.5 text-left ${
              chosenSwitchRaw === preset.rawId
                ? "border-primary bg-primary/10 ring-1 ring-primary"
                : "border-border bg-background hover:bg-accent"
            }`}
            onclick={() => (chosenSwitchRaw = preset.rawId)}
          >
            <span class="flex items-center gap-2">
              <span
                class="inline-block size-3 rounded-full border border-border"
                style={`background-color: ${rgbToHex(preset.color)};`}
              ></span>
              <span class="font-medium">{preset.name}</span>
            </span>
            <span class="font-mono text-muted-foreground">
              {formatUmAsMm(preset.travelUm)}
            </span>
          </button>
        {/each}
      </div>

      <div class="mt-3 flex items-center justify-between text-xs">
        <span class="text-muted-foreground">
          {m.per_key_selected_count()}:
          <strong class="text-foreground">{selectedSwitchKeys.length}</strong>
        </span>
        <button
          type="button"
          class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
          disabled={busy || selectedSwitchKeys.length === 0}
          onclick={() => handleApplySwitch(false)}
        >
          {m.switches_apply()}
        </button>
      </div>
    {:else}
      <div class="mt-4 space-y-4 text-xs">
        <div class="rounded-md border border-border/80 p-3.5">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <div class="font-semibold">{m.calib_manual_title()}</div>
              <p class="mt-0.5 text-muted-foreground">
                {m.calib_manual_hint()}
              </p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
              {#if calibrationRunning}
                <span class="font-mono text-muted-foreground">
                  {m.calib_manual_progress()}:
                  <strong class="text-foreground">
                    {calibrationProgress?.calibratedCount ?? 0} / 81
                  </strong>
                </span>
                <button
                  type="button"
                  class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                  disabled={busy || !calibrationProgress?.canFinish}
                  onclick={() => onFinishCalibration(saveManualCalibToFlash)}
                >
                  {m.calib_manual_finish()}
                </button>
                <button
                  type="button"
                  class="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-1.5 font-medium text-destructive hover:bg-destructive/20 disabled:opacity-50"
                  disabled={busy}
                  onclick={onCancelCalibration}
                >
                  {m.calib_manual_cancel()}
                </button>
              {:else}
                <button
                  type="button"
                  class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                  disabled={busy}
                  onclick={onStartCalibration}
                >
                  {m.calib_manual_start()}
                </button>
              {/if}
            </div>
          </div>

          <label class="mt-2.5 flex items-center gap-2 text-muted-foreground">
            <input
              type="checkbox"
              bind:checked={saveManualCalibToFlash}
              disabled={busy}
              class="size-3.5"
            />
            <span>{m.calib_manual_save_flash()}</span>
          </label>

          {#if calibrationRunning}
            <div class="mt-3">
              <KeyboardGrid
                {keys}
                mode="calibration"
                calibrationSession={calibrationProgress}
                selectedIndices={[inspectedKey]}
                onSelect={(idx) => (inspectedKey = idx)}
              />
            </div>

            {#if inspectedEntry && inspectedCalKey}
              <div
                class="mt-3 grid grid-cols-1 gap-3 rounded-md border border-border/70 bg-background p-2.5 sm:grid-cols-3"
              >
                <div>
                  <div class="text-muted-foreground">
                    {m.tester_selected_key()}
                  </div>
                  <div class="mt-0.5 font-mono font-semibold">
                    #{inspectedEntry.index}
                    {inspectedEntry.mainLabel}
                  </div>
                </div>
                <div>
                  <div class="text-muted-foreground">
                    {m.calib_manual_selected_live()}
                  </div>
                  <div class="mt-0.5 font-mono">
                    {inspectedCalKey.currentAdc >> 4} /
                    {inspectedCalKey.maxAdc >> 4} /
                    {inspectedCalKey.minAdc >> 4}
                  </div>
                </div>
                <div>
                  <div class="text-muted-foreground">
                    {m.calib_manual_span()}
                  </div>
                  <div class="mt-0.5 font-mono">
                    {inspectedCalKey.span}
                    {inspectedCalKey.calibrated ? "(OK)" : "(>7000)"}
                  </div>
                </div>
              </div>
            {/if}
          {/if}

          {#if lastCalibrationResult && !calibrationRunning}
            <div
              class="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-md border border-emerald-500/40 bg-emerald-500/10 p-2.5"
            >
              <span>
                {m.calib_manual_applied()} ({lastCalibrationResult.updatedKeys
                  .length} keys)
              </span>
              <button
                type="button"
                class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
                disabled={busy}
                onclick={onUndoCalibration}
              >
                {m.calib_manual_undo()}
              </button>
            </div>
          {/if}
        </div>

        <div class="rounded-md border border-border/80 p-3">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div class="font-semibold">{m.calib_auto_title()}</div>
              <p class="mt-0.5 text-muted-foreground">{m.calib_auto_hint()}</p>
            </div>
            <input
              type="checkbox"
              checked={calibration.autoCalibrationEnabled}
              disabled={busy || calibrationRunning}
              onchange={(e) =>
                onSetAutoCalibration(
                  e.currentTarget.checked,
                  saveAutoCalibImmediately,
                )}
              class="size-4"
            />
          </div>
          <label class="mt-2 flex items-center gap-2 text-muted-foreground">
            <input
              type="checkbox"
              bind:checked={saveAutoCalibImmediately}
              disabled={calibrationRunning}
              class="size-3.5"
            />
            <span>{m.calib_auto_save()}</span>
          </label>
        </div>

        <div class="rounded-md border border-border/80 p-3">
          <div class="font-semibold">{m.calib_offline_title()}</div>
          <p class="mt-1 text-muted-foreground">{m.calib_offline_steps()}</p>
        </div>

        <div>
          <button
            type="button"
            class="rounded-md border border-border bg-background px-3 py-1.5 font-medium hover:bg-accent"
            onclick={() => (showCalibTable = !showCalibTable)}
          >
            {showCalibTable ? m.calib_hide_table() : m.calib_show_table()}
          </button>

          {#if showCalibTable}
            <div
              class="mt-3 max-h-72 overflow-auto rounded-md border border-border"
            >
              <table class="w-full border-collapse text-left font-mono text-xs">
                <thead class="sticky top-0 bg-muted text-muted-foreground">
                  <tr>
                    <th class="px-2 py-1.5">{m.col_index()}</th>
                    <th class="px-2 py-1.5">{m.col_main()}</th>
                    <th class="px-2 py-1.5">{m.col_adc_top()}</th>
                    <th class="px-2 py-1.5">{m.col_adc_bottom()}</th>
                    <th class="px-2 py-1.5">{m.col_adc_span()}</th>
                  </tr>
                </thead>
                <tbody>
                  {#each keys as key (key.index)}
                    <tr class="border-t border-border/60">
                      <td class="px-2 py-1 text-muted-foreground">
                        {key.index}
                      </td>
                      <td class="px-2 py-1">{key.mainLabel}</td>
                      <td class="px-2 py-1">
                        {calibration.topAdc[key.index]} ({calibration.topAdc[
                          key.index
                        ] >> 4})
                      </td>
                      <td class="px-2 py-1">
                        {calibration.bottomAdc[key.index]} ({calibration
                          .bottomAdc[key.index] >> 4})
                      </td>
                      <td class="px-2 py-1">
                        {Math.abs(
                          (calibration.topAdc[key.index] ?? 0) -
                            (calibration.bottomAdc[key.index] ?? 0),
                        )}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
        </div>
      </div>
    {/if}
  </section>
</div>
