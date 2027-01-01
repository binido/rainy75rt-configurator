<script lang="ts">
  import { onMount } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import {
    AlertCircle,
    CheckCircle2,
    Cpu,
    Download,
    Keyboard,
    Plug,
    RefreshCw,
    Save,
    SlidersHorizontal,
    Sun,
    Unplug,
    Upload,
  } from "@lucide/svelte";
  import { m } from "./paraglide/messages.js";
  import { getLocale, setLocale } from "./paraglide/runtime.js";
  import {
    detectBackupSections,
    downloadBackupJson,
    readBackupFile,
  } from "$lib/backupFile.js";
  import AdvancedKeysPanel from "$lib/components/AdvancedKeysPanel.svelte";
  import DiagnosticsPanel from "$lib/components/DiagnosticsPanel.svelte";
  import KeymapPanel from "$lib/components/KeymapPanel.svelte";
  import LightingPanel from "$lib/components/LightingPanel.svelte";
  import PerformancePanel from "$lib/components/PerformancePanel.svelte";
  import ProfilesPanel from "$lib/components/ProfilesPanel.svelte";
  import {
    applyGamePreset,
    applySocdQuickSetup,
    clearAdvancedKey,
    clearAllSocdOverrides,
    clearKeyMapping,
    clearSocdOverride,
    connectDevice,
    detectDevices,
    disconnectDevice,
    exportConfigBackup,
    exportConfigSections,
    getConnectionStatus,
    getDeviceInfo,
    getDynamicEffects,
    getGamePresets,
    getSupportedKeycodes,
    getSwitchPresets,
    importConfig,
    isDesktopRuntime,
    normalizeIpcError,
    onKeyTesterFrame,
    onKeyTesterStopped,
    readAdvancedKeySlot,
    readDeviceConfig,
    restoreConfigBackup,
    saveToFlash,
    setAutoCalibration,
    setComboKey,
    setDksKey,
    setKeyMapping,
    setProfileEnabled,
    setProfileName,
    setSocdOverride,
    setSwitchBodies,
    startKeyTester,
    stopKeyTester,
    switchProfile,
    updateLightingGlobal,
    updatePerKeyLighting,
    updatePerformance,
  } from "$lib/ipc.js";
  import {
    countKeyModes,
    countSwitches,
    formatHex16,
    formatHex8,
    formatIntRange,
    formatSleepTimeout,
    formatUmAsMm,
    formatUmRange,
    modeLabel,
    summarizeKeymap,
    switchLabel,
  } from "$lib/format.js";
  import type {
    AdvancedKeySlot,
    BackupRestoreScope,
    ComboKeyConfig,
    ConfigBackup,
    ConnectionStatus,
    DetectedDevice,
    DeviceSnapshot,
    DksKeyConfig,
    DynamicEffectPreset,
    GamePresetInfo,
    ImportOptions,
    IpcError,
    KeyLayer,
    KeycodeInfo,
    LightingGlobalUpdate,
    PerKeyLightingUpdate,
    PerformanceUpdate,
    SocdQuickPair,
    SwitchPresetInfo,
    SwitchType,
    TelemetryFrame,
  } from "$lib/types.js";

  const prefersDark = new MediaQuery("prefers-color-scheme: dark");
  $effect(() => {
    document.documentElement.classList.toggle("dark", prefersDark.current);
  });

  const inDesktop = isDesktopRuntime();
  let locale = $state(getLocale());
  let busy = $state(false);
  let devices = $state<DetectedDevice[]>([]);
  let keycodes = $state<KeycodeInfo[]>([]);
  let effects = $state<DynamicEffectPreset[]>([]);
  let presets = $state<GamePresetInfo[]>([]);
  let switchPresets = $state<SwitchPresetInfo[]>([]);
  let status = $state<ConnectionStatus>({
    connected: false,
    device: null,
    summary: null,
  });
  let snapshot = $state<DeviceSnapshot | null>(null);
  let loadedSlot = $state<AdvancedKeySlot | null>(null);
  let preImportBackup = $state<ConfigBackup | null>(null);
  let testerRunning = $state(false);
  let telemetry = $state<TelemetryFrame | null>(null);
  let telemetryFrames = $state(0);
  let activeTab = $state<
    | "overview"
    | "keymap"
    | "performance"
    | "advanced"
    | "lighting"
    | "profiles"
    | "diagnostics"
  >("overview");
  let hasUnsavedChanges = $state(false);
  let notice = $state<string | null>(null);
  let error = $state<IpcError | null>(null);
  let showAllKeys = $state(false);

  const activeSummary = $derived(status.connected ? status.summary : null);
  const modeCounts = $derived(
    snapshot ? countKeyModes(snapshot.performance.modes) : null,
  );
  const switchSummary = $derived(
    snapshot ? countSwitches(snapshot.switches) : [],
  );
  const keymapSummary = $derived(
    snapshot ? summarizeKeymap(snapshot.keymap.keys) : null,
  );

  function toggleLocale() {
    const next = locale === "en" ? "ru" : "en";
    locale = next;
    setLocale(next, { reload: true });
  }

  async function runAction(action: () => Promise<void>) {
    busy = true;
    error = null;
    notice = null;
    try {
      await action();
    } catch (err) {
      error = normalizeIpcError(err);
      if (
        error.code === "device_disconnected" ||
        error.code === "not_connected"
      ) {
        status = { connected: false, device: null, summary: null };
        snapshot = null;
        hasUnsavedChanges = false;
      }
    } finally {
      busy = false;
    }
  }

  async function handleRefreshDevices() {
    await runAction(async () => {
      devices = await detectDevices();
      status = await getConnectionStatus();
      if (!status.connected) {
        snapshot = null;
        hasUnsavedChanges = false;
      }
    });
  }

  async function handleConnect(path?: string) {
    await runAction(async () => {
      status = await connectDevice(path);
      snapshot = await readDeviceConfig();
      hasUnsavedChanges = false;
    });
  }

  async function handleDisconnect() {
    await runAction(async () => {
      status = await disconnectDevice();
      snapshot = null;
      hasUnsavedChanges = false;
    });
  }

  async function handleRefreshInfo() {
    await runAction(async () => {
      const summary = await getDeviceInfo();
      status = {
        connected: true,
        device: summary.device,
        summary,
      };
    });
  }

  async function handleReadConfig() {
    await runAction(async () => {
      snapshot = await readDeviceConfig();
    });
  }

  async function handleRemapKey(layer: KeyLayer, index: number, code: number) {
    await runAction(async () => {
      const updatedKeymap = await setKeyMapping(layer, index, code);
      if (snapshot) {
        snapshot = { ...snapshot, keymap: updatedKeymap };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleClearKey(layer: KeyLayer, index: number) {
    await runAction(async () => {
      const updatedKeymap = await clearKeyMapping(layer, index);
      if (snapshot) {
        snapshot = { ...snapshot, keymap: updatedKeymap };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleUpdateLightingGlobal(update: LightingGlobalUpdate) {
    await runAction(async () => {
      const updatedLighting = await updateLightingGlobal(update);
      if (snapshot) {
        snapshot = { ...snapshot, lighting: updatedLighting };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleUpdatePerKeyLighting(updates: PerKeyLightingUpdate[]) {
    await runAction(async () => {
      const updatedLighting = await updatePerKeyLighting(updates);
      if (snapshot) {
        snapshot = { ...snapshot, lighting: updatedLighting };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleSaveToFlash() {
    await runAction(async () => {
      await saveToFlash();
      hasUnsavedChanges = false;
      notice = m.status_saved();
    });
  }

  async function handleExportBackup() {
    await runAction(async () => {
      const backup = await exportConfigBackup();
      downloadBackupJson(backup);
      notice = m.status_backup_exported();
    });
  }

  async function handleRestoreFile(event: {
    currentTarget: {
      files: ArrayLike<{ text: () => Promise<string> }> | null;
      value: string;
    };
  }) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    if (!file) return;

    await runAction(async () => {
      const backup = await readBackupFile(file);
      const scope = detectBackupSections(backup);
      snapshot = await restoreConfigBackup(backup, scope, false);
      loadedSlot = null;
      hasUnsavedChanges = true;
      notice = m.status_backup_restored();
    });
  }

  async function handleSwitchProfile(profileIndex: number, saveFirst: boolean) {
    await runAction(async () => {
      if (saveFirst) {
        await saveToFlash();
      }
      const next = await switchProfile(profileIndex);
      snapshot = next;
      loadedSlot = null;
      hasUnsavedChanges = false;
      if (status.summary) {
        const activeName =
          next.profiles.profiles[next.profiles.activeIndex]?.name ?? "";
        status = {
          ...status,
          summary: {
            ...status.summary,
            activeProfileIndex: next.profiles.activeIndex,
            activeProfileName: activeName,
          },
        };
      }
      notice = m.status_profile_switched();
    });
  }

  async function handleRenameProfile(profileIndex: number, name: string) {
    await runAction(async () => {
      const updated = await setProfileName(profileIndex, name);
      if (snapshot) {
        snapshot = { ...snapshot, profiles: updated };
      }
      if (
        status.summary &&
        status.summary.activeProfileIndex === profileIndex
      ) {
        status = {
          ...status,
          summary: { ...status.summary, activeProfileName: name },
        };
      }
      hasUnsavedChanges = true;
      notice = m.status_profile_updated();
    });
  }

  async function handleToggleProfileEnabled(
    profileIndex: number,
    enabled: boolean,
  ) {
    await runAction(async () => {
      const updated = await setProfileEnabled(profileIndex, enabled);
      if (snapshot) {
        snapshot = { ...snapshot, profiles: updated };
      }
      hasUnsavedChanges = true;
      notice = m.status_profile_updated();
    });
  }

  async function handleExportSections(scope: BackupRestoreScope) {
    await runAction(async () => {
      const backup = await exportConfigSections(scope);
      downloadBackupJson(backup, "rainy75rt-export");
      notice = m.status_backup_exported();
    });
  }

  async function handleImportConfig(
    backup: ConfigBackup,
    options: ImportOptions,
  ) {
    await runAction(async () => {
      const result = await importConfig(backup, options);
      snapshot = result.snapshot;
      preImportBackup = result.preImportBackup;
      loadedSlot = null;
      hasUnsavedChanges = !options.save;
      notice = m.status_config_imported();
    });
  }

  async function handleUndoImport() {
    if (!preImportBackup) return;
    const backup = preImportBackup;
    await runAction(async () => {
      snapshot = await restoreConfigBackup(
        backup,
        detectBackupSections(backup),
        false,
      );
      loadedSlot = null;
      hasUnsavedChanges = true;
      notice = m.status_backup_restored();
    });
  }

  async function handleUpdatePerformance(update: PerformanceUpdate) {
    await runAction(async () => {
      const updated = await updatePerformance(update);
      if (snapshot) {
        snapshot = { ...snapshot, performance: updated };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleApplyPreset(presetId: string, enableSocdAd: boolean) {
    await runAction(async () => {
      snapshot = await applyGamePreset(presetId, enableSocdAd);
      loadedSlot = null;
      hasUnsavedChanges = true;
      notice = m.status_preset_applied();
    });
  }

  async function handleSetSocd(keyIndex: number, keycode: number) {
    await runAction(async () => {
      const keymap = await setSocdOverride(keyIndex, keycode);
      if (snapshot) {
        snapshot = { ...snapshot, keymap };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleClearSocd(keyIndex: number) {
    await runAction(async () => {
      const keymap = await clearSocdOverride(keyIndex);
      if (snapshot) {
        snapshot = { ...snapshot, keymap };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleQuickSocd(pair: SocdQuickPair) {
    await runAction(async () => {
      const keymap = await applySocdQuickSetup(pair);
      if (snapshot) {
        snapshot = { ...snapshot, keymap };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleClearAllSocd() {
    await runAction(async () => {
      const keymap = await clearAllSocdOverrides();
      if (snapshot) {
        snapshot = { ...snapshot, keymap };
      }
      hasUnsavedChanges = true;
    });
  }

  async function handleLoadAdvancedSlot(keyIndex: number) {
    await runAction(async () => {
      loadedSlot = await readAdvancedKeySlot(keyIndex);
    });
  }

  async function handleSetCombo(keyIndex: number, config: ComboKeyConfig) {
    await runAction(async () => {
      const res = await setComboKey(keyIndex, config);
      if (snapshot) {
        snapshot = { ...snapshot, keymap: res.keymap };
      }
      loadedSlot = res.slot;
      hasUnsavedChanges = true;
    });
  }

  async function handleSetDks(keyIndex: number, config: DksKeyConfig) {
    await runAction(async () => {
      const res = await setDksKey(keyIndex, config);
      if (snapshot) {
        snapshot = { ...snapshot, keymap: res.keymap };
      }
      loadedSlot = res.slot;
      hasUnsavedChanges = true;
    });
  }

  async function handleClearAdvanced(keyIndex: number) {
    await runAction(async () => {
      const keymap = await clearAdvancedKey(keyIndex);
      if (snapshot) {
        snapshot = { ...snapshot, keymap };
      }
      if (loadedSlot?.keyIndex === keyIndex) {
        loadedSlot = await readAdvancedKeySlot(keyIndex);
      }
      hasUnsavedChanges = true;
    });
  }

  async function selectTab(
    next:
      | "overview"
      | "keymap"
      | "performance"
      | "advanced"
      | "lighting"
      | "profiles"
      | "diagnostics",
  ) {
    if (
      activeTab === "diagnostics" &&
      next !== "diagnostics" &&
      testerRunning
    ) {
      await handleStopTester();
    }
    activeTab = next;
  }

  async function handleStartTester() {
    error = null;
    try {
      telemetryFrames = 0;
      telemetry = null;
      await startKeyTester();
      testerRunning = true;
    } catch (err) {
      error = normalizeIpcError(err);
      testerRunning = false;
    }
  }

  async function handleStopTester() {
    try {
      await stopKeyTester();
    } catch (err) {
      error = normalizeIpcError(err);
    } finally {
      testerRunning = false;
    }
  }

  async function handleSetSwitchBodies(
    keyIndices: number[],
    switchType: SwitchType,
  ) {
    await runAction(async () => {
      const updated = await setSwitchBodies(keyIndices, switchType);
      if (snapshot) {
        snapshot = { ...snapshot, switches: updated };
      }
      hasUnsavedChanges = true;
      notice = m.status_switches_updated();
    });
  }

  async function handleSetAutoCalibration(enabled: boolean, save: boolean) {
    await runAction(async () => {
      const updated = await setAutoCalibration(enabled, save);
      if (snapshot) {
        snapshot = { ...snapshot, calibration: updated };
      }
      if (!save) {
        hasUnsavedChanges = true;
      }
      notice = m.status_auto_calib_updated();
    });
  }

  onMount(() => {
    if (!inDesktop) return;
    let unlistenFrame: (() => void) | null = null;
    let unlistenStop: (() => void) | null = null;

    void (async () => {
      try {
        [keycodes, effects, presets, switchPresets] = await Promise.all([
          getSupportedKeycodes(),
          getDynamicEffects(),
          getGamePresets(),
          getSwitchPresets(),
        ]);
        unlistenFrame = await onKeyTesterFrame((frame) => {
          telemetry = frame;
          telemetryFrames += 1;
        });
        unlistenStop = await onKeyTesterStopped(() => {
          testerRunning = false;
        });
      } catch (err) {
        error = normalizeIpcError(err);
      }
      await handleRefreshDevices();
    })();

    return () => {
      if (testerRunning) {
        void stopKeyTester();
      }
      unlistenFrame?.();
      unlistenStop?.();
    };
  });
</script>

<svelte:head>
  <title>{m.app_title()}</title>
</svelte:head>

<div class="mx-auto flex min-h-screen max-w-5xl flex-col gap-5 p-6">
  <header
    class="flex flex-wrap items-center justify-between gap-4 border-b border-border pb-4"
  >
    <div>
      <div class="flex items-center gap-2.5">
        <Keyboard class="size-5 text-foreground" />
        <h1 class="text-xl font-semibold tracking-tight">{m.app_title()}</h1>
        {#if hasUnsavedChanges}
          <span
            class="rounded-md border border-amber-500/40 bg-amber-500/10 px-2 py-0.5 text-xs font-medium text-amber-700 dark:text-amber-300"
          >
            {m.status_unsaved()}
          </span>
        {/if}
      </div>
      <p class="mt-1 text-sm text-muted-foreground">{m.app_subtitle()}</p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <span
        class={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${
          status.connected
            ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
            : "border-border bg-muted text-muted-foreground"
        }`}
      >
        <span
          class={`size-2 rounded-full ${
            status.connected ? "bg-emerald-500" : "bg-muted-foreground/50"
          }`}
        ></span>
        {busy
          ? m.status_busy()
          : status.connected
            ? m.status_connected()
            : m.status_disconnected()}
      </span>

      <button
        type="button"
        class="rounded-md border border-border bg-secondary px-2.5 py-1 text-xs font-medium text-secondary-foreground hover:bg-accent"
        onclick={toggleLocale}
      >
        {locale.toUpperCase()}
      </button>

      {#if inDesktop}
        <button
          type="button"
          class="inline-flex items-center gap-1.5 rounded-md border border-border bg-card px-3 py-1.5 text-xs font-medium hover:bg-accent disabled:opacity-50"
          disabled={busy}
          onclick={handleRefreshDevices}
        >
          <RefreshCw class="size-3.5" />
          {m.action_refresh_devices()}
        </button>

        {#if status.connected}
          <button
            type="button"
            class="inline-flex items-center gap-1.5 rounded-md bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
            disabled={busy}
            onclick={handleSaveToFlash}
          >
            <Save class="size-3.5" />
            {m.action_save_flash()}
          </button>

          <button
            type="button"
            class="inline-flex items-center gap-1.5 rounded-md border border-border bg-card px-3 py-1.5 text-xs font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={handleDisconnect}
          >
            <Unplug class="size-3.5" />
            {m.action_disconnect()}
          </button>
        {/if}
      {/if}
    </div>
  </header>

  {#if !inDesktop}
    <section class="rounded-lg border border-border bg-card p-4 text-sm">
      <div class="flex items-start gap-2.5">
        <AlertCircle class="mt-0.5 size-4 shrink-0 text-muted-foreground" />
        <div>
          <h2 class="font-medium">{m.runtime_browser_notice_title()}</h2>
          <p class="mt-1 text-muted-foreground">
            {m.runtime_browser_notice_body()}
          </p>
        </div>
      </div>
    </section>
  {/if}

  {#if notice}
    <section
      class="flex items-center gap-2 rounded-lg border border-emerald-500/40 bg-emerald-500/10 p-3 text-sm text-emerald-700 dark:text-emerald-300"
    >
      <CheckCircle2 class="size-4 shrink-0" />
      <span>{notice}</span>
    </section>
  {/if}

  {#if error}
    <section
      role="alert"
      class="rounded-lg border border-destructive/40 bg-destructive/10 p-4 text-sm text-destructive"
    >
      <div class="flex items-start gap-2.5">
        <AlertCircle class="mt-0.5 size-4 shrink-0" />
        <div>
          <p class="font-medium">
            {m.error_prefix()} ({error.code}): {error.message}
          </p>
          {#if error.hint}
            <p class="mt-1 text-xs opacity-90">{error.hint}</p>
          {/if}
        </div>
      </div>
    </section>
  {/if}

  {#if inDesktop}
    <section class="rounded-lg border border-border bg-card p-4">
      <h2 class="text-sm font-semibold">{m.section_devices()}</h2>

      {#if devices.length === 0}
        <p class="mt-2 text-sm text-muted-foreground">{m.devices_empty()}</p>
      {:else}
        <div class="mt-3 flex flex-col gap-2">
          {#each devices as dev (dev.path)}
            <div
              class="flex flex-wrap items-center justify-between gap-3 rounded-md border border-border bg-background p-3 text-sm"
            >
              <div class="space-y-0.5">
                <p class="font-medium">
                  {dev.product ?? "Rainy 75 RT"}
                  <span class="font-normal text-muted-foreground">
                    ({dev.manufacturer ?? "Wob Lab"})
                  </span>
                </p>
                <p class="font-mono text-xs text-muted-foreground">
                  {formatHex16(dev.vendorId)}:{formatHex16(dev.productId)} · IF {dev.interfaceNumber}
                  · 0x{formatHex16(dev.usagePage)}:0x{formatHex16(dev.usage)} · {dev.path}
                </p>
              </div>

              {#if status.connected && status.device?.path === dev.path}
                <span
                  class="text-xs font-medium text-emerald-700 dark:text-emerald-300"
                >
                  {m.status_connected()}
                </span>
              {:else}
                <button
                  type="button"
                  class="inline-flex items-center gap-1.5 rounded-md bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                  disabled={busy}
                  onclick={() => handleConnect(dev.path)}
                >
                  <Plug class="size-3.5" />
                  {m.action_connect()}
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </section>

    {#if activeSummary}
      <section class="rounded-lg border border-border bg-card p-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 class="flex items-center gap-2 text-sm font-semibold">
            <Cpu class="size-4" />
            {m.section_device_info()}
          </h2>
          <div class="flex flex-wrap gap-2">
            <button
              type="button"
              class="inline-flex items-center gap-1 rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
              disabled={busy}
              onclick={handleExportBackup}
            >
              <Download class="size-3.5" />
              {m.action_export_backup()}
            </button>
            <label
              class="inline-flex cursor-pointer items-center gap-1 rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent"
            >
              <Upload class="size-3.5" />
              {m.action_restore_backup()}
              <input
                type="file"
                accept=".json,application/json"
                disabled={busy}
                onchange={handleRestoreFile}
                class="hidden"
              />
            </label>
            <button
              type="button"
              class="rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
              disabled={busy}
              onclick={handleRefreshInfo}
            >
              {m.action_refresh_info()}
            </button>
            <button
              type="button"
              class="rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
              disabled={busy}
              onclick={handleReadConfig}
            >
              {m.action_read_config()}
            </button>
          </div>
        </div>

        <dl
          class="mt-3 grid grid-cols-1 gap-x-6 gap-y-2 text-sm sm:grid-cols-2"
        >
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_product()}</dt>
            <dd class="font-medium">
              {activeSummary.device.product ?? "Rainy 75 RT"}
            </dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_manufacturer()}</dt>
            <dd class="font-medium">
              {activeSummary.device.manufacturer ?? "Wob Lab"}
            </dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_usb_id()}</dt>
            <dd class="font-mono">
              {formatHex16(activeSummary.device.vendorId)}:{formatHex16(
                activeSummary.device.productId,
              )}
            </dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_serial()}</dt>
            <dd class="font-mono">
              {activeSummary.device.serialNumber ?? "-"}
            </dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_interface()}</dt>
            <dd class="font-mono">
              IF {activeSummary.device.interfaceNumber} (0x{formatHex16(
                activeSummary.device.usagePage,
              )}:0x{formatHex16(activeSummary.device.usage)})
            </dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_path()}</dt>
            <dd class="font-mono text-xs">{activeSummary.device.path}</dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_firmware()}</dt>
            <dd class="font-mono">
              {activeSummary.firmware.display}
              <span class="ml-1.5 font-sans text-xs text-muted-foreground">
                ({activeSummary.firmware.updateAvailable
                  ? m.firmware_update_available()
                  : m.firmware_up_to_date()})
              </span>
            </dd>
          </div>
          <div
            class="flex justify-between gap-2 border-b border-border/60 py-1"
          >
            <dt class="text-muted-foreground">{m.label_active_profile()}</dt>
            <dd class="font-medium">
              #{activeSummary.activeProfileIndex + 1}
              {activeSummary.activeProfileName}
            </dd>
          </div>
        </dl>
      </section>
    {/if}

    {#if snapshot}
      <nav class="flex flex-wrap gap-2 border-b border-border pb-2">
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "overview"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("overview")}
        >
          {m.tab_overview()}
        </button>
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "keymap"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("keymap")}
        >
          {m.tab_keymap()}
        </button>
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "performance"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("performance")}
        >
          {m.tab_performance()}
        </button>
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "advanced"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("advanced")}
        >
          {m.tab_advanced()}
        </button>
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "lighting"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("lighting")}
        >
          {m.tab_lighting()}
        </button>
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "profiles"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("profiles")}
        >
          {m.tab_profiles()}
        </button>
        <button
          type="button"
          class={`rounded-md px-3 py-1.5 text-xs font-medium ${
            activeTab === "diagnostics"
              ? "bg-primary text-primary-foreground"
              : "border border-border bg-card hover:bg-accent"
          }`}
          onclick={() => selectTab("diagnostics")}
        >
          {m.tab_diagnostics()}
        </button>
      </nav>

      {#if activeTab === "keymap"}
        <KeymapPanel
          keymap={snapshot.keymap}
          {keycodes}
          {busy}
          onRemap={handleRemapKey}
          onClear={handleClearKey}
        />
      {:else if activeTab === "performance"}
        <PerformancePanel
          keys={snapshot.keymap.keys}
          performance={snapshot.performance}
          {presets}
          {busy}
          onApplyPerformance={handleUpdatePerformance}
          onApplyPreset={handleApplyPreset}
        />
      {:else if activeTab === "advanced"}
        <AdvancedKeysPanel
          keymap={snapshot.keymap}
          {keycodes}
          {loadedSlot}
          {busy}
          onSetSocd={handleSetSocd}
          onClearSocd={handleClearSocd}
          onQuickSocd={handleQuickSocd}
          onClearAllSocd={handleClearAllSocd}
          onLoadSlot={handleLoadAdvancedSlot}
          onSetCombo={handleSetCombo}
          onSetDks={handleSetDks}
          onClearAdvanced={handleClearAdvanced}
        />
      {:else if activeTab === "lighting"}
        <LightingPanel
          keys={snapshot.keymap.keys}
          lighting={snapshot.lighting}
          {effects}
          {busy}
          onUpdateGlobal={handleUpdateLightingGlobal}
          onUpdatePerKey={handleUpdatePerKeyLighting}
        />
      {:else if activeTab === "profiles"}
        <ProfilesPanel
          profiles={snapshot.profiles}
          firmware={snapshot.firmware}
          {hasUnsavedChanges}
          {preImportBackup}
          {busy}
          onSwitchProfile={handleSwitchProfile}
          onRenameProfile={handleRenameProfile}
          onToggleProfileEnabled={handleToggleProfileEnabled}
          onExportSections={handleExportSections}
          onImportConfig={handleImportConfig}
          onUndoImport={handleUndoImport}
        />
      {:else if activeTab === "diagnostics"}
        <DiagnosticsPanel
          keys={snapshot.keymap.keys}
          switches={snapshot.switches}
          {switchPresets}
          calibration={snapshot.calibration}
          {testerRunning}
          {telemetry}
          {telemetryFrames}
          {busy}
          onStartTester={handleStartTester}
          onStopTester={handleStopTester}
          onSetSwitchBodies={handleSetSwitchBodies}
          onSetAutoCalibration={handleSetAutoCalibration}
        />
      {:else}
        <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
          <section class="rounded-lg border border-border bg-card p-4">
            <h2 class="text-sm font-semibold">{m.section_profiles()}</h2>
            <ul class="mt-3 space-y-2 text-sm">
              {#each snapshot.profiles.profiles as slot (slot.index)}
                <li
                  class="flex items-center justify-between rounded-md border border-border bg-background px-3 py-2"
                >
                  <span class="font-medium">#{slot.index + 1} {slot.name}</span>
                  <div class="flex items-center gap-1.5 text-xs">
                    {#if slot.active}
                      <span
                        class="rounded bg-primary px-1.5 py-0.5 text-primary-foreground"
                      >
                        {m.profile_active()}
                      </span>
                    {/if}
                    <span
                      class="rounded border border-border px-1.5 py-0.5 text-muted-foreground"
                    >
                      {slot.enabled
                        ? m.profile_enabled()
                        : m.profile_disabled()}
                    </span>
                  </div>
                </li>
              {/each}
            </ul>
          </section>

          <section class="rounded-lg border border-border bg-card p-4">
            <h2 class="flex items-center gap-2 text-sm font-semibold">
              <SlidersHorizontal class="size-4" />
              {m.section_performance()}
            </h2>
            {#if modeCounts}
              <dl class="mt-3 space-y-2 text-sm">
                <div
                  class="flex justify-between gap-2 border-b border-border/60 py-1"
                >
                  <dt class="text-muted-foreground">{m.label_modes()}</dt>
                  <dd class="font-mono text-xs">
                    Normal {modeCounts.normal} · RT {modeCounts.rt} · RT-Pro {modeCounts.rtPro}
                  </dd>
                </div>
                <div
                  class="flex justify-between gap-2 border-b border-border/60 py-1"
                >
                  <dt class="text-muted-foreground">
                    {m.label_normal_actuation()}
                  </dt>
                  <dd class="font-mono text-xs">
                    {formatUmRange(snapshot.performance.normalPressUm)} /
                    {formatUmRange(snapshot.performance.normalReturnUm)}
                  </dd>
                </div>
                <div
                  class="flex justify-between gap-2 border-b border-border/60 py-1"
                >
                  <dt class="text-muted-foreground">
                    {m.label_rt_sensitivity()}
                  </dt>
                  <dd class="font-mono text-xs">
                    {formatUmRange(snapshot.performance.rtPressUm)} /
                    {formatUmRange(snapshot.performance.rtReturnUm)}
                  </dd>
                </div>
                <div
                  class="flex justify-between gap-2 border-b border-border/60 py-1"
                >
                  <dt class="text-muted-foreground">{m.label_dead_zones()}</dt>
                  <dd class="font-mono text-xs">
                    {formatUmRange(snapshot.performance.topDeadZoneUm)} /
                    {formatUmRange(snapshot.performance.bottomDeadZoneUm)}
                  </dd>
                </div>
                <div class="flex justify-between gap-2 py-1">
                  <dt class="text-muted-foreground">
                    {m.label_rt_pro_initial()}
                  </dt>
                  <dd class="font-mono text-xs">
                    {formatUmRange(snapshot.performance.rtProInitialPressUm)}
                  </dd>
                </div>
              </dl>
            {/if}
          </section>

          <section class="rounded-lg border border-border bg-card p-4">
            <h2 class="flex items-center gap-2 text-sm font-semibold">
              <Sun class="size-4" />
              {m.section_lighting()}
            </h2>
            <dl class="mt-3 space-y-2 text-sm">
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">{m.label_backlight()}</dt>
                <dd class="font-medium">
                  {snapshot.lighting.enabled ? m.value_on() : m.value_off()}
                </dd>
              </div>
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">{m.label_effect()}</dt>
                <dd class="font-mono text-xs">
                  {snapshot.lighting.effect.name} (0x{formatHex8(
                    snapshot.lighting.effect.rawByte,
                  )})
                </dd>
              </div>
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">{m.label_hsv_speed()}</dt>
                <dd class="font-mono text-xs">
                  H {snapshot.lighting.hue} · S {snapshot.lighting.saturation} · V
                  {snapshot.lighting.brightness}/40 · Spd {snapshot.lighting
                    .speed}
                </dd>
              </div>
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">{m.label_indicators()}</dt>
                <dd class="font-mono text-xs">
                  Caps {snapshot.lighting.capsIndicator
                    ? m.value_on()
                    : m.value_off()} · Fn {snapshot.lighting.fnIndicator
                    ? m.value_on()
                    : m.value_off()} · Win {snapshot.lighting.winLockIndicator
                    ? m.value_on()
                    : m.value_off()} · Tactile {snapshot.lighting.tactileLight
                    ? m.value_on()
                    : m.value_off()}
                </dd>
              </div>
              <div class="flex justify-between gap-2 py-1">
                <dt class="text-muted-foreground">
                  {m.label_sleep_timeout()}
                </dt>
                <dd class="font-mono text-xs">
                  {formatSleepTimeout(
                    snapshot.lighting.sleepTimeoutSecs,
                    m.value_never(),
                  )}
                </dd>
              </div>
            </dl>
          </section>

          <section class="rounded-lg border border-border bg-card p-4">
            <h2 class="text-sm font-semibold">
              {m.section_switches_calibration()}
            </h2>
            <dl class="mt-3 space-y-2 text-sm">
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">{m.label_switches()}</dt>
                <dd class="text-right text-xs">
                  {#each switchSummary as item (item.label)}
                    <div>{item.label}: {item.count}</div>
                  {/each}
                </dd>
              </div>
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">
                  {m.label_auto_calibration()}
                </dt>
                <dd class="font-medium">
                  {snapshot.calibration.autoCalibrationEnabled
                    ? m.value_on()
                    : m.value_off()}
                </dd>
              </div>
              <div
                class="flex justify-between gap-2 border-b border-border/60 py-1"
              >
                <dt class="text-muted-foreground">{m.label_adc_top()}</dt>
                <dd class="font-mono text-xs">
                  {formatIntRange(snapshot.calibration.topAdc)}
                </dd>
              </div>
              <div class="flex justify-between gap-2 py-1">
                <dt class="text-muted-foreground">{m.label_adc_bottom()}</dt>
                <dd class="font-mono text-xs">
                  {formatIntRange(snapshot.calibration.bottomAdc)}
                </dd>
              </div>
            </dl>
          </section>
        </div>

        <section class="rounded-lg border border-border bg-card p-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 class="text-sm font-semibold">{m.section_keymap()}</h2>
              {#if keymapSummary}
                <p class="mt-0.5 text-xs text-muted-foreground">
                  {m.label_keymap_summary()}: {keymapSummary.fnBindings} /
                  {keymapSummary.socdOverrides} / {keymapSummary.comboKeys} /
                  {keymapSummary.dksKeys}
                </p>
              {/if}
            </div>
            <button
              type="button"
              class="rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent"
              onclick={() => (showAllKeys = !showAllKeys)}
            >
              {showAllKeys
                ? m.action_hide_all_keys()
                : m.action_show_all_keys()}
            </button>
          </div>

          {#if showAllKeys}
            <div
              class="mt-3 max-h-80 overflow-auto rounded-md border border-border"
            >
              <table class="w-full text-left font-mono text-xs">
                <thead class="sticky top-0 bg-muted text-muted-foreground">
                  <tr>
                    <th class="px-2.5 py-1.5">{m.col_index()}</th>
                    <th class="px-2.5 py-1.5">{m.col_main()}</th>
                    <th class="px-2.5 py-1.5">{m.col_fn()}</th>
                    <th class="px-2.5 py-1.5">{m.col_mode()}</th>
                    <th class="px-2.5 py-1.5">{m.col_normal_press()}</th>
                    <th class="px-2.5 py-1.5">{m.col_rt_press()}</th>
                    <th class="px-2.5 py-1.5">{m.col_switch()}</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-border/60 bg-background">
                  {#each snapshot.keymap.keys as key (key.index)}
                    <tr>
                      <td class="px-2.5 py-1 text-muted-foreground">
                        {key.index}
                      </td>
                      <td class="px-2.5 py-1 font-medium">{key.mainLabel}</td>
                      <td class="px-2.5 py-1">
                        {key.fnLabel}{key.fnFixed ? " *" : ""}
                      </td>
                      <td class="px-2.5 py-1">
                        {modeLabel(snapshot.performance.modes[key.index])}
                      </td>
                      <td class="px-2.5 py-1">
                        {formatUmAsMm(
                          snapshot.performance.normalPressUm[key.index],
                        )}
                      </td>
                      <td class="px-2.5 py-1">
                        {formatUmAsMm(
                          snapshot.performance.rtPressUm[key.index],
                        )}
                      </td>
                      <td class="px-2.5 py-1">
                        {switchLabel(snapshot.switches[key.index])}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
        </section>
      {/if}
    {/if}
  {/if}
</div>
