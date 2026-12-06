# muse-hub

Muse に読ませるためのキュレーション用リポジトリ。DSH が生成し、Muse が `github` コネクタ経由で読む。

## 構成

| パス | 内容 |
| --- | --- |
| `x-knowledge/records.jsonl` | 収集した X リンクの機械可読レコード（96 件） |
| `x-knowledge/classified.raw.txt` | 分類の生データ（`分類|URL|理由`） |
| `x-knowledge/tool-candidates.md` | tool 分類から抽出した GitHub 7 件の一次情報台帳 |
| `skills/` | 選抜済みスキル（未作成） |
| `ops/` | 運用手順（未作成） |

## 読み方

1. まず `x-knowledge/tool-candidates.md` を読む。導入判断に必要な実測値がある。
2. 次に `x-knowledge/records.jsonl` を絞り込む。`category` で `tool` / `knowhow` / `case` / `skip` に分かれる。
3. 個別の投稿本文が必要なら `x-knowledge/classified.raw.txt` を見る。

## 分類の意味

| 分類 | 件数 | 意味 |
| --- | --- | --- |
| `tool` | 16 | GitHub リポジトリ、CLI、SDK。即導入候補 |
| `knowhow` | 47 | プロンプト、ワークフロー、設計論 |
| `case` | 14 | 実践報告、ベンチマーク |
| `skip` | 19 | 宣伝・雑談。除外 |

## 生成元

- 分類: agy（`gemini-4-neon-high`）、4 分割で並列実行
- 一次情報の取得と検証: DSH（`gh api`、FxTwitter API）
- 収集元: `Policy_discussion_casualconversation` の `notes/2026-12-05-session-link-inventory.md` ほか

## 注意

このリポジトリは Private で運用する。投稿本文には個人情報や非公開情報が含まれる可能性がある。
