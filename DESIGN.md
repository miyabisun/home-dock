---
version: alpha
name: Sumi / home-dock
description: Home DockのSumi / Kinariデザイン規則。
colors:
  primary: "#167966"
  accent: "#167966"
  accent-subtle: "rgba(22, 121, 102, 0.10)"
  surface: "#f7f6f2"
  surface-raised: "#ffffff"
  on-surface: "#262b2d"
  muted: "#5e676c"
  border: "#dcdad2"
  scrim: "rgba(38, 43, 45, 0.45)"
  link: "#145a7a"
  danger: "#b42c2c"
  danger-subtle: "#f8e8e8"
  ok: "#1b6b3a"
  ok-subtle: "#e6f2eb"
  warn: "#8a5600"
  warn-subtle: "#f7eedd"
  wash-base: "#efeee8"
  hover-1: "rgba(22, 121, 102, 0.08)"
  hover-2: "rgba(22, 121, 102, 0.16)"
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
    lineHeight: 1.5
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
  bottom-nav:
    backgroundColor: "{colors.wash-base}"
    textColor: "{colors.on-surface}"
    height: 56px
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

モバイル優先の高密度ランチャー兼ライブ監視ダッシュボード。
主役は日常サービスの即時起動と区画・監視の明快な分離であり、常設の検索欄や説明文で初期表示を圧迫しない。

## Colors

暗色は Sumi（既定）、明色は Kinari とし、色トークンは `client/src/global.sass` に集約する。frontmatter は Kinari の値を持つ。

| 役割 | Kinari | Sumi |
|---|---|---|
| surface | #f7f6f2 | #111416 |
| wash-base | #efeee8 | #161a1e |
| surface-raised | #ffffff | #1d2227 |
| border | #dcdad2 | #2c333b |
| on-surface | #262b2d | #e8eef2 |
| muted | #5e676c | #8d99a6 |
| accent / primary | #167966 | #2fb59b |
| accent-text | #116252 | #67d9c2 |
| on-accent | #ffffff | #091d19 |
| accent-subtle | rgba(22,121,102,.10) | rgba(47,181,155,.14) |
| danger | #b42c2c | #f06a6a |
| ok | #1b6b3a | #45c486 |
| warn | #8a5600 | #e6b34d |
| rose (別区画) | #b03052 / text #9e2647 | #d96b83 / text #f39cb0 |
| blue / amber / slate | #1d5ca8 / #8a5200 / #4c5866 | #5ca4f6 / #e2a43b / #90a0b2 |

- 通常文字は 4.5:1 以上、UI 部品・境界・フォーカス指標は 3:1 以上を明暗両テーマで保つ。
- 状態・区画の区別は色だけに頼らず、左帯・アイコン・短いバッジ・支援技術向け属性を併用する。
- テーマ設定は OS 追従を基本とし、手動選択を保存・即時反映する。

## Typography

- 書体は `system-ui` を基本とし、Web フォントは読み込まない。
- 稼働数・レイテンシ・容量・件数などの数値は `tabular-nums` で揃える。
- 生データやホスト・ポート表記は等幅書体（`ui-monospace, monospace`）を使う。

## Layout & Spatial Budget

- 固定ヘッダーは 1 行（48px）に収め、2 段固定帯を作らない。
- 狭幅（`< 768px`）は下部固定タブバー（56px、各タップ領域 48px 以上）、広幅（`>= 768px`）は上部タブで関心事を分離する。
- ページ全体の縦スクロールを基本とし、幅 320px 以上でページ全体の横はみ出しを 0px に保つ。
- 一覧列は最大幅 960px、詳細列は最大幅 760px とする。

## Elevation, Shapes & Hierarchy

- 階層は Surface 段差と 1px 境界で示し、区画強調は 3px 左帯と淡い境界で行う。影はドロップダウンメニューとモーダルに限定する。
- Primary（accent 塗り）は画面に 1 つだけとし、Secondary（通常枠）・Quiet（アイコン）・Destructive で視覚的重みを分ける。
- 角丸は小部品 6px、カード・タイル 8px、メニューとモーダル 12px、バッジ 9999px とする。
- フォーカスは共通の `:focus-visible` で 2px の accent 輪郭と 2px 間隔を表示する。
- 動きは 150ms 以下とスピナーに限り、`prefers-reduced-motion: reduce` で停止する。

## Components & Anti-Patterns

- アイコンは 24×24 の 2px 線 SVG 辞書を基準とし、固有アイコン URL 指定時のみ画像を表示して失敗時は SVG へフォールバックする。絵文字をアイコンにしない。
- 禁止: 検索欄の常設による縦幅圧迫、通常区画と別区画の画一的カード混在、2 段固定帯、一覧各行への無効ボタン羅列。
