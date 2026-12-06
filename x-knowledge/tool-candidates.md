---
type: Reference
title: "X から拾ったツール候補の一次情報台帳"
description: "収集済み Twitter/X リンクのうち tool 分類 16 件から抽出した GitHub リポジトリ 7 件の実測値"
tags:
  - muse
  - tool-catalog
  - x-knowledge
generated:
  by: dsh
  at: "2026-12-06T18:20:00+09:00"
status: "draft"
---

## 概要

`classified.raw.txt` の 96 件（tool 16 / knowhow 47 / case 14 / skip 19）のうち、tool 16 件の
本文から GitHub URL を抽出し、`gh api` で実測した。抽出できたリポジトリは 7 件。

分類は agy（`gemini-4-neon-high`）に委譲し、一次情報の取得と検証は DSH が実行した。

## ツール候補（実測値）

| リポジトリ | ★ | ライセンス | 最終 push | 判定 | 用途 |
| --- | --- | --- | --- | --- | --- |
| [ClickHouse/ClickHouse](https://github.com/ClickHouse/ClickHouse) | 51391 | Apache-2.0 | 2026-12-06 | 使える | リアルタイム分析 DB |
| [duckdb/duckdb](https://github.com/duckdb/duckdb) | 43784 | MIT | 2026-12-05 | 使える | プロセス内分析 DB |
| [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill) | 81188 | MIT | 2026-12-06 | 使える | 直近30日の世論リサーチ（出典付き、API キー不要） |
| [EricJujianZou/rederive](https://github.com/EricJujianZou/rederive) | 2291 | MIT | 2026-11-19 | 使える | AI が書いたコードを逆質問で理解させる |
| [openai/mcpfs](https://github.com/openai/mcpfs) | 2075 | Apache-2.0 | 2026-12-01 | 使える | MCP ファイルシステムツール（OpenAI 製） |
| [ryogrid/deepwiki-with-muse](https://github.com/ryogrid/deepwiki-with-muse) | 1 | なし | 2026-12-04 | ライセンス要確認 | Muse 用の deepwiki 風 Markdown 生成 |
| [ryogrid/JomoDB_Zeta](https://github.com/ryogrid/JomoDB_Zeta) | 1 | MIT | 2026-12-06 | 条件付き | （説明なし） |

### 判定基準

| 判定 | 条件 |
| --- | --- |
| 使える | ライセンスが明記され、★ 100 以上 |
| 条件付き | ライセンスはあるが ★ 100 未満（成熟度を要確認） |
| ライセンス要確認 | ライセンスが存在しない（参照のみ） |

## 個別メモ

### mvanhorn/last30days-skill（81188★ / MIT）

**最有力。** 直近 30 日の Reddit・動画・ニュースを出典付きでレポート化する。API キー不要。
Muse の `github` コネクタ経由で読ませる価値が最も高い。

### openai/mcpfs（2075★ / Apache-2.0）

**既に導入済み。** `~/.local/share/mcpfs/` で稼働中。73 ツールを mcpfs のマウントへ退避した実績がある。
今回の収集で「同じものを見つけた」ことになり、既存判断の裏付けになった。

### EricJujianZou/rederive（2291★ / MIT）

AI が書いたコードを「なぜこの設計か」逆質問で理解させる。`cross-review` の補完になる。
DSH のレビュー系スキルと重複しない。

### ClickHouse/ClickHouse（51391★ / Apache-2.0） / duckdb/duckdb（43784★ / MIT）

**データ基盤。** 現在の用途（設定管理・バックアップ）には不要。将来の分析用途で候補。

### ryogrid/deepwiki-with-muse（1★ / ライセンスなし）

Muse 用の deepwiki 生成ツール。**ライセンスがないので参照のみ。** 作者は日本語圏の Muse 利用者。

### ryogrid/JomoDB_Zeta（1★ / MIT）

説明が空。用途不明。

## MuseAI-Skills について

**リンク集ではない。** 実測した構成は次のとおり。

| 要素 | 実測 |
| --- | --- |
| `opt/hatch/skills/` | **68 件**の `SKILL.md`（`goals` / `gmail` / `google-calendar` / `booking` / `flightaware` など） |
| `opt/hatch-image/bin/` | Node.js / npm / bwrap の**実行環境スナップショット** |
| コードファイル | **114 件**（`.js` / `.ts` / `.py`） |
| ライセンス | **なし**（README に「統一的なオープンソースライセンスは付与されていない」） |

つまり **Muse / Hatch の公式スキル群と、その実行環境の非公式スナップショット**。
「よそのスキルをかき集めたリンク集」ではなく、Muse の内蔵スキルを丸ごと写したもの。

### 扱い

| 用途 | 可否 |
| --- | --- |
| Muse の能力境界の確認（何ができて何ができないか） | **可** |
| Muse へのプロンプト最適化の参考 | **可** |
| 設計パターンの着想（概念のみ） | **可** |
| 原文コピー・改変・再配布 | **不可** |
| `~/.agents/skills` への流用 | **不可** |

**Muse に再投入する意味はない。** もともと Muse の VM 内にあるスキル群だから。
DSH 側では「Muse にどう指示すれば動くか」を知るためのリファレンスとして読む。

## 次の作業

1. `tool` 16 件のうち、X 投稿本文に GitHub URL がない 9 件は本文だけを記録（完了）
2. `knowhow` 47 件 / `case` 14 件は一次情報を取らず、要約だけを残す（未着手）
3. `skip` 19 件は除外（完了）
