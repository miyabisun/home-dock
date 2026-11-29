<script lang="ts">
  import Header from "./lib/Header.svelte";
  import { initRouter, router } from "./lib/router.svelte";
  import Detail from "./pages/Detail.svelte";
  import Home from "./pages/Home.svelte";

  let dockTitle = $state("Home Dock");

  $effect(() => initRouter());
</script>

<svelte:head>
  <title>{dockTitle}</title>
</svelte:head>

<Header title={dockTitle} />

<main>
  {#if router.index === 1}
    <Detail id={router.params.id} />
  {:else}
    <Home ontitle={(t) => (dockTitle = t)} />
  {/if}
</main>
