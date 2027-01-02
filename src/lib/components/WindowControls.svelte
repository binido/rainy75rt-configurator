<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { Copy, Minus, Square, X } from "@lucide/svelte";
  import { Button } from "$lib/components/ui/button";
  import { m } from "../../paraglide/messages.js";

  let {
    closeDisabled,
    onerror,
  }: {
    closeDisabled: boolean;
    onerror: (error: unknown) => void;
  } = $props();

  const appWindow = getCurrentWindow();
  const mac = globalThis.navigator.platform.startsWith("Mac");
  let maximized = $state(false);
  const maximizeLabel = $derived(
    maximized ? m.window_restore() : m.window_maximize(),
  );

  async function syncMaximized() {
    try {
      maximized = await appWindow.isMaximized();
    } catch (error) {
      onerror(error);
    }
  }

  onMount(() => {
    void syncMaximized();
  });
</script>

<svelte:window onresize={syncMaximized} />

<div
  class={`flex shrink-0 items-center gap-0.5 border-border ${mac ? "order-first border-r pr-2" : "border-l pl-2"}`}
>
  <Button
    variant="ghost"
    size="icon"
    title={m.window_minimize()}
    aria-label={m.window_minimize()}
    onclick={() => appWindow.minimize().catch(onerror)}
  >
    <Minus class="size-4" />
  </Button>
  <Button
    variant="ghost"
    size="icon"
    title={maximizeLabel}
    aria-label={maximizeLabel}
    onclick={() =>
      appWindow.toggleMaximize().then(syncMaximized).catch(onerror)}
  >
    {#if maximized}
      <Copy class="size-4" />
    {:else}
      <Square class="size-3.5" />
    {/if}
  </Button>
  <Button
    variant="ghost"
    size="icon"
    title={m.window_close()}
    aria-label={m.window_close()}
    class={`hover:bg-destructive/15 hover:text-destructive ${mac ? "order-first" : ""}`}
    disabled={closeDisabled}
    onclick={() => appWindow.close().catch(onerror)}
  >
    <X class="size-5" />
  </Button>
</div>
