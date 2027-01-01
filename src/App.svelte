<script lang="ts">
  import { m } from "./paraglide/messages.js";
  import { MediaQuery } from "svelte/reactivity";

  const prefersDark = new MediaQuery("prefers-color-scheme: dark");
  $effect(() => {
    document.documentElement.classList.toggle("dark", prefersDark.current);
  });
</script>

<svelte:head>
  <title>{m.app_title()}</title>
</svelte:head>

<main class="grid min-h-screen place-items-center p-6 text-center">
  <h1 class="text-2xl font-semibold tracking-tight">{m.app_title()}</h1>
</main>
