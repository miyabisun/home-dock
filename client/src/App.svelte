<script lang="ts">
  import type { Summary } from "./lib/api";
  import type { TabId } from "./lib/dock";
  import Header from "./lib/Header.svelte";
  import { initRouter, router } from "./lib/router.svelte";
  import Detail from "./pages/Detail.svelte";
  import Home from "./pages/Home.svelte";

  let dockTitle = $state("Home Dock");
  let detailTitle = $state("");
  let summary = $state<Summary | null>(null);
  let searchOpen = $state(false);
  let activeTab = $state<TabId>("home");
  let refreshTrigger = $state(0);
  let refreshing = $state(false);

  $effect(() => initRouter());

  let isDetail = $derived(router.index === 1);

  function openMonitor() {
    searchOpen = false;
    activeTab = "monitor";
  }
</script>

<svelte:head>
  <title
    >{isDetail && detailTitle
      ? `${detailTitle} — ${dockTitle}`
      : dockTitle}</title
  >
</svelte:head>

{#if isDetail}
  <Header title={detailTitle || dockTitle} backHref="/" />
{:else}
  <Header
    title={dockTitle}
    {summary}
    {searchOpen}
    {refreshing}
    onsearchtoggle={() => (searchOpen = !searchOpen)}
    onrefresh={() => (refreshTrigger += 1)}
    onstatusclick={openMonitor}
  />
{/if}

<main>
  {#if isDetail}
    <Detail id={router.params.id} ontitle={(t) => (detailTitle = t)} />
  {:else}
    <Home
      ontitle={(t) => (dockTitle = t)}
      onsummary={(s) => (summary = s)}
      bind:searchOpen
      bind:activeTab
      {refreshTrigger}
      onrefreshing={(b) => (refreshing = b)}
    />
  {/if}
</main>
