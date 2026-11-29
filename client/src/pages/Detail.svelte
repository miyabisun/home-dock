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

  let { id }: { id: string } = $props();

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

{#if data}
  <div class="sub-header">
    <span class="sub-title">{data.service.name}</span>
  </div>
{/if}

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

    <div class="top-row">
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
        {#if data.service.latency_ms != null}
          <span class="caption">{data.service.latency_ms}ms</span>
        {/if}
        <span class="mono">{resolved.label}</span>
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

    {#if data.service.actions.length > 0}
      <section class="panel" aria-label="操作">
        <h3>操作</h3>
        <div class="action-row">
          {#each data.service.actions as action (action.id)}
            <button
              class="btn"
              type="button"
              disabled={busyAction !== null}
              onclick={() => triggerAction(action.id)}
            >
              {action.label}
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
        <h3>メトリクス</h3>
        <dl class="kv">
          {#each data.service.fields as field (`${field.label}:${field.value}`)}
            <div class="kv-row">
              <dt>{field.label}</dt>
              <dd>{field.value}</dd>
            </div>
          {/each}
        </dl>
      </section>
    {/if}

    {#if data.sources.length > 0}
      <section class="panel" aria-label="取得データ">
        <h3>取得データ</h3>
        {#each data.sources as src (`${src.name}:${src.url}`)}
          <div class="source">
            <div class="source-head">
              <span class="source-name">{src.name}</span>
              <span class="source-meta">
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
  .sub-header
    position: sticky
    top: var(--header-h)
    z-index: 9
    display: flex
    align-items: center
    height: var(--subheader-h)
    padding: 0 var(--sp-3)
    background: var(--c-wash-raised)
    border-bottom: 1px solid var(--c-border)

  .sub-title
    font-size: var(--fs-md)
    font-weight: 600
    color: var(--c-on-surface)
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .top-row
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-3)
    flex-wrap: wrap
    margin-bottom: var(--sp-3)

  .meta
    display: flex
    align-items: center
    gap: var(--sp-2)
    flex-wrap: wrap

  .top-actions
    display: flex
    align-items: center
    gap: var(--sp-2)

  .caption
    font-size: var(--fs-xs)
    color: var(--c-muted)
    font-variant-numeric: tabular-nums

  .mono
    font-size: var(--fs-xs)
    color: var(--c-muted)
    font-family: ui-monospace, monospace

  .desc
    margin: 0 0 var(--sp-4)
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

  .panel
    margin-top: var(--sp-4)
    padding: var(--sp-3)
    border: 1px solid var(--c-border)
    border-radius: var(--radius-md)
    background: var(--c-surface-raised)

    h3
      margin: 0 0 var(--sp-2)
      font-size: var(--fs-sm)
      font-weight: 600
      color: var(--c-muted)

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
      font-variant-numeric: tabular-nums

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
    font-variant-numeric: tabular-nums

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
