<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";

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
  <section class="surface">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <Button
          size="sm"
          variant="chip"
          aria-pressed={layer === "main"}
          onclick={() => (layer = "main")}
        >
          {m.layer_main()}
        </Button>
        <Button
          size="sm"
          variant="chip"
          aria-pressed={layer === "fn"}
          onclick={() => (layer = "fn")}
        >
          {m.layer_fn()}
        </Button>
      </div>

      {#if selectedEntry}
        <div class="flex items-center gap-2 text-xs">
          <span class="font-mono text-muted-foreground">
            #{selectedEntry.index}
            {layer === "main"
              ? `${selectedEntry.mainLabel} (${selectedEntry.mainCode})`
              : `${selectedEntry.fnLabel} (${selectedEntry.fnCode})`}
          </span>
          <Button
            variant="outline"
            size="sm"
            disabled={busy || selectedIsLocked}
            onclick={() => handleClear(selectedEntry.index)}
          >
            {m.action_clear_key()}
          </Button>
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

  <section class="surface">
    {#if selectedEntry === null}
      <p class="text-sm text-muted-foreground">{m.keymap_select_prompt()}</p>
    {:else if selectedIsLocked}
      <p class="text-sm text-destructive">{m.keymap_fixed_fn_notice()}</p>
    {:else}
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="flex flex-wrap gap-1.5">
          {#each categories as cat (cat.id)}
            <Button
              size="sm"
              variant="chip"
              aria-pressed={activeCategory === cat.id && !search.trim()}
              onclick={() => {
                activeCategory = cat.id;
                search = "";
              }}
            >
              {cat.label}
            </Button>
          {/each}
        </div>

        <Input
          type="text"
          bind:value={search}
          placeholder={m.keymap_search_placeholder()}
          aria-label={m.keymap_search_placeholder()}
          class="w-48 rounded-full border-transparent bg-muted px-4"
        />
      </div>

      <div
        class="mt-3 grid max-h-60 grid-cols-4 gap-1.5 overflow-y-auto sm:grid-cols-6 md:grid-cols-8"
      >
        {#each filteredKeycodes as item (item.code)}
          <Button
            variant="secondary"
            size="sm"
            class="rounded-md font-mono"
            disabled={busy}
            onclick={() => onRemap(layer, selectedEntry.index, item.code)}
            title={`Code ${item.code}`}
          >
            {item.label}
          </Button>
        {/each}
      </div>
    {/if}
  </section>
</div>
