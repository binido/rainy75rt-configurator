<script lang="ts">
  import {
    Check,
    Copy,
    Download,
    Lock,
    Power,
    RefreshCw,
    Upload,
  } from "@lucide/svelte";
  import { m } from "../../paraglide/messages.js";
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
    DeviceSnapshot,
    DeviceSummary,
    FirmwareStatusInfo,
  } from "$lib/types.js";

  interface Props {
    summary: DeviceSummary;
    snapshot: DeviceSnapshot;
    firmwareStatus: FirmwareStatusInfo | null;
    hasUnsavedChanges: boolean;
    testerRunning: boolean;
    calibrationRunning: boolean;
    busy: boolean;
    onRefreshInfo: () => void;
    onReloadConfig: () => void;
    onCheckFirmwareStatus: () => void;
    onExportBackup: () => void;
    onRebootKeyboard: () => void;
    onRestoreFile: (event: {
      currentTarget: {
        files: ArrayLike<{ text: () => Promise<string> }> | null;
        value: string;
      };
    }) => void;
  }

  let {
    summary,
    snapshot,
    firmwareStatus,
    hasUnsavedChanges,
    testerRunning,
    calibrationRunning,
    busy,
    onRefreshInfo,
    onReloadConfig,
    onCheckFirmwareStatus,
    onExportBackup,
    onRebootKeyboard,
    onRestoreFile,
  }: Props = $props();

  let copiedSerial = $state(false);
  let showAllKeys = $state(false);
  let pendingRebootConfirm = $state(false);

  const modeCounts = $derived(countKeyModes(snapshot.performance.modes));
  const switchSummary = $derived(countSwitches(snapshot.switches));
  const keymapSummary = $derived(summarizeKeymap(snapshot.keymap.keys));

  const gatedCommands = $derived([
    m.gated_reset_profile(),
    m.gated_factory_reset(),
    m.gated_dfu(),
  ]);

  async function copyHardwareSerial() {
    if (!summary.hardwareSerial) return;
    try {
      await globalThis.navigator?.clipboard?.writeText(summary.hardwareSerial);
      copiedSerial = true;
      globalThis.setTimeout(() => {
        copiedSerial = false;
      }, 1500);
    } catch {
      // Clipboard API may be unavailable in restricted contexts.
    }
  }
</script>

<div class="space-y-4">
  <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
    <section class="rounded-lg border border-border bg-card p-4">
      <div class="flex items-center justify-between gap-2">
        <h2 class="text-sm font-semibold">{m.section_device_info()}</h2>
        <button
          type="button"
          class="inline-flex items-center gap-1.5 rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
          disabled={busy}
          onclick={onRefreshInfo}
        >
          <RefreshCw class="size-3.5" />
          {m.action_refresh_info()}
        </button>
      </div>

      <dl class="mt-3 divide-y divide-border/60 text-xs">
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_product()}</dt>
          <dd class="font-medium">
            {summary.device.product ?? "Rainy 75 RT"}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_manufacturer()}</dt>
          <dd>{summary.device.manufacturer ?? "Wob Lab"}</dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_usb_id()}</dt>
          <dd class="font-mono">
            {formatHex16(summary.device.vendorId)}:{formatHex16(
              summary.device.productId,
            )}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_interface()}</dt>
          <dd class="font-mono">
            IF {summary.device.interfaceNumber} (0x{formatHex16(
              summary.device.usagePage,
            )}:0x{formatHex16(summary.device.usage)})
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_path()}</dt>
          <dd class="max-w-56 truncate font-mono" title={summary.device.path}>
            {summary.device.path}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_serial()}</dt>
          <dd class="font-mono">{summary.device.serialNumber ?? "-"}</dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_mcu_serial()}</dt>
          <dd class="flex items-center gap-1.5 font-mono">
            <span
              class="max-w-44 truncate"
              title={summary.hardwareSerial ?? undefined}
            >
              {summary.hardwareSerial ?? "-"}
            </span>
            {#if summary.hardwareSerial}
              <button
                type="button"
                class="inline-flex size-6 items-center justify-center rounded border border-border bg-background hover:bg-accent"
                title={copiedSerial ? m.action_copied() : m.action_copy()}
                onclick={copyHardwareSerial}
              >
                {#if copiedSerial}
                  <Check
                    class="size-3 text-emerald-600 dark:text-emerald-400"
                  />
                {:else}
                  <Copy class="size-3" />
                {/if}
              </button>
            {/if}
          </dd>
        </div>
      </dl>
    </section>

    <section class="rounded-lg border border-border bg-card p-4">
      <div class="flex items-center justify-between gap-2">
        <h2 class="text-sm font-semibold">{m.section_firmware_guide()}</h2>
        <button
          type="button"
          class="rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
          disabled={busy}
          onclick={onCheckFirmwareStatus}
        >
          {m.action_check_fw_status()}
        </button>
      </div>

      <dl class="mt-3 divide-y divide-border/60 text-xs">
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_firmware()}</dt>
          <dd class="flex items-center gap-2">
            <span class="font-mono font-medium">
              {summary.firmware.display}
            </span>
            {#if summary.firmware.updateAvailable}
              <span
                class="rounded bg-amber-500/15 px-1.5 py-0.5 text-[11px] font-medium text-amber-800 dark:text-amber-300"
              >
                {m.firmware_update_available()}
              </span>
            {:else}
              <span class="text-muted-foreground">
                {m.firmware_up_to_date()}
              </span>
            {/if}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_fw_edition()}</dt>
          <dd class="font-medium">
            {#if firmwareStatus}
              {firmwareStatus.edition === "netBar"
                ? m.fw_edition_netbar()
                : m.fw_edition_standard()}
            {:else}
              <span class="font-normal text-muted-foreground">
                {m.fw_edition_unchecked()}
              </span>
            {/if}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_fw_file()}</dt>
          <dd class="font-mono">
            {firmwareStatus?.recommendedFile ?? "0.0.47.uf2"}
          </dd>
        </div>
      </dl>

      <p class="mt-3 text-xs leading-relaxed text-muted-foreground">
        {m.fw_manual_guide()}
      </p>
    </section>
  </div>

  <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
    <section class="rounded-lg border border-border bg-card p-4">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 class="text-sm font-semibold">{m.section_device_summary()}</h2>
        <div class="flex flex-wrap gap-1.5">
          <button
            type="button"
            class="inline-flex items-center gap-1 rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={onReloadConfig}
          >
            <RefreshCw class="size-3.5" />
            {m.action_read_config()}
          </button>
          <button
            type="button"
            class="inline-flex items-center gap-1 rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={onExportBackup}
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
              onchange={onRestoreFile}
              class="hidden"
            />
          </label>
        </div>
      </div>

      <dl class="mt-3 divide-y divide-border/60 text-xs">
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_active_profile()}</dt>
          <dd class="font-medium">
            #{summary.activeProfileIndex + 1}
            {summary.activeProfileName}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_modes()}</dt>
          <dd class="font-mono">
            N {modeCounts.normal} / RT {modeCounts.rt} / PRO {modeCounts.rtPro}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_normal_actuation()}</dt>
          <dd class="font-mono">
            {formatUmRange(snapshot.performance.normalPressUm)} /
            {formatUmRange(snapshot.performance.normalReturnUm)}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_effect()}</dt>
          <dd class="font-mono">
            {snapshot.lighting.enabled
              ? `${snapshot.lighting.effect.name} (0x${formatHex8(snapshot.lighting.effect.rawByte)})`
              : m.value_off()}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_sleep_timeout()}</dt>
          <dd class="font-mono">
            {formatSleepTimeout(
              snapshot.lighting.sleepTimeoutSecs,
              m.value_never(),
            )}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_switches()}</dt>
          <dd class="text-right">
            {#each switchSummary as item (item.label)}
              <span class="ml-2">{item.label}: {item.count}</span>
            {/each}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_adc_top()}</dt>
          <dd class="font-mono">
            {formatIntRange(snapshot.calibration.topAdc)} /
            {formatIntRange(snapshot.calibration.bottomAdc)}
          </dd>
        </div>
        <div class="flex items-center justify-between gap-3 py-2">
          <dt class="text-muted-foreground">{m.label_keymap_summary()}</dt>
          <dd class="font-mono">
            {keymapSummary.fnBindings} / {keymapSummary.socdOverrides} /
            {keymapSummary.comboKeys} / {keymapSummary.dksKeys}
          </dd>
        </div>
      </dl>
    </section>

    <section class="rounded-lg border border-border bg-card p-4">
      <h2 class="text-sm font-semibold">{m.section_gated_controls()}</h2>

      <div
        class="mt-3 rounded-md border border-border bg-background p-3 text-xs"
      >
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="space-y-0.5">
            <div class="font-medium text-foreground">{m.action_reboot()}</div>
            <p class="text-muted-foreground">{m.reboot_hint()}</p>
          </div>
          <button
            type="button"
            class="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-border bg-card px-2.5 py-1.5 font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy || testerRunning || calibrationRunning}
            title={testerRunning || calibrationRunning
              ? m.reboot_blocked_tester()
              : m.action_reboot()}
            onclick={() => (pendingRebootConfirm = true)}
          >
            <Power class="size-3.5" />
            {m.action_reboot()}
          </button>
        </div>

        {#if pendingRebootConfirm}
          <div
            role="alert"
            class="mt-3 space-y-2 rounded-md border border-amber-500/40 bg-amber-500/10 p-2.5 text-amber-900 dark:text-amber-200"
          >
            <p>{m.reboot_confirm_prompt()}</p>
            {#if hasUnsavedChanges}
              <p class="font-medium">{m.reboot_unsaved_extra()}</p>
            {/if}
            <div class="flex flex-wrap gap-2 pt-1">
              <button
                type="button"
                class="rounded-md bg-primary px-2.5 py-1 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                disabled={busy || testerRunning || calibrationRunning}
                onclick={() => {
                  pendingRebootConfirm = false;
                  onRebootKeyboard();
                }}
              >
                {m.action_confirm_reboot()}
              </button>
              <button
                type="button"
                class="inline-flex items-center gap-1 rounded-md border border-border bg-background px-2.5 py-1 font-medium text-foreground hover:bg-accent disabled:opacity-50"
                disabled={busy}
                onclick={onExportBackup}
              >
                <Download class="size-3" />
                {m.action_export_backup()}
              </button>
              <button
                type="button"
                class="rounded-md border border-border bg-background px-2.5 py-1 text-foreground hover:bg-accent"
                onclick={() => (pendingRebootConfirm = false)}
              >
                {m.action_cancel()}
              </button>
            </div>
          </div>
        {/if}
      </div>

      <p class="mt-3 text-xs text-muted-foreground">
        {m.gated_controls_note()}
      </p>

      <ul class="mt-2 divide-y divide-border/60 text-xs">
        {#each gatedCommands as label (label)}
          <li class="flex items-center justify-between gap-3 py-2">
            <span class="text-foreground">{label}</span>
            <span
              class="inline-flex items-center gap-1 rounded border border-border bg-muted px-2 py-0.5 text-[11px] text-muted-foreground"
            >
              <Lock class="size-3" />
              {m.gated_status_locked()}
            </span>
          </li>
        {/each}
      </ul>
    </section>
  </div>

  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex items-center justify-between gap-2">
      <h2 class="text-sm font-semibold">{m.section_keymap()}</h2>
      <button
        type="button"
        class="rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent"
        onclick={() => (showAllKeys = !showAllKeys)}
      >
        {showAllKeys ? m.action_hide_all_keys() : m.action_show_all_keys()}
      </button>
    </div>

    {#if showAllKeys}
      <div class="mt-3 max-h-80 overflow-auto rounded-md border border-border">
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
                <td class="px-2.5 py-1 text-muted-foreground">{key.index}</td>
                <td class="px-2.5 py-1 font-medium">{key.mainLabel}</td>
                <td class="px-2.5 py-1">
                  {key.fnLabel}{key.fnFixed ? " *" : ""}
                </td>
                <td class="px-2.5 py-1">
                  {modeLabel(snapshot.performance.modes[key.index])}
                </td>
                <td class="px-2.5 py-1">
                  {formatUmAsMm(snapshot.performance.normalPressUm[key.index])}
                </td>
                <td class="px-2.5 py-1">
                  {formatUmAsMm(snapshot.performance.rtPressUm[key.index])}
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
</div>
