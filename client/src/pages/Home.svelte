<script lang="ts">
  import {
    fetchDock,
    refreshDock,
    statusBadgeClass,
    statusLabel,
    type DockView,
    type GroupView,
    type ServiceView,
  } from "../lib/api";
  import Icon from "../lib/Icon.svelte";
  import { resolveServiceLink } from "../lib/links";

  let { ontitle }: { ontitle?: (title: string) => void } = $props();

  let viewState = $state<"loading" | "error" | "ready">("loading");
  let dock = $state<DockView | null>(null);
  let error = $state("");
  let query = $state("");
  let refreshing = $state(false);
  let reload = $state(0);
  let hasLoaded = false;

  let host = $derived(
    typeof window !== "undefined" ? window.location.hostname : "",
  );
  let protocol = $derived(
    typeof window !== "undefined" ? window.location.protocol : "http:",
  );

  let filteredGroups = $derived.by<GroupView[]>(() => {
    if (!dock) return [];
    const needle = query.trim().toLowerCase();
    if (!needle) return dock.groups;
    return dock.groups
      .map((group) => ({
        ...group,
        services: group.services.filter(
          (svc) =>
            svc.name.toLowerCase().includes(needle) ||
            svc.note.toLowerCase().includes(needle) ||
            svc.id.toLowerCase().includes(needle) ||
            group.title.toLowerCase().includes(needle),
        ),
      }))
      .filter((group) => group.services.length > 0);
  });

  let totalVisible = $derived(
    filteredGroups.reduce((acc, g) => acc + g.services.length, 0),
  );

  let dataState = $derived(
    viewState === "ready" && (dock?.summary.total ?? 0) === 0
      ? "empty"
      : viewState === "ready"
        ? "success"
        : viewState,
  );

  $effect(() => {
    void reload;
    const controller = new AbortController();
    if (!hasLoaded) viewState = "loading";
    error = "";

    fetchDock(controller.signal)
      .then((data) => {
        if (controller.signal.aborted) return;
        dock = data;
        hasLoaded = true;
        viewState = "ready";
        ontitle?.(data.title);
      })
      .catch((err: unknown) => {
        if (controller.signal.aborted) return;
        error = err instanceof Error ? err.message : "読み込みに失敗しました";
        viewState = "error";
      });

    return () => controller.abort();
  });

  $effect(() => {
    function onVisibility() {
      if (document.visibilityState === "visible") {
        reload += 1;
      }
    }
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") {
        reload += 1;
      }
    }, 15_000);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  });

  async function handleRefresh() {
    if (refreshing) return;
    refreshing = true;
    error = "";
    try {
      const data = await refreshDock();
      dock = data;
      viewState = "ready";
      ontitle?.(data.title);
    } catch (err: unknown) {
      error = err instanceof Error ? err.message : "更新に失敗しました";
      if (!dock) viewState = "error";
    } finally {
      refreshing = false;
    }
  }

  function serviceUrl(svc: ServiceView) {
    return resolveServiceLink(svc.link, host, protocol);
  }
</script>

<div class="content" data-state={dataState}>
  <div class="toolbar">
    <div class="search-field">
      <label class="sr-only" for="service-search">サービス名で検索</label>
      <span class="search-icon" aria-hidden="true">
        <Icon name="search" />
      </span>
      <input
        id="service-search"
        type="search"
        placeholder="サービス名で検索"
        bind:value={query}
      />
    </div>
    <div class="toolbar-meta">
      {#if dock && dock.summary.monitored > 0}
        <span
          class="summary-pill"
          class:has-down={dock.summary.down > 0 || dock.summary.degraded > 0}
        >
          <span class="dot" aria-hidden="true"></span>
          {dock.summary.ok}/{dock.summary.monitored} 稼働
        </span>
      {/if}
      <button
        class="icon-btn"
        type="button"
        aria-label="状態を更新"
        disabled={refreshing}
        onclick={handleRefresh}
      >
        <span class:spinning={refreshing}>
          <Icon name="refresh-cw" />
        </span>
      </button>
    </div>
  </div>

  {#if viewState === "loading"}
    <p class="state" role="status">
      <span class="spinner" aria-hidden="true"></span>読み込み中…
    </p>
  {:else if viewState === "error"}
    <div class="state-wrap" role="alert">
      <p class="state error">取得に失敗しました: {error}</p>
      <button class="btn" type="button" onclick={() => (reload += 1)}>
        再試行
      </button>
    </div>
  {:else if dock && dock.summary.total === 0}
    <p class="state">サービスが登録されていません</p>
  {:else if totalVisible === 0}
    <p class="state">一致するサービスがありません</p>
  {:else}
    {#each filteredGroups as group (group.id)}
      <section class="group" aria-labelledby={`group-${group.id}`}>
        <h2 id={`group-${group.id}`}>{group.title}</h2>
        <ul class="grid">
          {#each group.services as svc (svc.id)}
            {@const resolved = serviceUrl(svc)}
            {@const label = statusLabel(svc.status)}
            <li class="card">
              <div class="card-top">
                <a class="card-open" href={resolved.url}>
                  <span class="svc-icon" aria-hidden="true">
                    <Icon name={svc.icon ?? "server"} />
                  </span>
                  <span class="svc-name">{svc.name}</span>
                </a>
                {#if label}
                  <span
                    class={statusBadgeClass(svc.status)}
                    data-status={svc.status}
                  >
                    <span class="dot" aria-hidden="true"></span>
                    {label}
                  </span>
                {/if}
              </div>

              {#if svc.fields.length > 0}
                <dl class="metrics">
                  {#each svc.fields.slice(0, 4) as field (`${field.label}:${field.value}`)}
                    <div class="metric">
                      <dt>{field.label}</dt>
                      <dd>{field.value}</dd>
                    </div>
                  {/each}
                </dl>
              {:else if svc.error}
                <p class="note err-note">{svc.error}</p>
              {:else if svc.note}
                <p class="note">{svc.note}</p>
              {/if}

              <div class="card-foot">
                <span class="where">{resolved.label}</span>
                <div class="foot-right">
                  {#if svc.latency_ms != null}
                    <span class="latency">{svc.latency_ms}ms</span>
                  {/if}
                  {#if svc.has_data || svc.actions.length > 0}
                    <a
                      class="icon-btn detail-btn"
                      href={`/services/${encodeURIComponent(svc.id)}`}
                      aria-label={`${svc.name} の詳細`}
                    >
                      <Icon name="chevron-right" />
                    </a>
                  {/if}
                </div>
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {/if}
</div>

<style lang="sass">
  .sr-only
    position: absolute
    width: 1px
    height: 1px
    overflow: hidden
    clip: rect(0 0 0 0)
    white-space: nowrap

  .toolbar
    display: flex
    align-items: center
    gap: var(--sp-2)
    margin-bottom: var(--sp-4)
    flex-wrap: wrap

  .search-field
    position: relative
    flex: 1 1 200px
    min-width: 0

    input
      width: 100%
      padding: var(--sp-2) var(--sp-3) var(--sp-2) 36px
      border: 1px solid var(--c-border)
      border-radius: var(--radius-sm)
      background: var(--c-surface)
      color: var(--c-on-surface)
      font-size: var(--fs-md)
      line-height: 1.4

      &:focus
        border-color: var(--c-accent)

  .search-icon
    position: absolute
    left: 10px
    top: 50%
    transform: translateY(-50%)
    color: var(--c-muted)
    pointer-events: none

  .toolbar-meta
    display: flex
    align-items: center
    gap: var(--sp-2)
    margin-left: auto

  .summary-pill
    display: inline-flex
    align-items: center
    gap: 6px
    padding: 4px var(--sp-2)
    border-radius: var(--radius-full)
    background: var(--c-ok-subtle)
    color: var(--c-ok)
    font-size: var(--fs-xs)
    font-weight: 500
    white-space: nowrap

    &.has-down
      background: var(--c-warn-subtle)
      color: var(--c-warn)

  .spinning
    display: inline-flex
    animation: spin 0.8s linear infinite

  .group
    margin-bottom: var(--sp-5)

    &:last-child
      margin-bottom: 0

    h2
      margin: 0 0 var(--sp-2)
      font-size: var(--fs-sm)
      font-weight: 600
      color: var(--c-muted)
      letter-spacing: 0.02em

  .grid
    display: grid
    grid-template-columns: 1fr
    gap: var(--sp-2)
    list-style: none
    margin: 0
    padding: 0

  @media (min-width: 600px)
    .grid
      grid-template-columns: repeat(2, minmax(0, 1fr))

  @media (min-width: 900px)
    .grid
      grid-template-columns: repeat(3, minmax(0, 1fr))

  .card
    display: flex
    flex-direction: column
    gap: var(--sp-2)
    padding: var(--sp-3)
    border: 1px solid var(--c-border)
    border-radius: var(--radius-md)
    background: var(--c-surface-raised)
    min-width: 0

    &:hover
      border-color: var(--c-hover-2)

  .card-top
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-2)
    min-width: 0

  .card-open
    display: flex
    align-items: center
    gap: var(--sp-2)
    min-width: 0
    flex: 1 1 auto
    color: var(--c-on-surface)
    text-decoration: none
    border-radius: var(--radius-sm)

    &:hover .svc-name
      color: var(--c-link)

  .svc-icon
    color: var(--c-muted)
    flex-shrink: 0

  .svc-name
    font-size: var(--fs-md)
    font-weight: 600
    line-height: 1.3
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .note
    margin: 0
    font-size: var(--fs-sm)
    color: var(--c-muted)
    line-height: 1.4
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .err-note
    color: var(--c-danger)

  .metrics
    display: flex
    flex-wrap: wrap
    gap: var(--sp-1) var(--sp-3)
    margin: 0

  .metric
    display: inline-flex
    align-items: baseline
    gap: var(--sp-1)
    font-size: var(--fs-xs)

    dt
      color: var(--c-muted)

    dd
      margin: 0
      color: var(--c-on-surface)
      font-weight: 600
      font-variant-numeric: tabular-nums

  .card-foot
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-2)
    margin-top: auto
    padding-top: var(--sp-1)

  .where
    font-size: var(--fs-xs)
    color: var(--c-muted)
    font-family: ui-monospace, monospace
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap
    min-width: 0

  .foot-right
    display: flex
    align-items: center
    gap: var(--sp-1)
    flex-shrink: 0

  .latency
    font-size: var(--fs-xs)
    color: var(--c-muted)
    font-variant-numeric: tabular-nums

  .detail-btn
    width: 30px
    height: 30px
    color: var(--c-muted)
</style>
