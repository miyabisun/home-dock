---
version: alpha
name: Sumi / home-dock
description: Home DockのSumi / Kinariデザイン規則。
colors:
  primary: "#0f6e68"
  accent: "#0f6e68"
  accent-subtle: "rgba(15, 110, 104, 0.12)"
  surface: "#faf6ef"
  surface-raised: "#fffdf8"
  on-surface: "#3a2f28"
  muted: "#6f6257"
  border: "#e3d9c9"
  scrim: "rgba(58, 47, 40, 0.4)"
  link: "#14506e"
  danger: "#9c2b1d"
  danger-subtle: "#f9e9e4"
  ok: "#1d6f32"
  ok-subtle: "#e6f3ea"
  warn: "#8a5a00"
  warn-subtle: "#f8efda"
  wash-base: "#f6efe0"
  wash-raised: "#faf4ea"
  hover-1: "rgba(15, 110, 104, 0.10)"
  hover-2: "rgba(15, 110, 104, 0.16)"
typography:
  title:
    fontFamily: system-ui
    fontSize: 17px
    fontWeight: 600
    lineHeight: 1.3
  body:
    fontFamily: system-ui
    fontSize: 16px
    fontWeight: 400
    lineHeight: 1.6
  body-sm:
    fontFamily: system-ui
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: system-ui
    fontSize: 15px
    fontWeight: 500
    lineHeight: 1.2
  caption:
    fontFamily: system-ui
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
rounded:
  sm: 6px
  md: 8px
  lg: 12px
  full: 9999px
spacing:
  sp-1: 4px
  sp-2: 8px
  sp-3: 12px
  sp-4: 16px
  sp-5: 24px
components:
  app-header:
    backgroundColor: "{colors.wash-base}"
    textColor: "{colors.on-surface}"
    height: 48px
  sub-header:
    backgroundColor: "{colors.wash-raised}"
    textColor: "{colors.on-surface}"
    height: 40px
  hairline:
    backgroundColor: "{colors.border}"
    height: 1px
  card:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.on-surface}"
    rounded: "{rounded.md}"
    padding: 12px
  button:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.on-surface}"
    typography: "{typography.label}"
    rounded: "{rounded.sm}"
    padding: 8px
  button-hover:
    backgroundColor: "{colors.hover-1}"
  button-pressed:
    backgroundColor: "{colors.hover-2}"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.surface-raised}"
    typography: "{typography.label}"
    rounded: "{rounded.sm}"
    padding: 8px
  icon-button:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.on-surface}"
    rounded: "{rounded.sm}"
    size: 36px
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.on-surface}"
    typography: "{typography.body}"
    rounded: "{rounded.sm}"
    padding: 8px
  modal:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.on-surface}"
    rounded: "{rounded.lg}"
    padding: 16px
  modal-scrim:
    backgroundColor: "{colors.scrim}"
  radio-selected:
    backgroundColor: "{colors.accent-subtle}"
    rounded: "{rounded.sm}"
  link:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.link}"
  error-banner:
    backgroundColor: "{colors.danger-subtle}"
    textColor: "{colors.danger}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 8px
  spinner:
    textColor: "{colors.accent}"
    size: 18px
  badge:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.muted}"
    typography: "{typography.caption}"
    rounded: "{rounded.full}"
    padding: 4px
  badge-ok:
    backgroundColor: "{colors.ok-subtle}"
    textColor: "{colors.ok}"
    typography: "{typography.caption}"
    rounded: "{rounded.full}"
    padding: 4px
  badge-warn:
    backgroundColor: "{colors.warn-subtle}"
    textColor: "{colors.warn}"
    typography: "{typography.caption}"
    rounded: "{rounded.full}"
    padding: 4px
  badge-danger:
    backgroundColor: "{colors.danger-subtle}"
    textColor: "{colors.danger}"
    typography: "{typography.caption}"
    rounded: "{rounded.full}"
    padding: 4px
---

# home-dock

## Overview

自宅の複数ホストに分散したマイクロサービス群を 1 画面から開き、稼働状態とライブデータを閲覧するポータル。
主役はサービス一覧と稼働状態であり、説明文や補助帯で初期表示を圧迫しない。

## Colors

暗色は Sumi、明色は Kinari とし、Sumi を既定とする。色は `client/src/global.sass` の CSS 変数で管理する。
frontmatter は Kinari の値を持つ。

| 役割 | Kinari | Sumi |
|---|---|---|
| surface | #faf6ef | #191919 |
| surface-raised | #fffdf8 | #232323 |
| on-surface | #3a2f28 | #e6e6e6 |
| muted | #6f6257 | #9a9a9a |
| border | #e3d9c9 | #333333 |
| accent / primary | #0f6e68 | #38b2ac |
| accent-subtle | rgba(15,110,104,.12) | rgba(56,178,172,.16) |
| link | #14506e | #7fdbff |
| danger | #9c2b1d | #ff6b6b |
| danger-subtle | #f9e9e4 | #3a1a1a |
| ok | #1d6f32 | #5ec269 |
| ok-subtle | #e6f3ea | #1a3322 |
| warn | #8a5a00 | #e0a800 |
| warn-subtle | #f8efda | #332912 |
| scrim | rgba(58,47,40,.4) | rgba(0,0,0,.6) |
| wash-base | #f6efe0 | #232323 |
| wash-raised | #faf4ea | #191919 |
| hover-1 | rgba(15,110,104,.10) | #333333 |
| hover-2 | rgba(15,110,104,.16) | #3d3d3d |

- 状態色（ok / warn / danger）はデータ表示専用とし、色だけでなく短い状態名と属性で区別する。
- アクセントは主操作・フォーカス・小さな選択表示・スピナーに限定し、通常カードや補助情報は無彩色を保つ。
- テーマ設定は `home-dock:theme` に保存し、初回描画前に適用する。自動では属性と保存キーを削除して OS 設定に従う。

## Typography

書体は `system-ui` とし、Web フォントは読み込まない。frontmatter の 5 役割（title / body / body-sm / label / caption）だけを使う。
生 JSON などのデータ閲覧には等幅書体（`ui-monospace, monospace`）を使う。

## Layout

- app-header は全幅・高さ 48px・sticky とし、左にホームリンク、右に 36px のメニューボタンだけを置く。
- 詳細画面の sub-header は高さ 40px で対象サービス名のみを 1 行で示す。
- ページ全体の縦スクロールを使い、一覧を内側スクロール領域へ閉じ込めない。
- 一覧列は中央配置・最大幅 960px、詳細列は最大幅 760px とする。幅 320px 以上でページ全体の横はみ出しを 0px に保つ。
- サービスカードは 1〜3 列のレスポンシブグリッドで配置し、狭い画面では 1 列にする。

## Elevation & Depth

階層は面の濃淡と 1px 境界で示し、影はドロップダウンメニューとモーダル（`0 8px 32px rgba(0,0,0,.25)`）に限定する。
フォーカスは共通の `:focus-visible` で 2px の accent 輪郭と 2px 間隔を表示する。

## Shapes

小部品は 6px、カードは 8px、メニューとモーダルは 12px、状態バッジは 9999px の角丸を使う。円形ボタンは作らない。

## Components

- **アイコン**: `client/src/lib/Icon.svelte` の 24×24 SVG（2px 線・currentColor）を唯一の辞書とし、絵文字をアイコンにしない。
- **カード**: 対象名・状態バッジ・主要メトリクス（または 1 行概要）・接続先・詳細遷移のアイコンボタンを収める。同じ情報を繰り返さない。
- **詳細画面**: サービスを開く主操作・状態・メトリクス表・定義済み操作・生データ閲覧を縦に並べる。生データの長文ブロックは横スクロールをブロック内に収める。
- **メニューとモーダル**: ドロップダウンは scrim なし、テーマ設定モーダルは中央配置で選択即時反映・閉じずに確認できる。Esc と外側クリックで閉じ、メニューボタンへフォーカスを戻す。
- 動きは 150ms 以下の変化とスピナーに限り、`prefers-reduced-motion: reduce` で停止する。

## Verification

- `designmd lint DESIGN.md`、Prettier、`svelte-check`、Vitest、`cargo fmt --check`、`cargo clippy`、`cargo test` を commit 前に通す。
- 実ブラウザ（headless Chromium + ChromeDriver）で Sumi / Kinari 両テーマ、広幅（1280×720）と狭幅（375×812・320×640）での横はみ出し 0px、カード一覧・検索・詳細データ表示・アクション実行・テーマ切替を確認する。
