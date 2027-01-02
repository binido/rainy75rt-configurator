<script lang="ts">
  import { cn, type WithElementRef } from "$lib/utils.js";
  import type { HTMLInputAttributes } from "svelte/elements";

  type Props = WithElementRef<
    Omit<HTMLInputAttributes, "type"> & { type?: "text" | "number" }
  >;

  let {
    ref = $bindable(null),
    value = $bindable(),
    type,
    class: className,
    "data-slot": dataSlot = "input",
    ...restProps
  }: Props = $props();
</script>

<input
  bind:this={ref}
  data-slot={dataSlot}
  class={cn(
    "h-10 w-full min-w-0 rounded-md border border-input bg-transparent px-3 text-sm transition-colors placeholder:text-muted-foreground focus:border-ring focus:ring-1 focus:ring-ring focus:outline-none disabled:opacity-50",
    className,
  )}
  {type}
  bind:value
  {...restProps}
/>
