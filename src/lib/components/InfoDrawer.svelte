<script lang="ts">
  import { Check, Copy, X } from "@lucide/svelte";
  import { m } from "../../paraglide/messages.js";

  interface Props {
    mode: "changelog" | "help";
    onClose: () => void;
  }

  let { mode, onClose }: Props = $props();
  let copied = $state(false);

  const UDEV_RULE =
    'KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="36b0", ATTRS{idProduct}=="352f", MODE="0660", GROUP="plugdev", TAG+="uaccess"';

  const CHANGELOG_ENTRIES = [
    {
      version: "System & UI",
      title: "Desktop workspace redesign, drag selection & system queries",
      items: [
        "Hardware MCU serial (0x1D), firmware edition (0x74), and guarded keyboard reboot (0xFF)",
        "Guarded Linux DFU firmware update (0xFC + RainyDLD), local .uf2 SHA-256 validator, and full schema v3 pre-flash backups",
        "Sidebar desktop layout with System/Light/Dark theme switcher and URL tab sync",
        "Click-and-drag rectangular selection on the 81-key ANSI 75% keyboard canvas",
        "Save-to-Flash Key Tester guard, Release Notes drawer, and Help / udev setup guide",
      ],
    },
    {
      version: "Diagnostics",
      title: "Live Key Tester (~25 Hz), switch bodies & USB stability",
      items: [
        "Continuous 0xFD live travel depth streaming (1001-byte + 979-byte decoder)",
        "Manual per-key calibration (0xFE 83 Hz stream, verified top/bottom writes, one-click Undo)",
        "Fixed 4-switch body selector, auto-calibration toggle, and 81-key ADC bounds inspector",
        "Graceful HID close settle and telemetry drain eliminating Linux USB disconnects",
      ],
    },
    {
      version: "Profiles",
      title: "Onboard profiles & selective JSON export/import",
      items: [
        "Onboard profile switching across profiles 1-4 with unsaved-changes confirmation",
        "UTF-8 profile renaming (max 10 chars) and profile 3/4 enable toggles",
        "Open schema v2 JSON export and firmware-checked import with one-click Undo backup",
      ],
    },
    {
      version: "Core",
      title: "Keymap, RGB lighting, Hall effect, SOCD, Combo & DKS",
      items: [
        "Readback-verified RAM writes (0x03) and explicit flash persistence (0x02)",
        "Main/Fn remapping, 20 dynamic effects, serpentine + 5-LED Spacebar per-key RGB",
        "Full 8-region Hall-effect Normal/RT/RT-Pro editing, SOCD, Combo, DKS, and 4 starter presets",
      ],
    },
  ];

  async function handleCopyUdev() {
    try {
      await globalThis.navigator?.clipboard?.writeText(UDEV_RULE);
      copied = true;
      globalThis.setTimeout(() => {
        copied = false;
      }, 1500);
    } catch {
      // Clipboard API may be unavailable in restricted contexts.
    }
  }

  function handleKeydown(event: { key: string }) {
    if (event.key === "Escape") {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="fixed inset-0 z-40 flex justify-end">
  <button
    type="button"
    tabindex="-1"
    aria-label={m.action_close()}
    class="fixed inset-0 bg-black/40"
    onclick={onClose}
  ></button>
  <aside
    aria-label={mode === "changelog"
      ? m.drawer_changelog_title()
      : m.drawer_help_title()}
    class="relative z-10 flex h-full w-full max-w-md flex-col border-l border-border bg-card text-card-foreground shadow-lg"
  >
    <div
      class="flex items-center justify-between border-b border-border px-5 py-3.5"
    >
      <h2 class="text-sm font-semibold">
        {mode === "changelog"
          ? m.drawer_changelog_title()
          : m.drawer_help_title()}
      </h2>
      <button
        type="button"
        class="inline-flex size-7 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground"
        aria-label={m.action_close()}
        onclick={onClose}
      >
        <X class="size-4" />
      </button>
    </div>

    <div class="flex-1 space-y-5 overflow-y-auto p-5 text-xs">
      {#if mode === "changelog"}
        <div
          class="flex items-baseline justify-between border-b border-border pb-3"
        >
          <span class="font-semibold">Rainy 75 RT Configurator</span>
          <span class="font-mono text-muted-foreground">v0.1.0</span>
        </div>

        <div class="space-y-4">
          {#each CHANGELOG_ENTRIES as entry (entry.version)}
            <section class="space-y-1.5">
              <div class="flex items-baseline justify-between gap-2">
                <h3 class="font-semibold text-foreground">{entry.title}</h3>
                <span
                  class="shrink-0 font-mono text-[11px] text-muted-foreground"
                >
                  {entry.version}
                </span>
              </div>
              <ul class="list-disc space-y-1 pl-4 text-muted-foreground">
                {#each entry.items as item (item)}
                  <li>{item}</li>
                {/each}
              </ul>
            </section>
          {/each}
        </div>
      {:else}
        <section class="space-y-2">
          <h3 class="font-semibold text-foreground">
            {m.calib_offline_title()}
          </h3>
          <p class="leading-relaxed text-muted-foreground">
            {m.calib_offline_steps()}
          </p>
        </section>

        <section class="space-y-2 border-t border-border pt-4">
          <div class="flex items-center justify-between gap-2">
            <h3 class="font-semibold text-foreground">{m.help_udev_title()}</h3>
            <button
              type="button"
              class="inline-flex items-center gap-1 rounded-md border border-border bg-background px-2 py-1 font-medium hover:bg-accent"
              onclick={handleCopyUdev}
            >
              {#if copied}
                <Check
                  class="size-3.5 text-emerald-600 dark:text-emerald-400"
                />
                <span>{m.action_copied()}</span>
              {:else}
                <Copy class="size-3.5" />
                <span>{m.action_copy()}</span>
              {/if}
            </button>
          </div>
          <p class="text-muted-foreground">{m.help_udev_hint()}</p>
          <pre
            class="rounded-md border border-border bg-muted/60 p-2.5 font-mono text-[11px] break-all whitespace-pre-wrap text-foreground">{UDEV_RULE}</pre>
        </section>

        <section class="space-y-1.5 border-t border-border pt-4">
          <h3 class="font-semibold text-foreground">{m.help_about_title()}</h3>
          <p class="leading-relaxed text-muted-foreground">
            {m.help_about_body()}
          </p>
        </section>
      {/if}
    </div>
  </aside>
</div>
