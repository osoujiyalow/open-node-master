# 11CJ　3版の競合検出 / Three-way conflict detection

```sh
cargo run -p onm-cli --locked -- conflicts base.onm local.onm external.onm
```

## 日本語

共通の基準版、手元の編集版、外部の編集版を順に指定します。実行や上書きはせず、競合の JSON 配列を返します。同じ値への変更や片側だけの変更は除きます。

- `edit` は同じノードの演算、入力一覧、実行順指定、表示名やグラフの公開端子など、同じ項目に対する異なる変更です。削除と編集も含みます。
- `reference` は一つの文書内に同じ ID・版で異なる定義がある場合です。source は文書名の区分、candidates はその文書の subgraphs 配列の位置（0始まり）です。候補を選ばず、その定義の編集競合判定を保留します。
- `layout` は配置情報の競合です。既存ノードの x と y は別に判定します。配線経路は経路ごと、注釈はグラフごと、拡張情報はキーごとに扱います。

空配列は比較した項目に競合がなかったことを示します。自動統合や統合後の配線の妥当性確認は行いません。各文書は 8 MiB、全ノード 65,536 件、定義 256 件まで。結果は 65,536 件、JSON 32 MiB までです。

## English

Pass a common base followed by the local and external revisions. The command returns a JSON array without writing or executing a project. Identical changes and one-sided changes do not conflict.

- `edit` covers divergent edits to the same field, competing additions and deletion versus editing. Operations and input lists are each compared as one field.
- `reference` identifies inconsistent definitions of one ID and version in a single source. Candidates are zero-based indices into that source's subgraphs. No candidate is chosen for edit comparison.
- `layout` reports conflicting paths. Existing x and y coordinates are independent. Routes are compared per wire, annotations per graph and extensions per key.

An empty report does not validate a combined graph. There is no automatic merge. Each document allows 8 MiB, 65,536 nodes and 256 definitions. Output is limited to 65,536 entries and 32 MiB JSON.

`cargo test -p onm-cli --locked --test conflicts`
