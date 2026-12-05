<script lang="ts">
  import {
    fetchServiceData,
    runServiceAction,
    statusBadgeClass,
    statusLabel,
    type ActionResult,
    type ServiceDataView,
  } from "../lib/api";
  import Icon from "../lib/Icon.svelte";
  import { resolveServiceLink } from "../lib/links";
  import ServiceIcon from "../lib/ServiceIcon.svelte";

  let {
    id,
    ontitle,
  }: {
    id: string;
    ontitle?: (title: string) => void;
  } = $props();

  let viewState = $state<"loading" | "error" | "ready">("loading");
  let data = $state<ServiceDataView | null>(null);
  let error = $state("");
  let reload = $state(0);
  let busyAction = $state<string | null>(null);
  let actionFeedback = $state<ActionResult | null>(null);
  let actionError = $state("");

  let host = $derived(
    typeof window !== "undefined" ? window.location.hostname : "",
  );
  let protocol = $derived(
    typeof window !== "undefined" ? window.location.protocol : "http:",
  );

  $effect(() => {
    const currentId = id;
    void reload;
    const controller = new AbortController();
    viewState = "loading";
    error = "";

    fetchServiceData(currentId, controller.signal)
      .then((loaded) => {
        if (controller.signal.aborted) return;
        data = loaded;
        viewState = "ready";
        ontitle?.(loaded.service.name);
      })
      .catch((err: unknown) => {
        if (controller.signal.aborted) return;
        error = err instanceof Error ? err.message : "読み込みに失敗しました";
        viewState = "error";
      });

    return () => controller.abort();
  });

  async function triggerAction(actionId: string) {
    if (busyAction) return;
    busyAction = actionId;
    actionFeedback = null;
    actionError = "";
    try {
      const result = await runServiceAction(id, actionId);
      actionFeedback = result;
      reload += 1;
    } catch (err: unknown) {
      actionError = err instanceof Error ? err.message : "実行に失敗しました";
    } finally {
      busyAction = null;
    }
  }

  function formatJson(value: unknown): string {
    try {
      return JSON.stringify(value, null, 2);
    } catch {
      return String(value);
    }
  }
</script>

<div
  class="content content-narrow"
  data-state={viewState === "ready" ? "success" : viewState}
>
  {#if viewState === "loading"}
    <p class="state" role="status">
      <span class="spinner" aria-hidden="true"></span>読み込み中…
    </p>
  {:else if viewState === "error" || !data}
    <div class="state-wrap" role="alert">
      <p class="state error">取得に失敗しました: {error}</p>
      <a class="btn" href="/">一覧へ戻る</a>
    </div>
  {:else}
    {@const resolved = resolveServiceLink(data.service.link, host, protocol)}
    {@const label = statusLabel(data.service.status)}

    <section class="hero-panel">
      <div class="hero-head">
        <div class="hero-id">
          <ServiceIcon
            icon={data.service.icon}
            iconUrl={data.service.icon_url}
            tone={data.service.tone ?? "slate"}
            size="lg"
          />
          <div class="hero-text">
            <h1>{data.service.name}</h1>
            <div class="meta">
              {#if label}
                <span
                  class={statusBadgeClass(data.service.status)}
                  data-status={data.service.status}
                >
                  <span class="dot" aria-hidden="true"></span>
                  {label}
                </span>
              {/if}
              {#if data.service.badge}
                <span class={`badge badge-${data.service.tone ?? "slate"}`}>
                  {data.service.badge}
                </span>
              {/if}
              {#if data.service.latency_ms != null}
                <span class="caption tabular">{data.service.latency_ms}ms</span>
              {/if}
              <span class="mono">{resolved.label}</span>
            </div>
          </div>
        </div>
        <div class="top-actions">
          <button
            class="icon-btn"
            type="button"
            aria-label="再取得"
            onclick={() => (reload += 1)}
          >
            <Icon name="refresh-cw" />
          </button>
          <a class="btn btn-primary" href={resolved.url}>
            <span>開く</span>
            <Icon name="external-link" />
          </a>
        </div>
      </div>

      {#if data.service.note}
        <p class="desc">{data.service.note}</p>
      {/if}

      {#if data.service.error}
        <p class="banner error" role="alert">{data.service.error}</p>
      {/if}
    </section>

    {#if data.service.actions.length > 0}
      <section class="panel" aria-label="操作">
        <h2>操作</h2>
        <div class="action-row">
          {#each data.service.actions as action (action.id)}
            <button
              class="btn"
              type="button"
              disabled={busyAction !== null}
              onclick={() => triggerAction(action.id)}
            >
              {busyAction === action.id ? "実行中…" : action.label}
            </button>
          {/each}
        </div>
        {#if actionFeedback}
          <p class="banner" class:error={!actionFeedback.ok} role="status">
            {actionFeedback.message}
          </p>
        {/if}
        {#if actionError}
          <p class="banner error" role="alert">{actionError}</p>
        {/if}
      </section>
    {/if}

    {#if data.service.fields.length > 0}
      <section class="panel" aria-label="抽出メトリクス">
        <h2>メトリクス</h2>
        <dl class="kv">
          {#each data.service.fields as field (`${field.label}:${field.value}`)}
            <div class="kv-row">
              <dt>{field.label}</dt>
              <dd class="tabular">{field.value}</dd>
            </div>
          {/each}
        </dl>
      </section>
    {/if}

    {#if data.sources.length > 0}
      <section class="panel" aria-label="取得データ">
        <h2>取得データ</h2>
        {#each data.sources as src (`${src.name}:${src.url}`)}
          <div class="source">
            <div class="source-head">
              <span class="source-name">{src.name}</span>
              <span class="source-meta tabular">
                {#if src.http_status != null}
                  HTTP {src.http_status} ·
                {/if}
                {src.latency_ms}ms
              </span>
            </div>
            {#if src.error}
              <p class="source-err">{src.error}</p>
            {/if}
            {#if src.json !== undefined}
              <pre class="json">{formatJson(src.json)}</pre>
            {:else if src.text}
              <pre class="json">{src.text}</pre>
            {/if}
          </div>
        {/each}
      </section>
    {/if}
  {/if}
</div>

<style lang="sass">
  .hero-panel, .panel
    padding: var(--sp-3)
    border: 1px solid var(--c-border)
    border-radius: var(--radius-md)
    background: var(--c-surface-raised)

  .panel
    margin-top: var(--sp-3)

    h2
      margin: 0 0 var(--sp-2)
      font-size: var(--fs-sm)
      font-weight: 600
      color: var(--c-muted)

  .hero-head
    display: flex
    align-items: flex-start
    justify-content: space-between
    gap: var(--sp-3)
    flex-wrap: wrap

  .hero-id
    display: flex
    align-items: center
    gap: var(--sp-3)
    min-width: 0
    flex: 1 1 200px

  .hero-text
    min-width: 0

    h1
      margin: 0 0 4px
      font-size: var(--fs-xl)
      font-weight: 600
      line-height: 1.3
      overflow: hidden
      text-overflow: ellipsis
      white-space: nowrap

  .meta
    display: flex
    align-items: center
    gap: var(--sp-2)
    flex-wrap: wrap

  .top-actions
    display: flex
    align-items: center
    gap: var(--sp-2)
    flex-shrink: 0

  .caption
    font-size: var(--fs-xs)
    color: var(--c-muted)

  .mono
    font-size: var(--fs-xs)
    color: var(--c-muted)
    font-family: ui-monospace, monospace
    overflow-wrap: anywhere

  .desc
    margin: var(--sp-3) 0 0
    font-size: var(--fs-sm)
    color: var(--c-muted)

  .banner
    margin: var(--sp-2) 0 0
    padding: var(--sp-2) var(--sp-3)
    border-radius: var(--radius-sm)
    background: var(--c-ok-subtle)
    color: var(--c-ok)
    font-size: var(--fs-sm)

    &.error
      background: var(--c-danger-subtle)
      color: var(--c-danger)

  .action-row
    display: flex
    flex-wrap: wrap
    gap: var(--sp-2)

  .kv
    display: grid
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr))
    gap: var(--sp-2)
    margin: 0

  .kv-row
    padding: var(--sp-2)
    border: 1px solid var(--c-border)
    border-radius: var(--radius-sm)
    background: var(--c-surface)

    dt
      font-size: var(--fs-xs)
      color: var(--c-muted)

    dd
      margin: 2px 0 0
      font-size: var(--fs-md)
      font-weight: 600

  .source
    margin-top: var(--sp-3)

    &:first-of-type
      margin-top: 0

  .source-head
    display: flex
    align-items: baseline
    justify-content: space-between
    gap: var(--sp-2)
    margin-bottom: var(--sp-1)

  .source-name
    font-size: var(--fs-sm)
    font-weight: 600

  .source-meta
    font-size: var(--fs-xs)
    color: var(--c-muted)

  .source-err
    margin: 0 0 var(--sp-1)
    font-size: var(--fs-xs)
    color: var(--c-danger)

  .json
    margin: 0
    padding: var(--sp-2) var(--sp-3)
    border: 1px solid var(--c-border)
    border-radius: var(--radius-sm)
    background: var(--c-surface)
    color: var(--c-on-surface)
    font-family: ui-monospace, monospace
    font-size: var(--fs-xs)
    line-height: 1.5
    overflow-x: auto
    max-width: 100%
</style>
