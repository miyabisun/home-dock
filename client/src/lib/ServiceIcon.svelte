<script lang="ts">
  import type { Tone } from "./api";
  import Icon from "./Icon.svelte";

  let {
    icon,
    iconUrl,
    tone = "slate",
    size = "md",
  }: {
    icon?: string;
    iconUrl?: string;
    tone?: Tone;
    size?: "sm" | "md" | "lg";
  } = $props();

  let imgFailed = $state(false);

  $effect(() => {
    void iconUrl;
    imgFailed = false;
  });
</script>

<span class={`svc-badge tone-${tone} size-${size}`} aria-hidden="true">
  {#if iconUrl && !imgFailed}
    <img
      class="svc-img"
      src={iconUrl}
      alt=""
      loading="lazy"
      onerror={() => (imgFailed = true)}
    />
  {:else}
    <Icon name={icon ?? "server"} />
  {/if}
</span>

<style lang="sass">
  .svc-badge
    display: inline-flex
    align-items: center
    justify-content: center
    border-radius: var(--radius-md)
    flex-shrink: 0
    overflow: hidden

  .size-sm
    width: 28px
    height: 28px
    font-size: 14px

  .size-md
    width: 32px
    height: 32px
    font-size: 16px

  .size-lg
    width: 36px
    height: 36px
    font-size: 18px

  .svc-img
    width: 20px
    height: 20px
    object-fit: contain
    display: block

  .tone-teal
    background: var(--c-accent-subtle)
    color: var(--c-accent-text)

  .tone-rose
    background: var(--c-rose-subtle)
    color: var(--c-rose-text)

  .tone-blue
    background: var(--c-blue-subtle)
    color: var(--c-blue-text)

  .tone-amber
    background: var(--c-amber-subtle)
    color: var(--c-amber-text)

  .tone-slate, .tone-default
    background: var(--c-slate-subtle)
    color: var(--c-slate-text)
</style>
