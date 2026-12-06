---
type: Reference
title: "X から拾ったツール候補の一次情報台帳"
description: "tools.jsonl から自動生成した台帳。手で編集しない"
tags:
  - muse
  - tool-catalog
  - x-knowledge
generated:
  by: scripts/render-tools.py
  at: "2026-12-06T18:30:00+09:00"
status: "draft"
---

## 概要

`x-knowledge/tools.jsonl` を正本とし、このファイルは自動生成される。手で編集しない。

## ツール候補（実測値）

| リポジトリ | 対象 | 導入形態 | ★ | ライセンス | 最終push | 健全性 | 導入判定 | 監査 | 用途 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill) | - | skill_md | 81192 | MIT | 2026-12-06 | 健全 | 試用 | readme_read | SKILL.md を muse-hub/skills/ に配置済み。キーなしで  |
| [ClickHouse/ClickHouse](https://github.com/ClickHouse/ClickHouse) | - | unknown | 51392 | Apache-2.0 | 2026-12-06 | 健全 | 候補 | api_only | ClickHouse® is a real-time analytics dat |
| [duckdb/duckdb](https://github.com/duckdb/duckdb) | - | unknown | 43785 | MIT | 2026-12-05 | 健全 | 候補 | api_only | DuckDB is a high-performance analytical  |
| [EricJujianZou/rederive](https://github.com/EricJujianZou/rederive) | - | cli | 2291 | MIT | 2026-11-19 | 健全 | 候補 | api_only | Explain code that AI wrote for you, in a |
| [openai/mcpfs](https://github.com/openai/mcpfs) | - | cli | 2082 | Apache-2.0 | 2026-12-01 | 健全 | 導入済み | api_only | MCP Filesystem Tools |
| [ryogrid/deepwiki-with-muse](https://github.com/ryogrid/deepwiki-with-muse) | - | cli | 1 | none | 2026-12-04 | 注意 | 却下 | api_only | deepwiki like markdown documents generat |
| [ryogrid/JomoDB_Zeta](https://github.com/ryogrid/JomoDB_Zeta) | - | unknown | 1 | MIT | 2026-12-06 | 注意 | 却下 | api_only |  |

## 判定基準

| 健全性 | 条件 |
| --- | --- |
| 健全 | ライセンスあり、アーカイブでない、★ 100 以上 |
| 注意 | ライセンスなし、または ★ 100 未満 |
| 不可 | アーカイブ済み |

| 導入判定 | 意味 |
| --- | --- |
| 候補 | ★ 1000 以上。試用を検討する |
| 監視 | ★ 100〜999。成熟を待つ |
| 導入済み | 既に動作している |
| 却下 | ライセンスなし、または ★ 100 未満 |

## 監査水準

`api_only` は GitHub API のメタデータだけを見た状態。`readme_read` は README を読み、
`code_audited` はコードまで確認した状態。**`api_only` のまま「使える」と断定しない。**
