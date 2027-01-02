<script lang="ts">
  import { Popover } from "bits-ui";
  import { m } from "../../paraglide/messages.js";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { hexToRgb, rgbToHex } from "$lib/layout.js";
  import type { RgbColor } from "$lib/types.js";

  const presets = [
    "#ff4545",
    "#ff8c26",
    "#ffda26",
    "#46e675",
    "#24dcd4",
    "#438aff",
    "#a46aff",
    "#ff65b3",
    "#ff0000",
    "#ff6600",
    "#ffff00",
    "#00ff00",
    "#00ffff",
    "#0000ff",
    "#ff00ff",
    "#ffffff",
  ];

  let { value = $bindable() }: { value: RgbColor } = $props();
  let open = $state(false);
  let hex = $state("");
  const draft = $derived(hexToRgb(hex));
  const color = $derived(draft ?? value);
</script>

<Popover.Root
  bind:open
  onOpenChange={(next) => {
    if (next) hex = rgbToHex(value);
  }}
>
  <Popover.Trigger
    aria-label={m.per_key_color()}
    title={rgbToHex(value)}
    class="grid size-10 place-items-center rounded-full hover:bg-accent data-[state=open]:ring-2 data-[state=open]:ring-primary"
  >
    <span
      class="size-6 rounded-full border border-foreground/20"
      style:background-color={rgbToHex(value)}
    ></span>
  </Popover.Trigger>
  <Popover.Portal>
    <Popover.Content
      aria-label={m.per_key_color()}
      sideOffset={8}
      collisionPadding={12}
      class="z-50 max-h-(--bits-popover-content-available-height) w-[336px] space-y-4 overflow-y-auto rounded-3xl border border-border bg-popover p-5 text-popover-foreground shadow-xl"
    >
      <div class="flex items-center justify-between gap-3">
        <h3 class="text-base font-medium">{m.per_key_color()}</h3>
        <div class="flex items-center gap-2">
          <span
            class="size-7 rounded-full border border-foreground/20"
            style:background-color={rgbToHex(color)}
          ></span>
          <Input
            type="text"
            aria-label="HEX"
            aria-invalid={!draft}
            bind:value={hex}
            spellcheck={false}
            class="h-9 w-24 text-center font-mono uppercase aria-invalid:border-destructive"
          />
        </div>
      </div>
      <div class="grid grid-cols-8 gap-1">
        {#each presets as preset (preset)}
          <button
            type="button"
            aria-label={preset}
            title={preset}
            aria-pressed={draft !== null && rgbToHex(draft) === preset}
            class="grid aspect-square place-items-center rounded-full hover:bg-accent aria-pressed:ring-2 aria-pressed:ring-primary"
            onclick={() => (hex = preset)}
          >
            <span
              class="size-6 rounded-full border border-foreground/15"
              style:background-color={preset}
            ></span>
          </button>
        {/each}
      </div>
      <div class="space-y-1">
        {#each ["r", "g", "b"] as const as channel (channel)}
          <label class="flex items-center gap-3 text-sm font-medium">
            <span class="w-3">{channel.toUpperCase()}</span>
            <input
              type="range"
              min="0"
              max="255"
              value={color[channel]}
              style:background-image={`linear-gradient(to right, ${rgbToHex({ ...color, [channel]: 0 })}, ${rgbToHex({ ...color, [channel]: 255 })})`}
              class="min-w-0 flex-1 appearance-none rounded-full bg-[length:100%_10px] bg-center bg-no-repeat"
              oninput={(e) =>
                (hex = rgbToHex({
                  ...color,
                  [channel]: e.currentTarget.valueAsNumber,
                }))}
            />
            <span class="w-7 text-right text-muted-foreground tabular-nums">
              {color[channel]}
            </span>
          </label>
        {/each}
      </div>
      <div class="flex justify-end gap-2">
        <Button variant="ghost" onclick={() => (open = false)}>
          {m.action_cancel()}
        </Button>
        <Button
          disabled={!draft}
          onclick={() => {
            if (draft) value = draft;
            open = false;
          }}
        >
          {m.per_key_choose_color()}
        </Button>
      </div>
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>

<style>
  input[type="range"]::-webkit-slider-thumb {
    appearance: none;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--card);
    border: 3px solid var(--primary);
    box-shadow: 0 0 0 1px var(--card);
  }
</style>
