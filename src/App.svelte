<script lang="ts">
  import { onMount } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import {
    Activity,
    AlertCircle,
    CheckCircle2,
    Cpu,
    FolderKanban,
    HelpCircle,
    History,
    Keyboard,
    Layers,
    Monitor,
    Moon,
    Plug,
    RefreshCw,
    Save,
    SlidersHorizontal,
    Sun,
    Unplug,
    X,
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
  import InfoDrawer from "$lib/components/InfoDrawer.svelte";
  import KeymapPanel from "$lib/components/KeymapPanel.svelte";
  import LightingPanel from "$lib/components/LightingPanel.svelte";
  import PerformancePanel from "$lib/components/PerformancePanel.svelte";
  import ProfilesPanel from "$lib/components/ProfilesPanel.svelte";
  import SystemPanel from "$lib/components/SystemPanel.svelte";
  import {
    applyGamePreset,
    applySocdQuickSetup,
    cancelManualCalibration,
    clearAdvancedKey,
    clearAllSocdOverrides,
    clearKeyMapping,
    clearSocdOverride,
    connectDevice,
    detectDevices,
    disconnectDevice,
    exportConfigBackup,
    exportConfigSections,
    exportFullBackupToDisk,
    finishManualCalibration,
    flashFirmwareUf2,
    getConnectionStatus,
    getDeviceInfo,
    getDynamicEffects,
    getFirmwareFlashSupport,
    getFirmwareStatus,
    getGamePresets,
    getSupportedKeycodes,
    getSwitchPresets,
    importConfig,
    isDesktopRuntime,
    normalizeIpcError,
    onCalibrationProgress,
    onCalibrationStopped,
    onKeyTesterFrame,
    onKeyTesterStopped,
    readAdvancedKeySlot,
    readDeviceConfig,
    rebootKeyboard,
    restoreCalibrationBounds,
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
    startManualCalibration,
    stopKeyTester,
    switchProfile,
    updateLightingGlobal,
    updatePerKeyLighting,
    updatePerformance,
    validateUf2File,
  } from "$lib/ipc.js";
  import { formatHex16 } from "$lib/format.js";
  import { parseTabFromSearch, type AppTab } from "$lib/selection.js";
  import {
    loadThemePreference,
    nextThemePreference,
    resolveIsDark,
    saveThemePreference,
    type ThemePreference,
  } from "$lib/theme.js";
  import type {
    AdvancedKeySlot,
    BackupRestoreScope,
    CalibrationApplyResult,
    CalibrationSessionSnapshot,
    ComboKeyConfig,
    ConfigBackup,
    ConnectionStatus,
    DetectedDevice,
    DeviceSnapshot,
    DksKeyConfig,
    DynamicEffectPreset,
    FirmwareFlashResult,
    FirmwareFlashSupport,
    FirmwareStatusInfo,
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
    Uf2ValidationReport,
  } from "$lib/types.js";

  const prefersDark = new MediaQuery("prefers-color-scheme: dark");
  let themePref = $state<ThemePreference>(loadThemePreference());

  $effect(() => {
    const isDark = resolveIsDark(themePref, prefersDark.current);
    document.documentElement.classList.toggle("dark", isDark);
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
  let firmwareStatus = $state<FirmwareStatusInfo | null>(null);
  let flashSupport = $state<FirmwareFlashSupport | null>(null);
  let uf2FileName = $state<string | null>(null);
  let uf2Bytes = $state<number[] | null>(null);
  let uf2Report = $state<Uf2ValidationReport | null>(null);
  let flashingFirmware = $state(false);
  let lastFlashResult = $state<FirmwareFlashResult | null>(null);
  let loadedSlot = $state<AdvancedKeySlot | null>(null);
  let preImportBackup = $state<ConfigBackup | null>(null);
  let testerRunning = $state(false);
  let telemetry = $state<TelemetryFrame | null>(null);
  let telemetryFrames = $state(0);
  let calibrationRunning = $state(false);
  let calibrationProgress = $state<CalibrationSessionSnapshot | null>(null);
  let lastCalibrationResult = $state<CalibrationApplyResult | null>(null);
  let activeTab = $state<AppTab>(
    parseTabFromSearch(globalThis.location?.search ?? "", "keymap"),
  );
  let openDrawer = $state<"changelog" | "help" | null>(null);
  let hasUnsavedChanges = $state(false);
  let pendingDisconnectConfirm = $state(false);
  let pendingHeaderSwitchTarget = $state<number | null>(null);
  let rebootRescanTimer: ReturnType<typeof globalThis.setTimeout> | null = null;
  let notice = $state<string | null>(null);
  let error = $state<IpcError | null>(null);

  const activeSummary = $derived(status.connected ? status.summary : null);
  const enabledProfiles = $derived(
    snapshot ? snapshot.profiles.profiles.filter((slot) => slot.enabled) : [],
  );

  const navItems = $derived<
    Array<{
      id: AppTab;
      label: string;
      icon: typeof Keyboard;
      dot?: boolean;
    }>
  >([
    { id: "keymap", label: m.tab_keymap(), icon: Keyboard },
    { id: "performance", label: m.tab_performance(), icon: SlidersHorizontal },
    { id: "advanced", label: m.tab_advanced(), icon: Layers },
    { id: "lighting", label: m.tab_lighting(), icon: Sun },
    { id: "profiles", label: m.tab_profiles(), icon: FolderKanban },
    { id: "diagnostics", label: m.tab_diagnostics(), icon: Activity },
    {
      id: "system",
      label: m.tab_system(),
      icon: Cpu,
      dot: Boolean(activeSummary?.firmware.updateAvailable),
    },
  ]);

  const themeTitle = $derived(
    themePref === "light"
      ? m.theme_light()
      : themePref === "dark"
        ? m.theme_dark()
        : m.theme_system(),
  );

  function cycleTheme() {
    themePref = nextThemePreference(themePref);
    saveThemePreference(themePref);
  }

  function toggleLocale() {
    const next = locale === "en" ? "ru" : "en";
    locale = next;
    setLocale(next, { reload: true });
  }

  function syncUrlTab(tab: AppTab) {
    try {
      const url = new globalThis.URL(globalThis.location.href);
      url.searchParams.set("tab", tab);
      globalThis.history?.replaceState(null, "", url.toString());
    } catch {
      // Ignore in non-standard URL contexts.
    }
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
        firmwareStatus = null;
        testerRunning = false;
        calibrationRunning = false;
        calibrationProgress = null;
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
        firmwareStatus = null;
        hasUnsavedChanges = false;
      }
    });
  }

  async function handleConnect(path?: string) {
    await runAction(async () => {
      status = await connectDevice(path);
      snapshot = await readDeviceConfig();
      firmwareStatus = null;
      calibrationRunning = false;
      calibrationProgress = null;
      lastCalibrationResult = null;
      hasUnsavedChanges = false;
      pendingDisconnectConfirm = false;
      pendingHeaderSwitchTarget = null;
    });
  }

  async function performDisconnect(saveFirst: boolean) {
    pendingDisconnectConfirm = false;
    if (testerRunning) {
      await handleStopTester();
    }
    if (calibrationRunning) {
      await handleCancelCalibration(true);
    }
    await runAction(async () => {
      if (saveFirst) {
        await saveToFlash();
      }
      status = await disconnectDevice();
      snapshot = null;
      firmwareStatus = null;
      calibrationProgress = null;
      lastCalibrationResult = null;
      hasUnsavedChanges = false;
    });
  }

  function requestDisconnect() {
    if (hasUnsavedChanges) {
      pendingDisconnectConfirm = true;
      return;
    }
    void performDisconnect(false);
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

  async function handleCheckFirmwareStatus() {
    await runAction(async () => {
      firmwareStatus = await getFirmwareStatus();
    });
  }

  async function handleSaveFullBackup() {
    await runAction(async () => {
      const savedPath = await exportFullBackupToDisk();
      notice = `${m.status_full_backup_saved()} (${savedPath})`;
    });
  }

  async function handleValidateUf2(filename: string, bytes: number[]) {
    await runAction(async () => {
      uf2FileName = filename;
      uf2Bytes = bytes;
      uf2Report = null;
      const report = await validateUf2File(bytes);
      uf2Report = report;
      if (report.deviceEdition && status.summary) {
        firmwareStatus = {
          current: status.summary.firmware,
          edition: report.deviceEdition,
          recommendedFile:
            report.deviceEdition === "netBar"
              ? "0.0.53-netbar.uf2"
              : report.deviceEdition === "standard"
                ? "0.0.47.uf2"
                : "unknown",
          updateAvailable: status.summary.firmware.updateAvailable,
        };
      }
    });
  }

  function handleClearUf2() {
    uf2FileName = null;
    uf2Bytes = null;
    uf2Report = null;
  }

  async function handleFlashFirmware(allowUnknownHash: boolean) {
    if (!uf2FileName || !uf2Bytes) return;
    if (testerRunning || calibrationRunning) {
      notice = null;
      error = {
        code: testerRunning ? "tester_active" : "calibration_active",
        message: m.reboot_blocked_tester(),
        hint: null,
      };
      return;
    }
    const name = uf2FileName;
    const bytes = uf2Bytes;
    flashingFirmware = true;
    try {
      await runAction(async () => {
        const result = await flashFirmwareUf2(name, bytes, allowUnknownHash);
        lastFlashResult = result;
        uf2FileName = null;
        uf2Bytes = null;
        uf2Report = null;
        status = await getConnectionStatus();
        snapshot = await readDeviceConfig();
        firmwareStatus = await getFirmwareStatus();
        hasUnsavedChanges = false;
        notice = `${m.fw_flash_success()} (${result.previousFirmware.display} -> ${result.currentFirmware.display})`;
      });
    } finally {
      flashingFirmware = false;
    }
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
    if (testerRunning) {
      notice = null;
      error = {
        code: "tester_active",
        message: m.save_blocked_tester(),
        hint: null,
      };
      return;
    }
    if (calibrationRunning) {
      notice = null;
      error = {
        code: "calibration_active",
        message: m.save_blocked_calib(),
        hint: null,
      };
      return;
    }
    await runAction(async () => {
      await saveToFlash();
      hasUnsavedChanges = false;
      notice = m.status_saved();
    });
  }

  async function handleRebootKeyboard() {
    if (testerRunning || calibrationRunning) {
      notice = null;
      error = {
        code: testerRunning ? "tester_active" : "calibration_active",
        message: m.reboot_blocked_tester(),
        hint: null,
      };
      return;
    }
    if (rebootRescanTimer !== null) {
      globalThis.clearTimeout(rebootRescanTimer);
      rebootRescanTimer = null;
    }
    await runAction(async () => {
      status = await rebootKeyboard();
      snapshot = null;
      firmwareStatus = null;
      loadedSlot = null;
      hasUnsavedChanges = false;
      testerRunning = false;
      calibrationRunning = false;
      calibrationProgress = null;
      lastCalibrationResult = null;
      notice = m.status_rebooting();
      rebootRescanTimer = globalThis.setTimeout(() => {
        rebootRescanTimer = null;
        if (!status.connected && !busy) {
          void handleRefreshDevices();
        }
      }, 2800);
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
    pendingHeaderSwitchTarget = null;
    if (testerRunning) {
      await handleStopTester();
    }
    if (calibrationRunning) {
      await handleCancelCalibration(true);
    }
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

  function handleHeaderProfileSelect(nextIndex: number) {
    if (!snapshot || nextIndex === snapshot.profiles.activeIndex) return;
    if (hasUnsavedChanges) {
      pendingHeaderSwitchTarget = nextIndex;
      return;
    }
    void handleSwitchProfile(nextIndex, false);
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

  async function selectTab(next: AppTab) {
    if (activeTab === "diagnostics" && next !== "diagnostics") {
      if (testerRunning) {
        await handleStopTester();
      }
      if (calibrationRunning) {
        await handleCancelCalibration(true);
      }
    }
    activeTab = next;
    syncUrlTab(next);
  }

  async function handleStartTester() {
    error = null;
    if (calibrationRunning) {
      await handleCancelCalibration(true);
    }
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

  async function handleStartCalibration() {
    error = null;
    notice = null;
    if (testerRunning) {
      await handleStopTester();
    }
    try {
      calibrationProgress = null;
      await startManualCalibration();
      calibrationRunning = true;
    } catch (err) {
      error = normalizeIpcError(err);
      calibrationRunning = false;
    }
  }

  async function handleCancelCalibration(silent = false) {
    try {
      await cancelManualCalibration();
      if (!silent) {
        notice = m.calib_manual_cancelled();
      }
    } catch (err) {
      error = normalizeIpcError(err);
    } finally {
      calibrationRunning = false;
      calibrationProgress = null;
    }
  }

  async function handleFinishCalibration(save: boolean) {
    await runAction(async () => {
      const result = await finishManualCalibration(save);
      calibrationRunning = false;
      calibrationProgress = null;
      lastCalibrationResult = result;
      if (snapshot) {
        snapshot = { ...snapshot, calibration: result.calibration };
      }
      if (!result.savedToFlash) {
        hasUnsavedChanges = true;
      }
      notice = m.calib_manual_applied();
    });
  }

  async function handleUndoCalibration() {
    if (!lastCalibrationResult) return;
    const prev = lastCalibrationResult.previousCalibration;
    const save = lastCalibrationResult.savedToFlash;
    await runAction(async () => {
      const updated = await restoreCalibrationBounds(
        prev.topAdc,
        prev.bottomAdc,
        save,
      );
      if (snapshot) {
        snapshot = { ...snapshot, calibration: updated };
      }
      if (!save) {
        hasUnsavedChanges = true;
      }
      lastCalibrationResult = null;
      notice = m.calib_manual_restored();
    });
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
    let unlistenCalibProgress: (() => void) | null = null;
    let unlistenCalibStop: (() => void) | null = null;

    void (async () => {
      try {
        [keycodes, effects, presets, switchPresets, flashSupport] =
          await Promise.all([
            getSupportedKeycodes(),
            getDynamicEffects(),
            getGamePresets(),
            getSwitchPresets(),
            getFirmwareFlashSupport(),
          ]);
        unlistenFrame = await onKeyTesterFrame((frame) => {
          telemetry = frame;
          telemetryFrames += 1;
        });
        unlistenStop = await onKeyTesterStopped(() => {
          testerRunning = false;
        });
        unlistenCalibProgress = await onCalibrationProgress((prog) => {
          calibrationProgress = prog;
        });
        unlistenCalibStop = await onCalibrationStopped(() => {
          calibrationRunning = false;
        });
      } catch (err) {
        error = normalizeIpcError(err);
      }
      await handleRefreshDevices();
    })();

    return () => {
      if (rebootRescanTimer !== null) {
        globalThis.clearTimeout(rebootRescanTimer);
      }
      if (testerRunning) {
        void stopKeyTester();
      }
      if (calibrationRunning) {
        void cancelManualCalibration();
      }
      unlistenFrame?.();
      unlistenStop?.();
      unlistenCalibProgress?.();
      unlistenCalibStop?.();
    };
  });
</script>

<svelte:head>
  <title>{m.app_title()}</title>
</svelte:head>

<div class="flex min-h-screen flex-col bg-background text-foreground">
  <header
    class="sticky top-0 z-20 flex h-13 items-center justify-between gap-3 border-b border-border bg-card px-4"
  >
    <div class="flex min-w-0 items-center gap-3">
      <div class="flex items-center gap-2">
        <Keyboard class="size-4 shrink-0 text-foreground" />
        <span class="truncate text-sm font-semibold tracking-tight">
          Rainy 75 RT
        </span>
      </div>

      <span
        class={`inline-flex shrink-0 items-center gap-1.5 rounded-full border px-2 py-0.5 text-[11px] font-medium ${
          status.connected
            ? "border-emerald-500/35 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
            : "border-border bg-muted text-muted-foreground"
        }`}
      >
        <span
          class={`size-1.5 rounded-full ${
            status.connected ? "bg-emerald-500" : "bg-muted-foreground/50"
          }`}
        ></span>
        {busy
          ? m.status_busy()
          : status.connected
            ? m.status_connected()
            : m.status_disconnected()}
      </span>

      {#if snapshot && enabledProfiles.length > 0}
        <select
          aria-label={m.label_active_profile()}
          disabled={busy || calibrationRunning}
          value={snapshot.profiles.activeIndex}
          onchange={(event) =>
            handleHeaderProfileSelect(Number(event.currentTarget.value))}
          class="h-7 rounded-md border border-input bg-background px-2 text-xs font-medium text-foreground"
        >
          {#each enabledProfiles as slot (slot.index)}
            <option value={slot.index}>
              #{slot.index + 1}
              {slot.name}
            </option>
          {/each}
        </select>
      {/if}

      {#if hasUnsavedChanges}
        <span
          class="hidden rounded-md border border-amber-500/40 bg-amber-500/10 px-2 py-0.5 text-[11px] font-medium text-amber-800 sm:inline-block dark:text-amber-300"
        >
          {m.status_unsaved()}
        </span>
      {/if}
    </div>

    <div class="flex shrink-0 items-center gap-1.5">
      {#if inDesktop && status.connected}
        <button
          type="button"
          class={`inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-xs font-medium transition-opacity disabled:opacity-50 ${
            hasUnsavedChanges
              ? "bg-primary text-primary-foreground hover:opacity-90"
              : "border border-border bg-background text-foreground hover:bg-accent"
          }`}
          disabled={busy || testerRunning || calibrationRunning}
          title={testerRunning
            ? m.save_blocked_tester()
            : calibrationRunning
              ? m.save_blocked_calib()
              : m.action_save_flash()}
          onclick={handleSaveToFlash}
        >
          <Save class="size-3.5" />
          <span class="hidden sm:inline">{m.action_save_flash()}</span>
        </button>

        <button
          type="button"
          class="inline-flex h-8 items-center gap-1.5 rounded-md border border-border bg-background px-2.5 text-xs font-medium hover:bg-accent disabled:opacity-50"
          disabled={busy}
          title={m.action_disconnect()}
          onclick={requestDisconnect}
        >
          <Unplug class="size-3.5" />
          <span class="hidden md:inline">{m.action_disconnect()}</span>
        </button>
      {/if}

      <button
        type="button"
        class="inline-flex size-8 items-center justify-center rounded-md border border-border bg-background text-muted-foreground hover:bg-accent hover:text-foreground"
        title={themeTitle}
        aria-label={themeTitle}
        onclick={cycleTheme}
      >
        {#if themePref === "light"}
          <Sun class="size-3.5" />
        {:else if themePref === "dark"}
          <Moon class="size-3.5" />
        {:else}
          <Monitor class="size-3.5" />
        {/if}
      </button>

      <button
        type="button"
        class="inline-flex h-8 items-center rounded-md border border-border bg-background px-2 text-xs font-medium text-muted-foreground hover:bg-accent hover:text-foreground"
        onclick={toggleLocale}
      >
        {locale.toUpperCase()}
      </button>

      <button
        type="button"
        class="inline-flex size-8 items-center justify-center rounded-md border border-border bg-background text-muted-foreground hover:bg-accent hover:text-foreground"
        title={m.action_changelog()}
        aria-label={m.action_changelog()}
        onclick={() => (openDrawer = "changelog")}
      >
        <History class="size-3.5" />
      </button>

      <button
        type="button"
        class="inline-flex size-8 items-center justify-center rounded-md border border-border bg-background text-muted-foreground hover:bg-accent hover:text-foreground"
        title={m.action_help()}
        aria-label={m.action_help()}
        onclick={() => (openDrawer = "help")}
      >
        <HelpCircle class="size-3.5" />
      </button>
    </div>
  </header>

  {#if pendingDisconnectConfirm}
    <div
      role="alert"
      class="flex flex-wrap items-center justify-between gap-3 border-b border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs"
    >
      <span class="text-amber-900 dark:text-amber-200">
        {m.disconnect_unsaved_warning()}
      </span>
      <div class="flex flex-wrap gap-2">
        <button
          type="button"
          class="rounded-md bg-primary px-2.5 py-1 font-medium text-primary-foreground"
          disabled={busy}
          onclick={() => performDisconnect(true)}
        >
          {m.action_save_and_disconnect()}
        </button>
        <button
          type="button"
          class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent"
          disabled={busy}
          onclick={() => performDisconnect(false)}
        >
          {m.action_discard_and_disconnect()}
        </button>
        <button
          type="button"
          class="rounded-md border border-border bg-background px-2.5 py-1"
          onclick={() => (pendingDisconnectConfirm = false)}
        >
          {m.action_cancel()}
        </button>
      </div>
    </div>
  {/if}

  {#if pendingHeaderSwitchTarget !== null}
    <div
      role="alert"
      class="flex flex-wrap items-center justify-between gap-3 border-b border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs"
    >
      <span class="text-amber-900 dark:text-amber-200">
        {m.profile_unsaved_warning()}
      </span>
      <div class="flex flex-wrap gap-2">
        <button
          type="button"
          class="rounded-md bg-primary px-2.5 py-1 font-medium text-primary-foreground"
          disabled={busy}
          onclick={() =>
            pendingHeaderSwitchTarget !== null &&
            handleSwitchProfile(pendingHeaderSwitchTarget, true)}
        >
          {m.profile_save_and_switch()}
        </button>
        <button
          type="button"
          class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent"
          disabled={busy}
          onclick={() =>
            pendingHeaderSwitchTarget !== null &&
            handleSwitchProfile(pendingHeaderSwitchTarget, false)}
        >
          {m.profile_discard_and_switch()}
        </button>
        <button
          type="button"
          class="rounded-md border border-border bg-background px-2.5 py-1"
          onclick={() => (pendingHeaderSwitchTarget = null)}
        >
          {m.action_cancel()}
        </button>
      </div>
    </div>
  {/if}

  {#if notice || error}
    <div class="border-b border-border bg-card px-4 py-2">
      {#if notice}
        <div
          class="flex items-center justify-between gap-2 text-xs text-emerald-700 dark:text-emerald-300"
        >
          <span class="flex items-center gap-2">
            <CheckCircle2 class="size-3.5 shrink-0" />
            <span>{notice}</span>
          </span>
          <button
            type="button"
            class="rounded p-0.5 hover:bg-accent"
            aria-label={m.action_close()}
            onclick={() => (notice = null)}
          >
            <X class="size-3.5" />
          </button>
        </div>
      {/if}
      {#if error}
        <div
          role="alert"
          class="flex items-start justify-between gap-2 text-xs text-destructive"
        >
          <span class="flex items-start gap-2">
            <AlertCircle class="mt-0.5 size-3.5 shrink-0" />
            <span>
              <strong class="font-medium">
                {m.error_prefix()} ({error.code}):
              </strong>
              {error.message}
              {#if error.hint}
                <span class="ml-1 opacity-85">{error.hint}</span>
              {/if}
            </span>
          </span>
          <button
            type="button"
            class="rounded p-0.5 hover:bg-accent"
            aria-label={m.action_close()}
            onclick={() => (error = null)}
          >
            <X class="size-3.5" />
          </button>
        </div>
      {/if}
    </div>
  {/if}

  {#if status.connected && snapshot && activeSummary}
    <div class="flex flex-1 flex-col lg:flex-row">
      <aside
        class="border-b border-border bg-sidebar lg:flex lg:w-52 lg:shrink-0 lg:flex-col lg:justify-between lg:border-r lg:border-b-0"
      >
        <nav
          class="flex gap-1 overflow-x-auto p-2 lg:flex-col"
          aria-label="Workspace"
        >
          {#each navItems as item (item.id)}
            <button
              type="button"
              class={`flex shrink-0 items-center justify-between gap-2 rounded-md px-3 py-2 text-xs font-medium transition-colors ${
                activeTab === item.id
                  ? "bg-primary text-primary-foreground"
                  : "text-sidebar-foreground hover:bg-sidebar-accent"
              }`}
              onclick={() => selectTab(item.id)}
            >
              <span class="flex items-center gap-2">
                <item.icon class="size-3.5 shrink-0" />
                <span>{item.label}</span>
              </span>
              {#if item.dot}
                <span
                  class="size-2 shrink-0 rounded-full bg-amber-500"
                  title={m.firmware_update_available()}
                ></span>
              {/if}
            </button>
          {/each}
        </nav>

        <div
          class="hidden border-t border-sidebar-border px-3.5 py-2.5 font-mono text-[11px] text-muted-foreground lg:block"
        >
          <div>{activeSummary.firmware.display}</div>
          <div>
            {formatHex16(activeSummary.device.vendorId)}:{formatHex16(
              activeSummary.device.productId,
            )}
          </div>
        </div>
      </aside>

      <main class="min-w-0 flex-1 overflow-y-auto p-4 lg:p-6">
        <div class="mx-auto max-w-5xl">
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
              {calibrationRunning}
              {calibrationProgress}
              {lastCalibrationResult}
              {busy}
              onStartTester={handleStartTester}
              onStopTester={handleStopTester}
              onSetSwitchBodies={handleSetSwitchBodies}
              onSetAutoCalibration={handleSetAutoCalibration}
              onStartCalibration={handleStartCalibration}
              onCancelCalibration={() => handleCancelCalibration(false)}
              onFinishCalibration={handleFinishCalibration}
              onUndoCalibration={handleUndoCalibration}
            />
          {:else}
            <SystemPanel
              summary={activeSummary}
              {snapshot}
              {firmwareStatus}
              {flashSupport}
              {uf2FileName}
              {uf2Report}
              {flashingFirmware}
              {lastFlashResult}
              {hasUnsavedChanges}
              {testerRunning}
              {calibrationRunning}
              {busy}
              onRefreshInfo={handleRefreshInfo}
              onReloadConfig={handleReadConfig}
              onCheckFirmwareStatus={handleCheckFirmwareStatus}
              onExportBackup={handleExportBackup}
              onSaveFullBackup={handleSaveFullBackup}
              onRebootKeyboard={handleRebootKeyboard}
              onValidateUf2={handleValidateUf2}
              onClearUf2={handleClearUf2}
              onFlashFirmware={handleFlashFirmware}
              onRestoreFile={handleRestoreFile}
            />
          {/if}
        </div>
      </main>
    </div>
  {:else}
    <main class="flex flex-1 items-center justify-center p-6">
      <div class="w-full max-w-lg space-y-4">
        {#if !inDesktop}
          <section class="rounded-lg border border-border bg-card p-5 text-sm">
            <div class="flex items-start gap-3">
              <AlertCircle
                class="mt-0.5 size-4 shrink-0 text-muted-foreground"
              />
              <div class="space-y-1">
                <h1 class="font-semibold">
                  {m.runtime_browser_notice_title()}
                </h1>
                <p class="text-xs leading-relaxed text-muted-foreground">
                  {m.runtime_browser_notice_body()}
                </p>
              </div>
            </div>
          </section>
        {:else}
          <section class="rounded-lg border border-border bg-card p-5">
            <div class="flex items-center justify-between gap-3">
              <div>
                <h1 class="text-base font-semibold">{m.welcome_title()}</h1>
                <p class="mt-1 text-xs text-muted-foreground">
                  {m.welcome_hint()}
                </p>
              </div>
              <button
                type="button"
                class="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-md border border-border bg-background px-2.5 text-xs font-medium hover:bg-accent disabled:opacity-50"
                disabled={busy}
                onclick={handleRefreshDevices}
              >
                <RefreshCw class="size-3.5" />
                {m.action_refresh_devices()}
              </button>
            </div>

            {#if devices.length === 0}
              <p
                class="mt-4 rounded-md border border-border bg-muted/40 p-3.5 text-xs text-muted-foreground"
              >
                {m.devices_empty()}
              </p>
            {:else}
              <div class="mt-4 space-y-2">
                {#each devices as dev (dev.path)}
                  <div
                    class="flex items-center justify-between gap-3 rounded-md border border-border bg-background p-3"
                  >
                    <div class="min-w-0 space-y-0.5">
                      <p class="truncate text-sm font-medium">
                        {dev.product ?? "Rainy 75 RT"}
                      </p>
                      <p
                        class="truncate font-mono text-[11px] text-muted-foreground"
                      >
                        {formatHex16(dev.vendorId)}:{formatHex16(dev.productId)}
                        IF {dev.interfaceNumber}
                        {dev.path}
                      </p>
                    </div>
                    <button
                      type="button"
                      class="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                      disabled={busy}
                      onclick={() => handleConnect(dev.path)}
                    >
                      <Plug class="size-3.5" />
                      {m.action_connect()}
                    </button>
                  </div>
                {/each}
              </div>
            {/if}
          </section>
        {/if}
      </div>
    </main>
  {/if}

  {#if openDrawer}
    <InfoDrawer mode={openDrawer} onClose={() => (openDrawer = null)} />
  {/if}
</div>
