# 11BQ　条件付き無効化 / Conditional selection (CTL-012)

Rust の `onm_core::build_regions::select_region` に条件名と真偽値の対応表、領域の列を渡します。全候補を調べ、成立が一つのときだけその参照を返します。領域の値には開く前のパスなどを渡し、選択に成功した後で読み込みます。すでに開いた資源は保護できません。

Pass a condition map and a slice of regions to the Rust selector. Keep payloads lazy, e.g. file paths. Only load the borrowed winner after every condition has been checked. Resources opened during candidate construction are outside this guarantee.

- `matched`　成立した領域 ID / matching IDs
- `unknown`　未定義の条件名 / undefined names
- `invalid`　空白のみの ID・条件名または重複 ID の領域 / IDs with blank IDs or conditions, or duplicate IDs

一覧は重複を除いてソートします。空文字も空白扱いです。比較は UTF-8 完全一致です。失敗時に全一覧が空なら成立なしです。
Lists are sorted and unique. Empty strings count as blank. Comparison is exact without Unicode normalization. An error with three empty lists means no match.

[実行試験 / Execution test](../crates/onm-engine/tests/build_regions.rs) ·
`cargo test --locked -p onm-engine --test build_regions`

Rust API のみです。エディタと保存形式は従来どおりです。
Rust API only. The editor and project format are unchanged.
