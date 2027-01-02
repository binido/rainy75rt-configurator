<script lang="ts">
  import Select from "$lib/components/ui/select.svelte";
  import { Button } from "$lib/components/ui/button";

  import { RAINY75RT_ROWS } from "$lib/layout.js";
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
  import WindowControls from "$lib/components/WindowControls.svelte";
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

<div class="flex h-screen flex-col bg-background text-foreground">
  <header
    data-tauri-drag-region="deep"
    class="sticky top-0 z-20 flex min-h-16 shrink-0 items-center gap-2 bg-background px-3 select-none lg:px-4"
  >
    <div class="flex min-w-0 flex-1 items-center gap-3 lg:gap-6">
      <div class="flex shrink-0 items-center gap-3">
        <Keyboard class="size-8 text-primary" aria-hidden="true" />
        <div>
          <div class="text-lg leading-6 font-medium tracking-tight">
            Rainy 75 RT
          </div>
          <div
            role="status"
            class="flex items-center gap-1.5 text-xs leading-4 text-muted-foreground"
          >
            <span
              class={`size-1.5 rounded-full ${busy ? "bg-primary" : status.connected ? "bg-emerald-500" : "bg-muted-foreground/60"}`}
            ></span>
            {busy
              ? m.status_busy()
              : status.connected
                ? m.status_connected()
                : m.status_disconnected()}
          </div>
        </div>
      </div>

      {#if snapshot && enabledProfiles.length > 0}
        <Select
          label={m.label_active_profile()}
          disabled={busy || calibrationRunning}
          value={snapshot.profiles.activeIndex}
          onchange={handleHeaderProfileSelect}
          class="w-fit max-w-40 rounded-full border-border bg-muted pl-4 font-medium hover:bg-accent"
          options={enabledProfiles.map((slot) => ({
            value: slot.index,
            label: `#${slot.index + 1} ${slot.name}`,
          }))}
        />
      {/if}
    </div>

    <div class="flex shrink-0 items-center gap-1.5">
      <div role="status">
        {#if hasUnsavedChanges}
          <span
            class="mr-2 flex items-center gap-2 text-xs font-medium text-amber-800 dark:text-amber-300"
            title={m.status_unsaved()}
          >
            <span class="size-2 rounded-full bg-amber-500"></span>
            {m.status_unsaved_short()}
          </span>
        {/if}
      </div>
      {#if inDesktop && status.connected}
        <Button
          aria-label={m.action_save_flash()}
          class="max-[1120px]:size-10 max-[1120px]:px-0"
          variant={hasUnsavedChanges ? "default" : "outline"}
          disabled={busy || testerRunning || calibrationRunning}
          title={testerRunning
            ? m.save_blocked_tester()
            : calibrationRunning
              ? m.save_blocked_calib()
              : m.action_save_flash()}
          onclick={handleSaveToFlash}
        >
          <Save class="size-4" />
          <span class="hidden min-[1120px]:inline">
            {m.action_save_flash()}
          </span>
        </Button>

        <Button
          variant="ghost"
          class="max-xl:size-10 max-xl:px-0"
          disabled={busy}
          aria-label={m.action_disconnect()}
          title={m.action_disconnect()}
          onclick={requestDisconnect}
        >
          <Unplug class="size-4" />
          <span class="hidden xl:inline">{m.action_disconnect()}</span>
        </Button>
      {/if}

      <Button
        variant="ghost"
        size="icon"
        title={themeTitle}
        aria-label={themeTitle}
        onclick={cycleTheme}
      >
        {#if themePref === "light"}
          <Sun class="size-4" />
        {:else if themePref === "dark"}
          <Moon class="size-4" />
        {:else}
          <Monitor class="size-4" />
        {/if}
      </Button>

      <Button variant="ghost" size="icon" onclick={toggleLocale}>
        {locale.toUpperCase()}
      </Button>

      <Button
        variant="ghost"
        size="icon"
        title={m.action_changelog()}
        aria-label={m.action_changelog()}
        onclick={() => (openDrawer = "changelog")}
      >
        <History class="size-4" />
      </Button>

      <Button
        variant="ghost"
        size="icon"
        title={m.action_help()}
        aria-label={m.action_help()}
        onclick={() => (openDrawer = "help")}
      >
        <HelpCircle class="size-4" />
      </Button>
    </div>
    {#if inDesktop}
      <WindowControls
        closeDisabled={flashingFirmware}
        onerror={(err) => (error = normalizeIpcError(err))}
      />
    {/if}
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
        <Button
          size="sm"
          disabled={busy}
          onclick={() => performDisconnect(true)}
        >
          {m.action_save_and_disconnect()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          disabled={busy}
          onclick={() => performDisconnect(false)}
        >
          {m.action_discard_and_disconnect()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => (pendingDisconnectConfirm = false)}
        >
          {m.action_cancel()}
        </Button>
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
        <Button
          size="sm"
          disabled={busy}
          onclick={() =>
            pendingHeaderSwitchTarget !== null &&
            handleSwitchProfile(pendingHeaderSwitchTarget, true)}
        >
          {m.profile_save_and_switch()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          disabled={busy}
          onclick={() =>
            pendingHeaderSwitchTarget !== null &&
            handleSwitchProfile(pendingHeaderSwitchTarget, false)}
        >
          {m.profile_discard_and_switch()}
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={() => (pendingHeaderSwitchTarget = null)}
        >
          {m.action_cancel()}
        </Button>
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
            <CheckCircle2 class="size-4 shrink-0" />
            <span>{notice}</span>
          </span>
          <Button
            variant="ghost"
            size="icon"
            aria-label={m.action_close()}
            onclick={() => (notice = null)}
          >
            <X class="size-4" />
          </Button>
        </div>
      {/if}
      {#if error}
        <div
          role="alert"
          class="flex items-start justify-between gap-2 text-xs text-destructive"
        >
          <span class="flex items-start gap-2">
            <AlertCircle class="mt-0.5 size-4 shrink-0" />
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
          <Button
            variant="ghost"
            size="icon"
            aria-label={m.action_close()}
            onclick={() => (error = null)}
          >
            <X class="size-4" />
          </Button>
        </div>
      {/if}
    </div>
  {/if}

  {#if status.connected && snapshot && activeSummary}
    <div class="flex min-h-0 flex-1">
      <aside
        class="flex w-28 shrink-0 flex-col justify-between overflow-y-auto px-1 py-2 lg:w-32"
      >
        <nav class="space-y-2" aria-label={m.app_title()}>
          {#each navItems as item (item.id)}
            <button
              type="button"
              class="rail-item"
              aria-current={activeTab === item.id ? "page" : undefined}
              onclick={() => selectTab(item.id)}
            >
              <span><item.icon class="size-5" /></span>
              <span>{item.label}</span>
              {#if item.dot}
                <span
                  class="absolute top-1 right-5 size-2 rounded-full bg-amber-500"
                  title={m.firmware_update_available()}
                ></span>
              {/if}
            </button>
          {/each}
        </nav>
        <div
          class="pt-4 text-center font-mono text-[11px] text-muted-foreground"
        >
          <div>{activeSummary.firmware.display}</div>
          <div>
            {formatHex16(activeSummary.device.vendorId)}:{formatHex16(
              activeSummary.device.productId,
            )}
          </div>
        </div>
      </aside>

      {#key activeTab}
        <main class="min-w-0 flex-1 overflow-y-auto px-2 pb-6 lg:pr-6">
          <div class="mx-auto max-w-6xl">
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
      {/key}
    </div>
  {:else}
    <main class="flex flex-1 items-center justify-center p-6">
      <div class="w-full max-w-xl rounded-[32px] bg-card p-8">
        <div
          aria-hidden="true"
          class="mb-7 flex justify-center rounded-lg bg-muted py-8"
        >
          <div
            class="keyboard w-72 rounded-[14px] bg-(--deck) p-2.5 shadow-[0_3px_0_var(--key-shadow)]"
          >
            {#each RAINY75RT_ROWS as row, i (i)}
              <div class="keyboard-row">
                {#each row as key (key.index)}
                  <span
                    style:--width-u={key.widthU}
                    style:--before-u={key.gapBeforeU ?? 0}
                    class={`rounded-[3px] shadow-[0_1px_0_var(--key-shadow)] ${key.index === 0 || key.widthU > 2 ? "bg-primary" : key.widthU > 1 ? "bg-secondary" : "bg-card"}`}
                  ></span>
                {/each}
              </div>
            {/each}
          </div>
        </div>
        {#if !inDesktop}
          <section class="text-sm">
            <div class="flex items-start gap-3">
              <AlertCircle
                class="mt-0.5 size-4 shrink-0 text-muted-foreground"
              />
              <div class="space-y-2">
                <h1 class="text-2xl font-medium">
                  {m.runtime_browser_notice_title()}
                </h1>
                <p class="text-sm leading-relaxed text-muted-foreground">
                  {m.runtime_browser_notice_body()}
                </p>
              </div>
            </div>
          </section>
        {:else}
          <section>
            <div class="flex items-center justify-between gap-3">
              <div>
                <h1 class="text-2xl font-medium">{m.welcome_title()}</h1>
                <p class="mt-2 text-sm text-muted-foreground">
                  {m.welcome_hint()}
                </p>
              </div>
              <Button
                variant="outline"
                class="shrink-0"
                disabled={busy}
                onclick={handleRefreshDevices}
              >
                <RefreshCw class="size-4" />
                {m.action_refresh_devices()}
              </Button>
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
                    <Button
                      disabled={busy}
                      onclick={() => handleConnect(dev.path)}
                    >
                      <Plug class="size-4" />
                      {m.action_connect()}
                    </Button>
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
