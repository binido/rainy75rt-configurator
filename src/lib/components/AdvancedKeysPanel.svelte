<script lang="ts">
  import { m } from "../../paraglide/messages.js";
  import { formatUmAsMm } from "$lib/format.js";
  import KeyboardGrid from "./KeyboardGrid.svelte";
  import type {
    AdvancedKeySlot,
    ComboKeyConfig,
    DksActionInput,
    DksKeyConfig,
    DksTriggerMode,
    KeycodeCategory,
    KeycodeInfo,
    KeymapConfig,
    SocdQuickPair,
  } from "$lib/types.js";

  interface Props {
    keymap: KeymapConfig;
    keycodes: KeycodeInfo[];
    loadedSlot: AdvancedKeySlot | null;
    busy: boolean;
    onSetSocd: (keyIndex: number, keycode: number) => void;
    onClearSocd: (keyIndex: number) => void;
    onQuickSocd: (pair: SocdQuickPair) => void;
    onClearAllSocd: () => void;
    onLoadSlot: (keyIndex: number) => void;
    onSetCombo: (keyIndex: number, config: ComboKeyConfig) => void;
    onSetDks: (keyIndex: number, config: DksKeyConfig) => void;
    onClearAdvanced: (keyIndex: number) => void;
  }

  let {
    keymap,
    keycodes,
    loadedSlot,
    busy,
    onSetSocd,
    onClearSocd,
    onQuickSocd,
    onClearAllSocd,
    onLoadSlot,
    onSetCombo,
    onSetDks,
    onClearAdvanced,
  }: Props = $props();

  let subTab = $state<"socd" | "combo" | "dks">("socd");
  let selectedIndex = $state<number | null>(null);
  let activeCategory = $state<KeycodeCategory>("basic");
  let search = $state("");

  // Combo editor state
  let activeComboSlot = $state(0);
  let comboCodes = $state<[number, number, number, number]>([
    1000, 1000, 1000, 1000,
  ]);
  let comboTriggerOriginal = $state(false);

  // DKS editor state
  let activeDksAction = $state(0);
  let dksActions = $state<
    [DksActionInput, DksActionInput, DksActionInput, DksActionInput]
  >([
    { keycode: 1000, bands: ["off", "off", "off", "off"] },
    { keycode: 1000, bands: ["off", "off", "off", "off"] },
    { keycode: 1000, bands: ["off", "off", "off", "off"] },
    { keycode: 1000, bands: ["off", "off", "off", "off"] },
  ]);
  let dksTopUm = $state(1000);
  let dksBottomUm = $state(3000);
  let dksSingleTime = $state(1);
  let dksDelayTime = $state(0);
  let dksRandomTime = $state(0);
  let dksTriggerOriginal = $state(false);

  const selectedEntry = $derived(
    selectedIndex !== null ? (keymap.keys[selectedIndex] ?? null) : null,
  );

  const keycodeLabelMap = $derived(
    new Map(keycodes.map((item) => [item.code, item.label])),
  );

  const filteredKeycodes = $derived.by(() => {
    const query = search.trim().toLowerCase();
    return keycodes.filter((item) => {
      if (query) {
        return (
          item.label.toLowerCase().includes(query) ||
          String(item.code).includes(query)
        );
      }
      return item.category === activeCategory;
    });
  });

  const categories = $derived<Array<{ id: KeycodeCategory; label: string }>>([
    { id: "basic", label: m.cat_basic() },
    { id: "extended", label: m.cat_extended() },
    { id: "system", label: m.cat_system() },
    { id: "keyboard", label: m.cat_keyboard() },
    { id: "rtOther", label: m.cat_rt_other() },
  ]);

  $effect(() => {
    if (!loadedSlot || loadedSlot.keyIndex !== selectedIndex) return;
    if (loadedSlot.bindMode.kind === "combo") {
      comboCodes = [...loadedSlot.comboKeycodes] as [
        number,
        number,
        number,
        number,
      ];
      comboTriggerOriginal = loadedSlot.triggerOriginal;
    } else if (loadedSlot.bindMode.kind === "dks") {
      dksActions = loadedSlot.dksActions.map((act) => ({
        keycode: act.keycode,
        bands: [...act.bands] as [
          DksTriggerMode,
          DksTriggerMode,
          DksTriggerMode,
          DksTriggerMode,
        ],
      })) as [DksActionInput, DksActionInput, DksActionInput, DksActionInput];
      dksTopUm = Math.max(100, Math.min(3200, loadedSlot.topTravelUm));
      dksBottomUm = Math.max(
        dksTopUm + 100,
        Math.min(3300, loadedSlot.bottomTravelUm),
      );
      dksSingleTime = Math.max(1, Math.min(50, loadedSlot.singlePressTime));
      dksDelayTime = Math.max(0, Math.min(10, loadedSlot.delayTime));
      dksRandomTime = Math.max(0, Math.min(10, loadedSlot.randomDelayTime));
      dksTriggerOriginal = loadedSlot.triggerOriginal;
    } else {
      comboCodes = [1000, 1000, 1000, 1000];
      comboTriggerOriginal = false;
      dksActions = [
        { keycode: 1000, bands: ["off", "off", "off", "off"] },
        { keycode: 1000, bands: ["off", "off", "off", "off"] },
        { keycode: 1000, bands: ["off", "off", "off", "off"] },
        { keycode: 1000, bands: ["off", "off", "off", "off"] },
      ];
      dksTopUm = 1000;
      dksBottomUm = 3000;
      dksSingleTime = 1;
      dksDelayTime = 0;
      dksRandomTime = 0;
      dksTriggerOriginal = false;
    }
  });

  function labelForCode(code: number): string {
    if (code === 1000) return m.combo_slot_empty();
    return keycodeLabelMap.get(code) ?? `#${code}`;
  }

  function handleSelectKey(index: number) {
    selectedIndex = index;
    if (subTab !== "socd") {
      onLoadSlot(index);
    }
  }

  function handleSubTab(next: "socd" | "combo" | "dks") {
    subTab = next;
    if (next !== "socd" && selectedIndex !== null) {
      onLoadSlot(selectedIndex);
    }
  }

  function handleRightClick(index: number) {
    if (subTab === "socd") {
      onClearSocd(index);
    } else {
      onClearAdvanced(index);
    }
  }

  function handlePickCode(code: number) {
    if (selectedIndex === null) return;
    if (subTab === "socd") {
      onSetSocd(selectedIndex, code);
    } else if (subTab === "combo") {
      const next: [number, number, number, number] = [...comboCodes];
      next[activeComboSlot] = code;
      comboCodes = next;
      if (activeComboSlot < 3) {
        activeComboSlot += 1;
      }
    } else {
      dksActions = dksActions.map((act, idx) =>
        idx === activeDksAction ? { ...act, keycode: code } : act,
      ) as [DksActionInput, DksActionInput, DksActionInput, DksActionInput];
    }
  }

  function cycleDksBand(actionIdx: number, bandIdx: number) {
    const order: DksTriggerMode[] = ["off", "long", "short"];
    dksActions = dksActions.map((act, idx) => {
      if (idx !== actionIdx) return act;
      const bands = [...act.bands] as [
        DksTriggerMode,
        DksTriggerMode,
        DksTriggerMode,
        DksTriggerMode,
      ];
      const nextIdx = (order.indexOf(bands[bandIdx]) + 1) % order.length;
      bands[bandIdx] = order[nextIdx];
      return { ...act, bands };
    }) as [DksActionInput, DksActionInput, DksActionInput, DksActionInput];
  }

  function bandLabel(mode: DksTriggerMode): string {
    if (mode === "long") return m.dks_band_long();
    if (mode === "short") return m.dks_band_short();
    return m.dks_band_off();
  }

  function handleTopUmChange(nextTop: number) {
    dksTopUm = nextTop;
    if (dksBottomUm < nextTop + 100) {
      dksBottomUm = Math.min(3300, nextTop + 100);
    }
  }

  function handleApplyCombo() {
    if (selectedIndex === null) return;
    onSetCombo(selectedIndex, {
      keycodes: [...comboCodes],
      triggerOriginal: comboTriggerOriginal,
    });
  }

  function handleApplyDks() {
    if (selectedIndex === null) return;
    onSetDks(selectedIndex, {
      actions: dksActions.map((a) => ({
        keycode: a.keycode,
        bands: [...a.bands] as [
          DksTriggerMode,
          DksTriggerMode,
          DksTriggerMode,
          DksTriggerMode,
        ],
      })) as [DksActionInput, DksActionInput, DksActionInput, DksActionInput],
      topTravelUm: dksTopUm,
      bottomTravelUm: dksBottomUm,
      singlePressTime: dksSingleTime,
      delayTime: dksDelayTime,
      randomDelayTime: dksRandomTime,
      triggerOriginal: dksTriggerOriginal,
    });
  }
</script>

<div class="space-y-4">
  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex gap-1.5 text-xs">
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 font-medium ${
            subTab === "socd"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => handleSubTab("socd")}
        >
          {m.adv_subtab_socd()}
        </button>
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 font-medium ${
            subTab === "combo"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => handleSubTab("combo")}
        >
          {m.adv_subtab_combo()}
        </button>
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 font-medium ${
            subTab === "dks"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => handleSubTab("dks")}
        >
          {m.adv_subtab_dks()}
        </button>
      </div>

      {#if subTab === "socd"}
        <div class="flex flex-wrap gap-1.5 text-xs">
          <button
            type="button"
            class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={() => onQuickSocd("ad")}
          >
            {m.socd_quick_ad()}
          </button>
          <button
            type="button"
            class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={() => onQuickSocd("ws")}
          >
            {m.socd_quick_ws()}
          </button>
          <button
            type="button"
            class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={onClearAllSocd}
          >
            {m.socd_clear_all()}
          </button>
        </div>
      {/if}
    </div>

    {#if subTab === "socd"}
      <p
        class="mt-3 rounded-md border border-amber-500/40 bg-amber-500/10 p-2.5 text-xs text-amber-800 dark:text-amber-300"
      >
        {m.socd_notice()}
      </p>
    {/if}

    <div class="mt-3">
      <KeyboardGrid
        keys={keymap.keys}
        mode="advanced"
        selectedIndices={selectedIndex !== null ? [selectedIndex] : []}
        onSelect={handleSelectKey}
        onClear={handleRightClick}
      />
    </div>
  </section>

  <section class="rounded-lg border border-border bg-card p-4">
    {#if selectedEntry === null}
      <p class="text-sm text-muted-foreground">{m.adv_select_prompt()}</p>
    {:else}
      <div class="space-y-4 text-xs">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="font-mono text-muted-foreground">
            #{selectedEntry.index} · {selectedEntry.mainLabel}
            {#if subTab === "socd"}
              · {m.socd_current_override()}:
              <strong class="text-foreground">
                {selectedEntry.socdOverrideCode === 1000
                  ? "-"
                  : selectedEntry.socdOverrideLabel}
              </strong>
            {/if}
          </div>

          {#if subTab === "socd"}
            <button
              type="button"
              class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
              disabled={busy}
              onclick={() => onClearSocd(selectedEntry.index)}
            >
              {m.socd_clear_key()}
            </button>
          {:else}
            <button
              type="button"
              class="rounded-md border border-border bg-background px-2.5 py-1 font-medium hover:bg-accent disabled:opacity-50"
              disabled={busy}
              onclick={() => onClearAdvanced(selectedEntry.index)}
            >
              {m.adv_clear_binding()}
            </button>
          {/if}
        </div>

        {#if subTab === "combo"}
          <div class="space-y-3 rounded-md border border-border/70 p-3">
            <div class="font-medium">{m.combo_slots_label()}</div>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
              {#each comboCodes as code, idx (idx)}
                <div class="flex items-center gap-1">
                  <button
                    type="button"
                    class={`flex-1 rounded border px-2 py-1.5 font-mono ${
                      activeComboSlot === idx
                        ? "border-primary bg-primary/15"
                        : "border-border bg-background"
                    }`}
                    onclick={() => (activeComboSlot = idx)}
                  >
                    {idx + 1}: {labelForCode(code)}
                  </button>
                  <button
                    type="button"
                    class="rounded border border-border px-1.5 py-1.5 hover:bg-accent"
                    onclick={() => {
                      const next: [number, number, number, number] = [
                        ...comboCodes,
                      ];
                      next[idx] = 1000;
                      comboCodes = next;
                    }}
                  >
                    ×
                  </button>
                </div>
              {/each}
            </div>

            <div class="flex flex-wrap items-center justify-between gap-3">
              <label class="flex items-center gap-2">
                <input
                  type="checkbox"
                  bind:checked={comboTriggerOriginal}
                  class="size-4"
                />
                <span>{m.combo_trigger_original()}</span>
              </label>
              <button
                type="button"
                class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                disabled={busy}
                onclick={handleApplyCombo}
              >
                {m.combo_apply()}
              </button>
            </div>
          </div>
        {:else if subTab === "dks"}
          <div class="space-y-3 rounded-md border border-border/70 p-3">
            <div class="font-medium">{m.dks_actions_label()}</div>

            <div class="space-y-2">
              {#each dksActions as act, actionIdx (actionIdx)}
                <div class="flex flex-wrap items-center gap-2">
                  <button
                    type="button"
                    class={`w-28 rounded border px-2 py-1 font-mono ${
                      activeDksAction === actionIdx
                        ? "border-primary bg-primary/15"
                        : "border-border bg-background"
                    }`}
                    onclick={() => (activeDksAction = actionIdx)}
                  >
                    #{actionIdx + 1}: {labelForCode(act.keycode)}
                  </button>
                  <button
                    type="button"
                    class="rounded border border-border px-1.5 py-1 hover:bg-accent"
                    onclick={() => {
                      dksActions = dksActions.map((item, idx) =>
                        idx === actionIdx
                          ? {
                              keycode: 1000,
                              bands: ["off", "off", "off", "off"],
                            }
                          : item,
                      ) as [
                        DksActionInput,
                        DksActionInput,
                        DksActionInput,
                        DksActionInput,
                      ];
                    }}
                  >
                    ×
                  </button>
                  <div class="flex flex-1 gap-1.5">
                    {#each act.bands as band, bandIdx (bandIdx)}
                      <button
                        type="button"
                        class={`flex-1 rounded border px-2 py-1 font-mono ${
                          band === "off"
                            ? "border-border bg-background text-muted-foreground"
                            : band === "long"
                              ? "border-primary bg-primary text-primary-foreground"
                              : "border-primary bg-primary/25 text-foreground"
                        }`}
                        onclick={() => cycleDksBand(actionIdx, bandIdx)}
                      >
                        Z{bandIdx + 1}: {bandLabel(band)}
                      </button>
                    {/each}
                  </div>
                </div>
              {/each}
            </div>

            <div class="grid grid-cols-1 gap-3 pt-1 md:grid-cols-2">
              <label class="block space-y-1">
                <span class="flex justify-between">
                  <span class="text-muted-foreground">
                    {m.dks_top_travel()}
                  </span>
                  <span class="font-mono">{formatUmAsMm(dksTopUm)}</span>
                </span>
                <input
                  type="range"
                  min="100"
                  max="3200"
                  step="100"
                  value={dksTopUm}
                  oninput={(e) =>
                    handleTopUmChange(Number(e.currentTarget.value))}
                  class="w-full"
                />
              </label>

              <label class="block space-y-1">
                <span class="flex justify-between">
                  <span class="text-muted-foreground">
                    {m.dks_bottom_travel()}
                  </span>
                  <span class="font-mono">{formatUmAsMm(dksBottomUm)}</span>
                </span>
                <input
                  type="range"
                  min={dksTopUm + 100}
                  max="3300"
                  step="100"
                  bind:value={dksBottomUm}
                  class="w-full"
                />
              </label>
            </div>

            <div class="grid grid-cols-3 gap-3">
              <label class="block space-y-1">
                <span class="text-muted-foreground">{m.dks_single_time()}</span>
                <input
                  type="number"
                  min="1"
                  max="50"
                  bind:value={dksSingleTime}
                  class="w-full rounded border border-input bg-background px-2 py-1 font-mono"
                />
              </label>
              <label class="block space-y-1">
                <span class="text-muted-foreground">{m.dks_delay_time()}</span>
                <input
                  type="number"
                  min="0"
                  max="10"
                  bind:value={dksDelayTime}
                  class="w-full rounded border border-input bg-background px-2 py-1 font-mono"
                />
              </label>
              <label class="block space-y-1">
                <span class="text-muted-foreground">{m.dks_random_time()}</span>
                <input
                  type="number"
                  min="0"
                  max="10"
                  bind:value={dksRandomTime}
                  class="w-full rounded border border-input bg-background px-2 py-1 font-mono"
                />
              </label>
            </div>

            <div class="flex flex-wrap items-center justify-between gap-3">
              <label class="flex items-center gap-2">
                <input
                  type="checkbox"
                  bind:checked={dksTriggerOriginal}
                  class="size-4"
                />
                <span>{m.combo_trigger_original()}</span>
              </label>
              <button
                type="button"
                class="rounded-md bg-primary px-3 py-1.5 font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                disabled={busy}
                onclick={handleApplyDks}
              >
                {m.dks_apply()}
              </button>
            </div>
          </div>
        {/if}

        <div class="space-y-2 border-t border-border pt-3">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex flex-wrap gap-1.5">
              {#each categories as cat (cat.id)}
                <button
                  type="button"
                  class={`rounded-md border px-2.5 py-1 font-medium ${
                    activeCategory === cat.id && !search.trim()
                      ? "border-primary bg-primary text-primary-foreground"
                      : "border-border bg-background hover:bg-accent"
                  }`}
                  onclick={() => {
                    activeCategory = cat.id;
                    search = "";
                  }}
                >
                  {cat.label}
                </button>
              {/each}
            </div>

            <input
              type="text"
              bind:value={search}
              placeholder={m.keymap_search_placeholder()}
              class="w-48 rounded-md border border-input bg-background px-2.5 py-1 outline-none focus:ring-1 focus:ring-ring"
            />
          </div>

          <div
            class="grid max-h-52 grid-cols-4 gap-1.5 overflow-y-auto sm:grid-cols-6 md:grid-cols-8"
          >
            {#each filteredKeycodes as item (item.code)}
              <button
                type="button"
                class="rounded border border-border bg-background px-2 py-1.5 font-mono hover:border-primary hover:bg-accent disabled:opacity-50"
                disabled={busy}
                onclick={() => handlePickCode(item.code)}
                title={`Code ${item.code}`}
              >
                {item.label}
              </button>
            {/each}
          </div>
        </div>
      </div>
    {/if}
  </section>
</div>
