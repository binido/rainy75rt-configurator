<script lang="ts">
  import { Select } from "bits-ui";
  import { Check, ChevronDown } from "@lucide/svelte";
  import { cn } from "$lib/utils.js";

  interface Props {
    label: string;
    value: number;
    options: { value: number; label: string }[];
    onchange: (value: number) => void;
    disabled?: boolean;
    class?: string;
  }

  let {
    label,
    value,
    options,
    onchange,
    disabled,
    class: className,
  }: Props = $props();
  const selected = $derived(options.find((item) => item.value === value));
</script>

<Select.Root
  type="single"
  disabled={disabled || !options.length}
  bind:value={() => String(value), (next) => onchange(Number(next))}
>
  <Select.Trigger
    aria-label={label}
    class={cn(
      "flex h-10 w-full min-w-0 items-center justify-between gap-3 rounded-md border border-input bg-card px-3 text-sm hover:bg-muted focus-visible:outline-ring disabled:opacity-50 data-[state=open]:border-primary data-[state=open]:ring-1 data-[state=open]:ring-primary data-[state=open]:[&>svg]:rotate-180",
      className,
    )}
  >
    <span class="truncate">{selected?.label ?? "—"}</span>
    <ChevronDown
      class="size-4 shrink-0 text-muted-foreground"
      aria-hidden="true"
    />
  </Select.Trigger>
  <Select.Portal>
    <Select.Content
      align="start"
      sideOffset={6}
      collisionPadding={8}
      class="z-50 w-(--bits-select-anchor-width) min-w-44 overflow-hidden rounded-[16px] border border-border bg-popover text-sm text-popover-foreground shadow-lg"
    >
      <Select.Viewport
        class="max-h-[min(20rem,var(--bits-select-content-available-height))] overflow-y-auto overscroll-contain p-1.5"
      >
        {#each options as option (option.value)}
          <Select.Item
            value={String(option.value)}
            label={option.label}
            class="flex min-h-10 cursor-pointer items-center justify-between gap-2 rounded-md px-3 py-2 outline-none select-none data-highlighted:bg-accent data-highlighted:inset-ring-2 data-highlighted:inset-ring-primary/60 data-selected:bg-secondary data-selected:font-medium data-selected:text-secondary-foreground"
          >
            {option.label}
            {#if option.value === value}
              <Check class="size-4 shrink-0 text-primary" aria-hidden="true" />
            {/if}
          </Select.Item>
        {/each}
      </Select.Viewport>
    </Select.Content>
  </Select.Portal>
</Select.Root>
