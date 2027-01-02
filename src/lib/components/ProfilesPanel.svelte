<script lang="ts">
  import { Button, buttonVariants } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";

  import { m } from "../../paraglide/messages.js";
  import {
    detectBackupSections,
    downloadBackupJson,
    readBackupFile,
  } from "$lib/backupFile.js";
  import type {
    BackupRestoreScope,
    ConfigBackup,
    FirmwareVersion,
    ImportOptions,
    ProfileState,
  } from "$lib/types.js";

  interface Props {
    profiles: ProfileState;
    firmware: FirmwareVersion;
    hasUnsavedChanges: boolean;
    preImportBackup: ConfigBackup | null;
    busy: boolean;
    onSwitchProfile: (profileIndex: number, saveFirst: boolean) => void;
    onRenameProfile: (profileIndex: number, name: string) => void;
    onToggleProfileEnabled: (profileIndex: number, enabled: boolean) => void;
    onExportSections: (scope: BackupRestoreScope) => void;
    onImportConfig: (backup: ConfigBackup, options: ImportOptions) => void;
    onUndoImport: () => void;
  }

  let {
    profiles,
    firmware,
    hasUnsavedChanges,
    preImportBackup,
    busy,
    onSwitchProfile,
    onRenameProfile,
    onToggleProfileEnabled,
    onExportSections,
    onImportConfig,
    onUndoImport,
  }: Props = $props();

  let draftNames = $derived(profiles.profiles.map((slot) => slot.name));
  let pendingSwitchTarget = $state<number | null>(null);

  let exportScope = $state<BackupRestoreScope>({
    keymap: true,
    lighting: true,
    performance: true,
    advanced: true,
  });

  let stagedBackup = $state<ConfigBackup | null>(null);
  let stagedFileName = $state<string>("");
  let stagedAvailable = $state<BackupRestoreScope>({
    keymap: false,
    lighting: false,
    performance: false,
    advanced: false,
  });
  let importScope = $state<BackupRestoreScope>({
    keymap: false,
    lighting: false,
    performance: false,
    advanced: false,
  });
  let allowFirmwareMismatch = $state(false);
  let saveAfterImport = $state(false);
  let parseError = $state<string | null>(null);

  const exportEmpty = $derived(
    !exportScope.keymap &&
      !exportScope.lighting &&
      !exportScope.performance &&
      !exportScope.advanced,
  );

  const importEmpty = $derived(
    !importScope.keymap &&
      !importScope.lighting &&
      !importScope.performance &&
      !importScope.advanced,
  );

  const firmwareMismatch = $derived(
    stagedBackup !== null && stagedBackup.firmwarePacked !== firmware.packed,
  );

  function requestSwitch(index: number) {
    if (hasUnsavedChanges) {
      pendingSwitchTarget = index;
      return;
    }
    onSwitchProfile(index, false);
  }

  function confirmSwitch(saveFirst: boolean) {
    if (pendingSwitchTarget === null) return;
    const target = pendingSwitchTarget;
    pendingSwitchTarget = null;
    onSwitchProfile(target, saveFirst);
  }

  async function handleChooseImportFile(event: {
    currentTarget: {
      files: ArrayLike<{ name?: string; text: () => Promise<string> }> | null;
      value: string;
    };
  }) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    if (!file) return;
    parseError = null;
    try {
      const parsed = await readBackupFile(file);
      const avail = detectBackupSections(parsed);
      stagedBackup = parsed;
      stagedFileName = file.name ?? "config.json";
      stagedAvailable = avail;
      importScope = { ...avail };
      allowFirmwareMismatch = false;
    } catch (err) {
      stagedBackup = null;
      parseError = err instanceof Error ? err.message : String(err);
    }
  }

  function handleApplyImport() {
    if (!stagedBackup || importEmpty) return;
    onImportConfig(stagedBackup, {
      scope: { ...importScope },
      save: saveAfterImport,
      allowFirmwareMismatch,
    });
  }
</script>

<div class="space-y-4">
  <section class="surface">
    <h2 class="text-lg font-medium">{m.section_profiles()}</h2>
    <p class="mt-1 text-xs text-muted-foreground">{m.profiles_hint()}</p>

    {#if pendingSwitchTarget !== null}
      <div
        role="alert"
        class="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-xs"
      >
        <span>{m.profile_unsaved_warning()}</span>
        <div class="flex flex-wrap gap-2">
          <Button size="sm" disabled={busy} onclick={() => confirmSwitch(true)}>
            {m.profile_save_and_switch()}
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onclick={() => confirmSwitch(false)}
          >
            {m.profile_discard_and_switch()}
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={() => (pendingSwitchTarget = null)}
          >
            {m.action_cancel()}
          </Button>
        </div>
      </div>
    {/if}

    <div class="mt-3 space-y-2.5">
      {#each profiles.profiles as slot (slot.index)}
        <div
          class={`flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 text-xs ${
            slot.active
              ? "border-primary bg-primary/5"
              : "border-border bg-background/60"
          }`}
        >
          <div class="flex flex-wrap items-center gap-2">
            <span class="font-mono font-semibold">#{slot.index + 1}</span>
            <Input
              type="text"
              maxlength={10}
              value={draftNames[slot.index] ?? slot.name}
              placeholder={m.profile_name_placeholder()}
              oninput={(e) => {
                const next = [...draftNames];
                next[slot.index] = e.currentTarget.value;
                draftNames = next;
              }}
              class="w-36"
            />
            <Button
              variant="outline"
              size="sm"
              disabled={busy ||
                !(draftNames[slot.index] ?? "").trim() ||
                (draftNames[slot.index] ?? "").trim() === slot.name}
              onclick={() =>
                onRenameProfile(
                  slot.index,
                  (draftNames[slot.index] ?? "").trim(),
                )}
            >
              {m.profile_rename()}
            </Button>
          </div>

          <div class="flex flex-wrap items-center gap-2">
            {#if slot.index >= 2}
              <label class="flex items-center gap-1.5 text-muted-foreground">
                <input
                  type="checkbox"
                  checked={slot.enabled}
                  disabled={busy || slot.active}
                  onchange={(e) =>
                    onToggleProfileEnabled(slot.index, e.currentTarget.checked)}
                />
                <span>
                  {slot.enabled ? m.profile_enabled() : m.profile_disabled()}
                </span>
              </label>
            {:else}
              <span class="text-muted-foreground">{m.profile_enabled()}</span>
            {/if}

            {#if slot.active}
              <span
                class="rounded bg-primary/15 px-2 py-1 font-medium text-primary"
              >
                {m.profile_active()}
              </span>
            {:else}
              <Button
                size="sm"
                disabled={busy || !slot.enabled}
                onclick={() => requestSwitch(slot.index)}
              >
                {m.profile_switch()}
              </Button>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  </section>

  <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
    <section class="surface text-xs">
      <h2 class="text-lg font-medium">{m.io_export_title()}</h2>
      <p class="mt-1 text-muted-foreground">{m.io_export_hint()}</p>

      <div class="mt-3 space-y-2">
        <label class="flex items-center gap-2">
          <input type="checkbox" bind:checked={exportScope.keymap} />
          <span>{m.io_sec_keymap()}</span>
        </label>
        <label class="flex items-center gap-2">
          <input type="checkbox" bind:checked={exportScope.lighting} />
          <span>{m.io_sec_lighting()}</span>
        </label>
        <label class="flex items-center gap-2">
          <input type="checkbox" bind:checked={exportScope.performance} />
          <span>{m.io_sec_performance()}</span>
        </label>
        <label class="flex items-center gap-2">
          <input type="checkbox" bind:checked={exportScope.advanced} />
          <span>{m.io_sec_advanced()}</span>
        </label>
      </div>

      <Button
        class="mt-4"
        disabled={busy || exportEmpty}
        onclick={() => onExportSections({ ...exportScope })}
      >
        {m.io_export_button()}
      </Button>
    </section>

    <section class="surface text-xs">
      <h2 class="text-lg font-medium">{m.io_import_title()}</h2>
      <p class="mt-1 text-muted-foreground">{m.io_import_hint()}</p>

      <div class="mt-3">
        <label
          class={buttonVariants({
            variant: "outline",
            size: "sm",
            class:
              "cursor-pointer focus-within:ring-2 focus-within:ring-ring has-disabled:opacity-50",
          })}
        >
          {m.io_choose_file()}
          <input
            type="file"
            accept="application/json,.json"
            class="sr-only"
            disabled={busy}
            onchange={handleChooseImportFile}
          />
        </label>
      </div>

      {#if parseError}
        <p class="mt-2 text-destructive">{parseError}</p>
      {/if}

      {#if stagedBackup}
        <div class="mt-3 space-y-2.5 rounded-md border border-border/80 p-3">
          <div class="font-mono text-muted-foreground">
            {m.io_import_file_info()}:
            <strong class="text-foreground">{stagedFileName}</strong>
            (schema v{stagedBackup.schemaVersion}, {stagedBackup.firmwareDisplay},
            #{stagedBackup.activeProfileIndex + 1}
            {stagedBackup.activeProfileName})
          </div>

          {#if firmwareMismatch}
            <div
              role="alert"
              class="rounded border border-amber-500/40 bg-amber-500/10 p-2 text-amber-800 dark:text-amber-300"
            >
              <div>{m.io_firmware_mismatch()}</div>
              <label class="mt-1.5 flex items-center gap-2 text-foreground">
                <input type="checkbox" bind:checked={allowFirmwareMismatch} />
                <span>{m.io_allow_fw_mismatch()}</span>
              </label>
            </div>
          {/if}

          <div class="space-y-1.5">
            {#if stagedAvailable.keymap}
              <label class="flex items-center gap-2">
                <input type="checkbox" bind:checked={importScope.keymap} />
                <span>{m.io_sec_keymap()}</span>
              </label>
            {/if}
            {#if stagedAvailable.lighting}
              <label class="flex items-center gap-2">
                <input type="checkbox" bind:checked={importScope.lighting} />
                <span>{m.io_sec_lighting()}</span>
              </label>
            {/if}
            {#if stagedAvailable.performance}
              <label class="flex items-center gap-2">
                <input type="checkbox" bind:checked={importScope.performance} />
                <span>{m.io_sec_performance()}</span>
              </label>
            {/if}
            {#if stagedAvailable.advanced}
              <label class="flex items-center gap-2">
                <input type="checkbox" bind:checked={importScope.advanced} />
                <span>{m.io_sec_advanced()}</span>
              </label>
            {/if}
          </div>

          <label class="flex items-center gap-2 pt-1">
            <input type="checkbox" bind:checked={saveAfterImport} />
            <span>{m.io_save_after_import()}</span>
          </label>

          <Button
            disabled={busy ||
              importEmpty ||
              (firmwareMismatch && !allowFirmwareMismatch)}
            onclick={handleApplyImport}
          >
            {m.io_import_apply()}
          </Button>
        </div>
      {/if}

      {#if preImportBackup}
        <div
          class="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-md border border-emerald-500/40 bg-emerald-500/10 p-2.5"
        >
          <span>{m.io_undo_banner()}</span>
          <div class="flex flex-wrap gap-1.5">
            <Button size="sm" disabled={busy} onclick={onUndoImport}>
              {m.io_undo_button()}
            </Button>
            <Button
              variant="outline"
              size="sm"
              onclick={() =>
                preImportBackup &&
                downloadBackupJson(preImportBackup, "rainy75rt-pre-import")}
            >
              {m.io_download_pre_backup()}
            </Button>
          </div>
        </div>
      {/if}
    </section>
  </div>
</div>
