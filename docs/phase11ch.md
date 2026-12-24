# 11CH　処理と配置の差分 / Graph and layout changes

```sh
cargo run -p onm-cli --locked -- diff old.onm new.onm
```

## 日本語

旧版と新版を読み取り専用で比較し、JSON を標準出力に返します。配線途中の文書も比較でき、処理は実行しません。

- `semantic` はメイン（graph が null）とサブグラフ（ID と版）の変更一覧です。ノード ID ごとの追加、削除、演算・入力・実行順指定・表示名の変更を示します。ports は引数・公開出力・停止条件の定義変更やグラフの追加・削除を示します。
- `layout` は配置と経路を項目ごと、注釈をグラフごと、未知の拡張情報を最上位キーごとに比較します。path はキーの配列です。before と after に旧値と新値を含みます。座標だけの移動では semantic は空です。

文書形式の版だけの変更とノード・定義の並べ替えは無視します。動作の等価性を証明する機能ではありません。空や重複した ID は拒否します。入力は各 8 MiB、各文書の全ノード 65,536 件、サブグラフ 256 件、配置差分 65,536 件、出力 JSON 32 MiB が上限です。

## English

Read two projects without modifying or executing them. Incomplete wiring is allowed. The JSON result lists changed graphs in `semantic` (null for main, otherwise ID and version), with node additions, removals and changed fields. The ports flag covers parameters, published outputs, stop definitions and graph addition or removal. Labels are included. Node and definition list order and document version alone are ignored. This structural comparison does not prove behavioral equivalence.

`layout` contains paths and old/new values per placement or wire route, per graph for annotations, and per top-level key for extensions. Empty or duplicate identities fail. Limits per input are 8 MiB, 65,536 nodes and 256 subgraphs. The report allows 65,536 layout changes and 32 MiB of JSON.

`cargo test -p onm-cli --locked --test diff`
