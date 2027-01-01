<script lang="ts">
  import { m } from "../../paraglide/messages.js";
  import KeyboardGrid from "./KeyboardGrid.svelte";
  import type {
    KeyLayer,
    KeycodeCategory,
    KeycodeInfo,
    KeymapConfig,
  } from "$lib/types.js";

  interface Props {
    keymap: KeymapConfig;
    keycodes: KeycodeInfo[];
    busy: boolean;
    onRemap: (layer: KeyLayer, index: number, code: number) => void;
    onClear: (layer: KeyLayer, index: number) => void;
  }

  let { keymap, keycodes, busy, onRemap, onClear }: Props = $props();

  let layer = $state<KeyLayer>("main");
  let selectedIndex = $state<number | null>(null);
  let activeCategory = $state<KeycodeCategory>("basic");
  let search = $state("");

  const selectedEntry = $derived(
    selectedIndex !== null ? (keymap.keys[selectedIndex] ?? null) : null,
  );
  const selectedIsLocked = $derived(
    selectedEntry !== null && layer === "fn" && selectedEntry.fnFixed,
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

  function handleClear(index: number) {
    const entry = keymap.keys[index];
    if (!entry || (layer === "fn" && entry.fnFixed)) return;
    onClear(layer, index);
  }
</script>

<div class="space-y-4">
  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 text-xs font-medium ${
            layer === "main"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => (layer = "main")}
        >
          {m.layer_main()}
        </button>
        <button
          type="button"
          class={`rounded-md border px-3 py-1.5 text-xs font-medium ${
            layer === "fn"
              ? "border-primary bg-primary text-primary-foreground"
              : "border-border bg-background hover:bg-accent"
          }`}
          onclick={() => (layer = "fn")}
        >
          {m.layer_fn()}
        </button>
      </div>

      {#if selectedEntry}
        <div class="flex items-center gap-2 text-xs">
          <span class="font-mono text-muted-foreground">
            #{selectedEntry.index}
            {layer === "main"
              ? `${selectedEntry.mainLabel} (${selectedEntry.mainCode})`
              : `${selectedEntry.fnLabel} (${selectedEntry.fnCode})`}
          </span>
          <button
            type="button"
            class="rounded-md border border-border bg-background px-2.5 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50"
            disabled={busy || selectedIsLocked}
            onclick={() => handleClear(selectedEntry.index)}
          >
            {m.action_clear_key()}
          </button>
        </div>
      {/if}
    </div>

    <p class="mt-2 text-xs text-muted-foreground">{m.keymap_hint()}</p>

    <div class="mt-3">
      <KeyboardGrid
        keys={keymap.keys}
        mode="keymap"
        {layer}
        selectedIndices={selectedIndex !== null ? [selectedIndex] : []}
        onSelect={(idx) => (selectedIndex = idx)}
        onClear={handleClear}
      />
    </div>
  </section>

  <section class="rounded-lg border border-border bg-card p-4">
    {#if selectedEntry === null}
      <p class="text-sm text-muted-foreground">{m.keymap_select_prompt()}</p>
    {:else if selectedIsLocked}
      <p class="text-sm text-destructive">{m.keymap_fixed_fn_notice()}</p>
    {:else}
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="flex flex-wrap gap-1.5">
          {#each categories as cat (cat.id)}
            <button
              type="button"
              class={`rounded-md border px-2.5 py-1 text-xs font-medium ${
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
          class="w-48 rounded-md border border-input bg-background px-2.5 py-1 text-xs outline-none focus:ring-1 focus:ring-ring"
        />
      </div>

      <div
        class="mt-3 grid max-h-60 grid-cols-4 gap-1.5 overflow-y-auto sm:grid-cols-6 md:grid-cols-8"
      >
        {#each filteredKeycodes as item (item.code)}
          <button
            type="button"
            class="rounded border border-border bg-background px-2 py-1.5 font-mono text-xs hover:border-primary hover:bg-accent disabled:opacity-50"
            disabled={busy}
            onclick={() => onRemap(layer, selectedEntry.index, item.code)}
            title={`Code ${item.code}`}
          >
            {item.label}
          </button>
        {/each}
      </div>
    {/if}
  </section>
</div>
