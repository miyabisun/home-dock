<script lang="ts">
  import {
    fetchDock,
    refreshDock,
    runServiceAction,
    statusBadgeClass,
    statusLabel,
    type DockView,
    type GroupView,
    type ServiceView,
    type Summary,
  } from "../lib/api";
  import {
    availableZones,
    groupsForTab,
    hasMonitorAlert,
    hasStructuredLayout,
    homeGroups,
    loadLocalPins,
    loadPinCols,
    loadZoneFilter,
    pinnedServices,
    resolveGroupTab,
    resolveGroupTone,
    resolveServiceTone,
    saveLocalPins,
    savePinCols,
    saveZoneFilter,
    searchDock,
    studioGroups,
    TABS,
    visibleTabs,
    type PinCols,
    type PinnedItem,
    type TabId,
    type ZoneFilter,
  } from "../lib/dock";
  import Icon from "../lib/Icon.svelte";
  import { resolveServiceLink } from "../lib/links";
  import ServiceIcon from "../lib/ServiceIcon.svelte";

  let {
    ontitle,
    onsummary,
    searchOpen = $bindable(false),
    activeTab = $bindable<TabId>("home"),
    refreshTrigger = 0,
    onrefreshing,
  }: {
    ontitle?: (title: string) => void;
    onsummary?: (summary: Summary | null) => void;
    searchOpen?: boolean;
    activeTab?: TabId;
    refreshTrigger?: number;
    onrefreshing?: (busy: boolean) => void;
  } = $props();

  let viewState = $state<"loading" | "error" | "ready">("loading");
  let dock = $state<DockView | null>(null);
  let error = $state("");
  let query = $state("");
  let refreshing = $state(false);
  let reload = $state(0);
  let hasLoaded = false;

  let zoneFilter = $state<ZoneFilter>(loadZoneFilter());
  let localPins = $state<Set<string>>(loadLocalPins());
  let pinCols = $state<PinCols>(loadPinCols());

  let busyAction = $state<string | null>(null);
  let actionFeedback = $state<Record<string, { ok: boolean; message: string }>>(
    {},
  );

  let searchInput = $state<HTMLInputElement | undefined>();
  let lastRefreshTrigger = 0;

  let host = $derived(
    typeof window !== "undefined" ? window.location.hostname : "",
  );
  let protocol = $derived(
    typeof window !== "undefined" ? window.location.protocol : "http:",
  );

  let structured = $derived(
    dock ? hasStructuredLayout(dock, localPins) : false,
  );
  let zones = $derived(dock ? availableZones(dock.groups) : []);
  let hasMultiZones = $derived(zones.length > 1);
  let monitorAlert = $derived(dock ? hasMonitorAlert(dock.summary) : false);

  let isSearching = $derived(query.trim().length > 0);
  let searchResults = $derived(dock ? searchDock(dock, query) : []);
  let homeStudios = $derived(dock ? studioGroups(dock, zoneFilter) : []);
  let homeBundles = $derived(dock ? homeGroups(dock) : []);
  let homePins = $derived(dock ? pinnedServices(dock, localPins) : []);
  let tabs = $derived(dock ? visibleTabs(dock) : TABS);
  let tabGroups = $derived(
    dock ? groupsForTab(dock, activeTab, zoneFilter) : [],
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
        onsummary?.(data.summary);
      })
      .catch((err: unknown) => {
        if (controller.signal.aborted) return;
        error = err instanceof Error ? err.message : "読み込みに失敗しました";
        viewState = "error";
      });

    return () => controller.abort();
  });

  $effect(() => {
    if (dock && !tabs.some((tab) => tab.id === activeTab)) {
      activeTab = "home";
    }
  });

  $effect(() => {
    if (refreshTrigger > lastRefreshTrigger) {
      lastRefreshTrigger = refreshTrigger;
      void handleRefresh();
    }
  });

  $effect(() => {
    if (searchOpen) {
      queueMicrotask(() => searchInput?.focus());
    } else if (query) {
      query = "";
    }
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
    onrefreshing?.(true);
    error = "";
    try {
      const data = await refreshDock();
      dock = data;
      viewState = "ready";
      ontitle?.(data.title);
      onsummary?.(data.summary);
    } catch (err: unknown) {
      error = err instanceof Error ? err.message : "更新に失敗しました";
      if (!dock) viewState = "error";
    } finally {
      refreshing = false;
      onrefreshing?.(false);
    }
  }

  function setZone(next: ZoneFilter) {
    zoneFilter = next;
    saveZoneFilter(next);
  }

  function togglePinCols() {
    pinCols = pinCols === 2 ? 4 : 2;
    savePinCols(pinCols);
  }

  function toggleLocalPin(serviceId: string) {
    const next = new Set(localPins);
    if (next.has(serviceId)) {
      next.delete(serviceId);
    } else {
      next.add(serviceId);
    }
    localPins = next;
    saveLocalPins(next);
  }

  function selectTab(id: TabId) {
    activeTab = id;
    if (searchOpen && !query.trim()) {
      searchOpen = false;
    }
  }

  function handleTabKeydown(event: KeyboardEvent, index: number) {
    let nextIndex: number | null = null;
    if (event.key === "ArrowRight") {
      nextIndex = (index + 1) % tabs.length;
    } else if (event.key === "ArrowLeft") {
      nextIndex = (index - 1 + tabs.length) % tabs.length;
    } else if (event.key === "Home") {
      nextIndex = 0;
    } else if (event.key === "End") {
      nextIndex = tabs.length - 1;
    }
    if (nextIndex !== null) {
      event.preventDefault();
      activeTab = tabs[nextIndex].id;
      const current = event.currentTarget as HTMLElement | null;
      const buttons =
        current?.parentElement?.querySelectorAll<HTMLButtonElement>(
          '[role="tab"]',
        );
      buttons?.[nextIndex]?.focus();
    }
  }

  function handleSearchKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      query = "";
      searchOpen = false;
    }
  }

  async function triggerMonitorAction(serviceId: string, actionId: string) {
    if (busyAction) return;
    const key = `${serviceId}:${actionId}`;
    busyAction = key;
    try {
      const result = await runServiceAction(serviceId, actionId);
      actionFeedback = {
        ...actionFeedback,
        [serviceId]: { ok: result.ok, message: result.message },
      };
      if (dock) {
        dock = {
          ...dock,
          groups: dock.groups.map((g) => ({
            ...g,
            services: g.services.map((s) =>
              s.id === serviceId ? result.service : s,
            ),
          })),
        };
      }
    } catch (err: unknown) {
      actionFeedback = {
        ...actionFeedback,
        [serviceId]: {
          ok: false,
          message: err instanceof Error ? err.message : "実行に失敗しました",
        },
      };
    } finally {
      busyAction = null;
    }
  }

  function serviceUrl(svc: ServiceView) {
    return resolveServiceLink(svc.link, host, protocol);
  }

  function studioSubline(svc: ServiceView): string {
    if (svc.error) return svc.error;
    if (svc.fields.length > 0) {
      const first = svc.fields[0];
      return `${first.label} ${first.value}`;
    }
    return svc.note || statusLabel(svc.status);
  }

  function dotToneClass(status: ServiceView["status"]): string {
    switch (status) {
      case "ok":
        return "dot-ok";
      case "degraded":
        return "dot-warn";
      case "down":
        return "dot-danger";
      default:
        return "dot-muted";
    }
  }
</script>

{#if searchOpen}
  <div class="search-drawer">
    <div class="search-inner">
      <label class="sr-only" for="service-search">サービス名で検索</label>
      <span class="search-icon" aria-hidden="true">
        <Icon name="search" />
      </span>
      <input
        id="service-search"
        type="search"
        placeholder="全タブからサービス名・説明で検索"
        bind:this={searchInput}
        bind:value={query}
        onkeydown={handleSearchKeydown}
      />
      {#if query}
        <button
          class="icon-btn clear-btn"
          type="button"
          aria-label="検索をクリア"
          onclick={() => (query = "")}
        >
          <Icon name="x" />
        </button>
      {/if}
    </div>
  </div>
{/if}

<div class="content" data-state={dataState}>
  {#if viewState === "ready" && structured}
    <nav class="desktop-tabs" aria-label="表示切替">
      <div class="tablist" role="tablist">
        {#each tabs as tab, i (tab.id)}
          <button
            class="desktop-tab"
            class:selected={activeTab === tab.id && !isSearching}
            role="tab"
            type="button"
            tabindex={(activeTab === tab.id && !isSearching) ||
            (isSearching && i === 0)
              ? 0
              : -1}
            aria-selected={activeTab === tab.id && !isSearching}
            onclick={() => selectTab(tab.id)}
            onkeydown={(e) => handleTabKeydown(e, i)}
          >
            <Icon name={tab.icon} />
            <span>{tab.label}</span>
            {#if tab.id === "monitor" && monitorAlert}
              <span class="alert-dot" aria-label="異常あり" data-alert="true"
              ></span>
            {/if}
          </button>
        {/each}
      </div>
    </nav>
  {/if}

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
  {:else if isSearching}
    {#if searchResults.length === 0}
      <p class="state">一致するサービスがありません</p>
    {:else}
      <p class="search-meta tabular">
        検索結果 {searchResults.reduce((n, g) => n + g.services.length, 0)} 件
      </p>
      {#each searchResults as group (group.id)}
        {@render standardGroup(group)}
      {/each}
    {/if}
  {:else if !structured && dock}
    {#each dock.groups as group (group.id)}
      {@render standardGroup(group)}
    {/each}
  {:else if activeTab === "home"}
    {#if homeStudios.length > 0 || hasMultiZones}
      <section class="home-section" aria-labelledby="heading-studios">
        <div class="section-head">
          <h2 id="heading-studios">制作スタジオ</h2>
          {#if hasMultiZones}
            <div class="zone-toggle" role="group" aria-label="区画フィルタ">
              <button
                type="button"
                class="seg-btn"
                class:active={zoneFilter === "all"}
                aria-pressed={zoneFilter === "all"}
                onclick={() => setZone("all")}
              >
                すべて
              </button>
              <button
                type="button"
                class="seg-btn seg-main"
                class:active={zoneFilter === "main"}
                aria-pressed={zoneFilter === "main"}
                onclick={() => setZone("main")}
              >
                通常
              </button>
              <button
                type="button"
                class="seg-btn seg-alt"
                class:active={zoneFilter === "alt"}
                aria-pressed={zoneFilter === "alt"}
                onclick={() => setZone("alt")}
              >
                別区画
              </button>
            </div>
          {/if}
        </div>

        <div class="studio-stack">
          {#each homeStudios as group (group.id)}
            {@const gTone = resolveGroupTone(group)}
            <div
              class={`studio-box tone-${gTone}`}
              data-zone={group.zone ?? "shared"}
            >
              <div class="studio-head">
                <span class="studio-title">{group.title}</span>
                {#if group.badge}
                  <span class={`badge badge-${gTone}`}>{group.badge}</span>
                {/if}
              </div>
              <ul class="studio-grid">
                {#each group.services as svc (svc.id)}
                  {@const resolved = serviceUrl(svc)}
                  {@const sTone = resolveServiceTone(svc, group)}
                  <li class="studio-tile">
                    <a class="studio-link" href={resolved.url}>
                      <ServiceIcon
                        icon={svc.icon}
                        iconUrl={svc.icon_url}
                        tone={sTone}
                        size="md"
                      />
                      <span class="studio-name">{svc.name}</span>
                      <span
                        class="studio-sub tabular"
                        class:is-err={Boolean(svc.error)}
                        class:is-active={svc.fields.length > 0 &&
                          svc.fields[0].value !== "0"}
                      >
                        {studioSubline(svc)}
                      </span>
                    </a>
                  </li>
                {/each}
              </ul>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    {#each homeBundles as group, idx (group.id)}
      <section class="home-section" aria-labelledby={`home-group-${group.id}`}>
        <div class="section-head">
          <h2 id={`home-group-${group.id}`}>{group.title}</h2>
          <div class="section-meta">
            <span class="count-label tabular">{group.services.length} 件</span>
            {#if idx === 0}
              <button
                class="cols-btn"
                type="button"
                aria-label={pinCols === 2 ? "4列表示に切替" : "2列表示に切替"}
                onclick={togglePinCols}
              >
                <Icon name="grid" />
                <span class="tabular">{pinCols}列</span>
              </button>
            {/if}
          </div>
        </div>

        {@render pinTileGrid(
          group.services.map((service) => ({ service, group })),
        )}
      </section>
    {/each}

    {#if homePins.length > 0}
      <section class="home-section" aria-labelledby="heading-pins">
        <div class="section-head">
          <h2 id="heading-pins">よく使うアプリ</h2>
          <div class="section-meta">
            <span class="count-label tabular">{homePins.length} 件</span>
            {#if homeBundles.length === 0}
              <button
                class="cols-btn"
                type="button"
                aria-label={pinCols === 2 ? "4列表示に切替" : "2列表示に切替"}
                onclick={togglePinCols}
              >
                <Icon name="grid" />
                <span class="tabular">{pinCols}列</span>
              </button>
            {/if}
          </div>
        </div>

        {@render pinTileGrid(homePins)}
      </section>
    {/if}

    {#if homeStudios.length === 0 && !hasMultiZones && homeBundles.length === 0 && homePins.length === 0}
      <p class="state">ピン留めされたアプリがありません</p>
    {/if}
  {:else if activeTab === "studio"}
    {#if hasMultiZones}
      <div class="tab-bar-head">
        <div class="zone-toggle" role="group" aria-label="区画フィルタ">
          <button
            type="button"
            class="seg-btn"
            class:active={zoneFilter === "all"}
            aria-pressed={zoneFilter === "all"}
            onclick={() => setZone("all")}
          >
            すべて
          </button>
          <button
            type="button"
            class="seg-btn seg-main"
            class:active={zoneFilter === "main"}
            aria-pressed={zoneFilter === "main"}
            onclick={() => setZone("main")}
          >
            通常
          </button>
          <button
            type="button"
            class="seg-btn seg-alt"
            class:active={zoneFilter === "alt"}
            aria-pressed={zoneFilter === "alt"}
            onclick={() => setZone("alt")}
          >
            別区画
          </button>
        </div>
      </div>
    {/if}
    {#if tabGroups.length === 0}
      <p class="state">表示できる制作スタジオがありません</p>
    {:else}
      {#each tabGroups as group (group.id)}
        {@render standardGroup(group)}
      {/each}
    {/if}
  {:else if activeTab === "dev"}
    {#if tabGroups.length === 0}
      <p class="state">開発サービスがありません</p>
    {:else}
      {#each tabGroups as group (group.id)}
        {@render standardGroup(group, true)}
      {/each}
    {/if}
  {:else if activeTab === "life"}
    {#if tabGroups.length === 0}
      <p class="state">暮らしアプリがありません</p>
    {:else}
      {#each tabGroups as group (group.id)}
        {@render standardGroup(group, resolveGroupTab(group) !== "home")}
      {/each}
    {/if}
  {:else if activeTab === "monitor"}
    {#if tabGroups.length === 0}
      <p class="state">監視対象のサービスがありません</p>
    {:else}
      {#each tabGroups as group (group.id)}
        <section class="group" aria-labelledby={`group-${group.id}`}>
          <div class="group-head">
            <h2 id={`group-${group.id}`}>{group.title}</h2>
          </div>
          <ul class="monitor-list">
            {#each group.services as svc (svc.id)}
              {@const resolved = serviceUrl(svc)}
              {@const label = statusLabel(svc.status)}
              {@const feedback = actionFeedback[svc.id]}
              <li class="card monitor-card">
                <div class="card-top">
                  <a class="card-open" href={resolved.url}>
                    <ServiceIcon
                      icon={svc.icon}
                      iconUrl={svc.icon_url}
                      tone={resolveServiceTone(svc, group)}
                      size="sm"
                    />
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
                        <dd class="tabular">{field.value}</dd>
                      </div>
                    {/each}
                  </dl>
                {:else if svc.error}
                  <p class="note err-note">{svc.error}</p>
                {:else if svc.note}
                  <p class="note">{svc.note}</p>
                {/if}

                <div class="card-foot">
                  <div class="foot-left">
                    <span class="where">{resolved.label}</span>
                    {#if svc.latency_ms != null}
                      <span class="latency tabular">· {svc.latency_ms}ms</span>
                    {/if}
                  </div>
                  <div class="foot-right">
                    {#each svc.actions as action (action.id)}
                      {@const key = `${svc.id}:${action.id}`}
                      <button
                        class="btn btn-sm"
                        type="button"
                        disabled={busyAction !== null}
                        onclick={() => triggerMonitorAction(svc.id, action.id)}
                      >
                        {busyAction === key ? "実行中…" : action.label}
                      </button>
                    {/each}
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

                {#if feedback}
                  <p
                    class="inline-feedback"
                    class:is-err={!feedback.ok}
                    role="status"
                  >
                    {feedback.message}
                  </p>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    {/if}
  {/if}
</div>

{#if viewState === "ready" && structured}
  <nav class="bottom-nav" aria-label="メインナビゲーション">
    <div class="bottom-tablist" role="tablist">
      {#each tabs as tab, i (tab.id)}
        <button
          class="bottom-tab"
          class:selected={activeTab === tab.id && !isSearching}
          role="tab"
          type="button"
          tabindex={(activeTab === tab.id && !isSearching) ||
          (isSearching && i === 0)
            ? 0
            : -1}
          aria-selected={activeTab === tab.id && !isSearching}
          onclick={() => selectTab(tab.id)}
          onkeydown={(e) => handleTabKeydown(e, i)}
        >
          <span class="bottom-icon">
            <Icon name={tab.icon} />
            {#if tab.id === "monitor" && monitorAlert}
              <span class="alert-dot" aria-label="異常あり"></span>
            {/if}
          </span>
          <span class="bottom-label">{tab.label}</span>
        </button>
      {/each}
    </div>
  </nav>
{/if}

{#snippet pinTileGrid(items: PinnedItem[])}
  <ul class="pin-grid" class:cols-4={pinCols === 4}>
    {#each items as item (item.service.id)}
      {@const svc = item.service}
      {@const resolved = serviceUrl(svc)}
      {@const sTone = resolveServiceTone(svc, item.group)}
      <li class="pin-tile">
        <a class="pin-link" href={resolved.url}>
          <ServiceIcon
            icon={svc.icon}
            iconUrl={svc.icon_url}
            tone={sTone}
            size={pinCols === 4 ? "md" : "sm"}
          />
          <span class="pin-text">
            <span class="pin-name">{svc.name}</span>
            {#if pinCols === 2 && svc.note}
              <span class="pin-note">{svc.note}</span>
            {/if}
          </span>
          {#if svc.status !== "unmonitored"}
            <span
              class={`status-dot ${dotToneClass(svc.status)}`}
              aria-label={statusLabel(svc.status)}
              title={statusLabel(svc.status)}
            ></span>
          {/if}
        </a>
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet standardGroup(group: GroupView, allowPinToggle = false)}
  {@const gTone = resolveGroupTone(group)}
  <section
    class={`group group-tone-${gTone}`}
    aria-labelledby={`group-${group.id}`}
  >
    <div class="group-head">
      <h2 id={`group-${group.id}`}>{group.title}</h2>
      {#if group.badge}
        <span class={`badge badge-${gTone}`}>{group.badge}</span>
      {/if}
    </div>
    <ul class="grid">
      {#each group.services as svc (svc.id)}
        {@const resolved = serviceUrl(svc)}
        {@const label = statusLabel(svc.status)}
        {@const isLocalPin = localPins.has(svc.id)}
        <li class={`card card-tone-${resolveServiceTone(svc, group)}`}>
          <div class="card-top">
            <a class="card-open" href={resolved.url}>
              <ServiceIcon
                icon={svc.icon}
                iconUrl={svc.icon_url}
                tone={resolveServiceTone(svc, group)}
                size="sm"
              />
              <span class="svc-name">{svc.name}</span>
            </a>
            {#if svc.badge}
              <span class={`badge badge-${resolveServiceTone(svc, group)}`}>
                {svc.badge}
              </span>
            {/if}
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
                  <dd class="tabular">{field.value}</dd>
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
                <span class="latency tabular">{svc.latency_ms}ms</span>
              {/if}
              {#if allowPinToggle && !svc.pinned}
                <button
                  class="icon-btn pin-btn"
                  class:pinned={isLocalPin}
                  type="button"
                  aria-label={isLocalPin
                    ? `${svc.name} のピン留めを解除`
                    : `${svc.name} をホームにピン留め`}
                  aria-pressed={isLocalPin}
                  onclick={() => toggleLocalPin(svc.id)}
                >
                  <Icon name={isLocalPin ? "star-filled" : "star"} />
                </button>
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
{/snippet}

<style lang="sass">
  .search-drawer
    position: sticky
    top: var(--header-h)
    z-index: 15
    background: var(--c-wash-base)
    border-bottom: 1px solid var(--c-border)
    padding: var(--sp-2) var(--sp-3)

  .search-inner
    position: relative
    max-width: 960px
    margin: 0 auto

    input
      width: 100%
      height: 38px
      padding: var(--sp-1) 36px var(--sp-1) 36px
      border: 1px solid var(--c-border)
      border-radius: var(--radius-sm)
      background: var(--c-surface)
      color: var(--c-on-surface)
      font-size: var(--fs-md)

      &:focus
        border-color: var(--c-accent)

  .search-icon
    position: absolute
    left: 10px
    top: 50%
    transform: translateY(-50%)
    color: var(--c-muted)
    pointer-events: none

  .clear-btn
    position: absolute
    right: 2px
    top: 50%
    transform: translateY(-50%)
    width: 32px
    height: 32px

  .search-meta
    margin: 0 0 var(--sp-3)
    font-size: var(--fs-xs)
    color: var(--c-muted)

  .desktop-tabs
    display: none
    margin-bottom: var(--sp-4)
    border-bottom: 1px solid var(--c-border)

  @media (min-width: 768px)
    .desktop-tabs
      display: block

  .tablist
    display: flex
    gap: var(--sp-1)

  .desktop-tab
    position: relative
    display: inline-flex
    align-items: center
    gap: 6px
    padding: 8px 14px
    border: none
    border-bottom: 2px solid transparent
    background: transparent
    color: var(--c-muted)
    font-size: var(--fs-sm)
    font-weight: 500
    white-space: nowrap
    cursor: pointer

    &:hover
      color: var(--c-on-surface)
      background: var(--c-hover-1)

    &.selected
      color: var(--c-accent-text)
      border-bottom-color: var(--c-accent)
      font-weight: 600

  .alert-dot
    width: 7px
    height: 7px
    border-radius: var(--radius-full)
    background: var(--c-warn)
    flex-shrink: 0

  .home-section
    margin-bottom: var(--sp-4)

    &:last-child
      margin-bottom: 0

  .section-head, .group-head
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-2)
    margin-bottom: var(--sp-2)

    h2
      margin: 0
      font-size: var(--fs-xs)
      font-weight: 600
      color: var(--c-muted)
      letter-spacing: 0.03em

  .section-meta
    display: flex
    align-items: center
    gap: var(--sp-2)

  .count-label
    font-size: var(--fs-xs)
    color: var(--c-muted)

  .cols-btn
    display: inline-flex
    align-items: center
    gap: 4px
    padding: 3px 8px
    border: 1px solid var(--c-border)
    border-radius: var(--radius-sm)
    background: var(--c-surface-raised)
    color: var(--c-muted)
    font-size: var(--fs-xs)
    cursor: pointer

    &:hover
      color: var(--c-on-surface)
      background: var(--c-hover-1)

  @media (min-width: 768px)
    .cols-btn
      display: none

  .zone-toggle
    display: inline-flex
    border: 1px solid var(--c-border)
    border-radius: var(--radius-sm)
    background: var(--c-wash-base)
    overflow: hidden

  .seg-btn
    padding: 3px 9px
    border: none
    background: transparent
    color: var(--c-muted)
    font-size: var(--fs-xs)
    font-weight: 500
    cursor: pointer

    &.active
      background: var(--c-surface-raised)
      color: var(--c-on-surface)
      font-weight: 600

    &.seg-main.active
      background: var(--c-accent-subtle)
      color: var(--c-accent-text)

    &.seg-alt.active
      background: var(--c-rose-subtle)
      color: var(--c-rose-text)

  .tab-bar-head
    display: flex
    justify-content: flex-end
    margin-bottom: var(--sp-3)

  .studio-stack
    display: grid
    grid-template-columns: 1fr
    gap: var(--sp-2)

  @media (min-width: 768px)
    .studio-stack
      grid-template-columns: repeat(auto-fit, minmax(320px, 1fr))
      gap: var(--sp-3)

  .studio-box
    padding: 8px 10px 10px
    border: 1px solid var(--c-border)
    border-left-width: 3px
    border-radius: var(--radius-md)
    background: var(--c-surface-raised)

    &.tone-teal
      border-color: var(--c-accent-border)
      border-left-color: var(--c-accent)

    &.tone-rose
      border-color: var(--c-rose-border)
      border-left-color: var(--c-rose)

  .studio-head
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-2)
    margin-bottom: 8px

  .studio-title
    font-size: var(--fs-xs)
    font-weight: 600
    color: var(--c-on-surface)

  .studio-grid
    display: grid
    grid-template-columns: repeat(3, minmax(0, 1fr))
    gap: 6px
    list-style: none
    margin: 0
    padding: 0

  .studio-tile
    min-width: 0

  .studio-link
    display: flex
    flex-direction: column
    align-items: center
    gap: 3px
    padding: 7px 4px
    border: 1px solid var(--c-border)
    border-radius: var(--radius-md)
    background: var(--c-surface)
    color: var(--c-on-surface)
    text-decoration: none
    text-align: center
    min-width: 0

    &:hover
      background: var(--c-hover-1)

  .studio-name
    font-size: var(--fs-xs)
    font-weight: 600
    line-height: 1.2
    max-width: 100%
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .studio-sub
    font-size: 11px
    line-height: 1.2
    color: var(--c-muted)
    max-width: 100%
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

    &.is-active
      color: var(--c-accent-text)
      font-weight: 600

    &.is-err
      color: var(--c-danger)

  .pin-grid
    display: grid
    grid-template-columns: repeat(2, minmax(0, 1fr))
    gap: var(--sp-2)
    list-style: none
    margin: 0
    padding: 0

    &.cols-4
      grid-template-columns: repeat(4, minmax(0, 1fr))
      gap: 6px

      .pin-link
        flex-direction: column
        justify-content: center
        text-align: center
        padding: 8px 4px
        gap: 4px

      .pin-text
        width: 100%

      .pin-name
        font-size: 11px

      .status-dot
        position: absolute
        top: 6px
        right: 6px

  @media (min-width: 768px)
    .pin-grid
      grid-template-columns: repeat(4, minmax(0, 1fr))

  .pin-tile
    min-width: 0

  .pin-link
    position: relative
    display: flex
    align-items: center
    gap: var(--sp-2)
    min-height: 48px
    padding: 8px 10px
    border: 1px solid var(--c-border)
    border-radius: var(--radius-md)
    background: var(--c-surface-raised)
    color: var(--c-on-surface)
    text-decoration: none
    min-width: 0

    &:hover
      background: var(--c-hover-1)

  .pin-text
    display: flex
    flex-direction: column
    min-width: 0
    flex: 1 1 auto

  .pin-name
    font-size: var(--fs-sm)
    font-weight: 600
    line-height: 1.25
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .pin-note
    font-size: 11px
    color: var(--c-muted)
    line-height: 1.25
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .status-dot
    width: 7px
    height: 7px
    border-radius: var(--radius-full)
    flex-shrink: 0

  .dot-ok
    background: var(--c-ok)

  .dot-warn
    background: var(--c-warn)

  .dot-danger
    background: var(--c-danger)

  .dot-muted
    background: var(--c-muted)

  .group
    margin-bottom: var(--sp-5)

    &:last-child
      margin-bottom: 0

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

  .monitor-list
    display: grid
    grid-template-columns: 1fr
    gap: var(--sp-2)
    list-style: none
    margin: 0
    padding: 0

  @media (min-width: 768px)
    .monitor-list
      grid-template-columns: repeat(2, minmax(0, 1fr))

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

  .card-tone-rose
    border-left: 3px solid var(--c-rose)

  .card-tone-teal
    border-left: 3px solid var(--c-accent)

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

  .card-foot
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-2)
    margin-top: auto
    padding-top: var(--sp-1)

  .foot-left
    display: flex
    align-items: center
    gap: 4px
    min-width: 0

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
    white-space: nowrap

  .detail-btn, .pin-btn
    width: 30px
    height: 30px
    color: var(--c-muted)

  .pin-btn.pinned
    color: var(--c-amber-text)

  .inline-feedback
    margin: 0
    padding: 4px 8px
    border-radius: var(--radius-sm)
    background: var(--c-ok-subtle)
    color: var(--c-ok)
    font-size: var(--fs-xs)

    &.is-err
      background: var(--c-danger-subtle)
      color: var(--c-danger)

  .bottom-nav
    position: fixed
    bottom: 0
    left: 0
    right: 0
    z-index: 20
    height: var(--bottom-nav-h)
    background: var(--c-wash-base)
    border-top: 1px solid var(--c-border)

  @media (min-width: 768px)
    .bottom-nav
      display: none

  .bottom-tablist
    display: grid
    grid-auto-flow: column
    grid-auto-columns: minmax(0, 1fr)
    height: 100%

  .bottom-tab
    display: flex
    flex-direction: column
    align-items: center
    justify-content: center
    gap: 2px
    min-height: 48px
    padding: 4px 2px
    border: none
    background: transparent
    color: var(--c-muted)
    font-size: 11px
    font-weight: 500
    cursor: pointer

    &.selected
      background: var(--c-accent-subtle)
      color: var(--c-accent-text)
      font-weight: 600

  .bottom-icon
    position: relative
    display: inline-flex
    font-size: 16px

    .alert-dot
      position: absolute
      top: -2px
      right: -5px

  .bottom-label
    line-height: 1.1
    max-width: 100%
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap
</style>
