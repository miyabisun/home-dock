<script lang="ts">
  import type { Summary } from "./api";
  import { hasMonitorAlert } from "./dock";
  import Icon from "./Icon.svelte";
  import ThemeModal from "./ThemeModal.svelte";

  let {
    title = "Home Dock",
    backHref,
    summary = null,
    searchOpen = false,
    refreshing = false,
    onsearchtoggle,
    onrefresh,
    onstatusclick,
  }: {
    title?: string;
    backHref?: string;
    summary?: Summary | null;
    searchOpen?: boolean;
    refreshing?: boolean;
    onsearchtoggle?: () => void;
    onrefresh?: () => void;
    onstatusclick?: () => void;
  } = $props();

  let menuOpen = $state(false);
  let themeOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | undefined>();

  let alert = $derived(summary ? hasMonitorAlert(summary) : false);

  function closeMenu() {
    menuOpen = false;
    menuButton?.focus();
  }

  function openTheme() {
    menuOpen = false;
    themeOpen = true;
  }

  function closeTheme() {
    themeOpen = false;
    menuButton?.focus();
  }

  function onkeydown(event: KeyboardEvent) {
    if (menuOpen && event.key === "Escape") {
      event.preventDefault();
      closeMenu();
    }
  }
</script>

<svelte:window {onkeydown} />

<header>
  <div class="header-left">
    {#if backHref}
      <a class="icon-btn back-btn" href={backHref} aria-label="一覧へ戻る">
        <Icon name="chevron-left" />
      </a>
      <span class="title">{title}</span>
    {:else}
      <a class="title" href="/">{title}</a>
    {/if}
  </div>

  <div class="header-right">
    {#if summary && summary.monitored > 0}
      {#if onstatusclick}
        <button
          class="summary-pill tabular"
          class:has-alert={alert}
          type="button"
          onclick={onstatusclick}
          aria-label={`${summary.ok}/${summary.monitored} 稼働、監視タブを開く`}
        >
          <span class="dot" aria-hidden="true"></span>
          {summary.ok}/{summary.monitored} 稼働
        </button>
      {:else}
        <span class="summary-pill tabular" class:has-alert={alert}>
          <span class="dot" aria-hidden="true"></span>
          {summary.ok}/{summary.monitored} 稼働
        </span>
      {/if}
    {/if}

    {#if onsearchtoggle}
      <button
        class="icon-btn"
        class:active={searchOpen}
        type="button"
        aria-label="サービスを検索"
        aria-pressed={searchOpen}
        onclick={onsearchtoggle}
      >
        <Icon name={searchOpen ? "x" : "search"} />
      </button>
    {/if}

    {#if onrefresh}
      <button
        class="icon-btn"
        type="button"
        aria-label="状態を更新"
        disabled={refreshing}
        onclick={onrefresh}
      >
        <span class:spinning={refreshing}>
          <Icon name="refresh-cw" />
        </span>
      </button>
    {/if}

    <div class="menu-wrapper">
      <button
        class="icon-btn"
        type="button"
        aria-label="メニュー"
        aria-expanded={menuOpen}
        bind:this={menuButton}
        onclick={() => (menuOpen = !menuOpen)}
      >
        <Icon name="menu" />
      </button>
      {#if menuOpen}
        <button
          class="menu-overlay"
          type="button"
          tabindex="-1"
          aria-label="メニューを閉じる"
          onclick={closeMenu}
        ></button>
        <nav class="menu">
          <button class="menu-item" type="button" onclick={openTheme}>
            テーマ設定
          </button>
        </nav>
      {/if}
    </div>
  </div>
</header>

{#if themeOpen}
  <ThemeModal onclose={closeTheme} />
{/if}

<style lang="sass">
  header
    position: sticky
    top: 0
    z-index: 20
    display: flex
    align-items: center
    justify-content: space-between
    gap: var(--sp-2)
    height: var(--header-h)
    padding: 0 var(--sp-2) 0 var(--sp-3)
    background: var(--c-wash-base)
    border-bottom: 1px solid var(--c-border)

  .header-left
    display: flex
    align-items: center
    gap: var(--sp-1)
    min-width: 0

  .header-right
    display: flex
    align-items: center
    gap: 2px
    flex-shrink: 0

  .back-btn
    margin-left: -6px

  .title
    font-size: var(--fs-md)
    font-weight: 600
    color: var(--c-on-surface)
    text-decoration: none
    overflow: hidden
    text-overflow: ellipsis
    white-space: nowrap

  .summary-pill
    display: inline-flex
    align-items: center
    gap: 5px
    padding: 4px var(--sp-2)
    margin-right: 2px
    border: 1px solid transparent
    border-radius: var(--radius-full)
    background: var(--c-ok-subtle)
    color: var(--c-ok)
    font-size: var(--fs-xs)
    font-weight: 600
    line-height: 1.2
    white-space: nowrap
    cursor: pointer

    &:hover
      filter: brightness(1.08)

    &.has-alert
      background: var(--c-warn-subtle)
      color: var(--c-warn)

  .icon-btn.active
    background: var(--c-accent-subtle)
    color: var(--c-accent-text)

  .spinning
    display: inline-flex
    animation: spin 0.8s linear infinite

  .menu-wrapper
    position: relative
    display: flex
    align-items: center
    align-self: stretch

  .menu-overlay
    position: fixed
    inset: 0
    z-index: 29
    padding: 0
    border: none
    background: transparent
    cursor: default

  .menu
    position: absolute
    top: 100%
    right: 0
    z-index: 30
    display: flex
    flex-direction: column
    min-width: 180px
    overflow: hidden
    border: 1px solid var(--c-border)
    border-radius: var(--radius-lg)
    background: var(--c-surface-raised)
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.25)

  .menu-item
    display: block
    width: 100%
    padding: var(--sp-2) var(--sp-3)
    border: none
    background: transparent
    color: var(--c-on-surface)
    font-size: var(--fs-md)
    font-weight: 500
    text-align: left
    cursor: pointer

    &:hover
      background: var(--c-hover-1)
</style>
