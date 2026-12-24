# 11DV　CLI で階乗と再帰上限を試す / Try recursion limits in the CLI

[定義 / Definitions](../examples/factorial.onm) · [実行条件 / Request](../examples/factorial.json) · [再帰の仕組み / Semantics](phase11du.md)

```sh
onm-cli --lang ja run-recursive examples/factorial.onm examples/factorial.json
onm-cli --lang en run-recursive examples/factorial.onm examples/factorial.json
```

標準出力はどちらも 6.0 です。実行条件の args は [3]、limit は4で、3 → 2 → 1 → 0 の4段を使います。limit を3にすると DEPTH で停止し、結果は出しません。0は設定エラーです。通常の run はメインだけを実行し、初期値3と次の値2を表示します。

Both commands print 6.0. The request uses [3] and a depth limit of four, counting 3 → 2 → 1 → 0. A limit of three returns DEPTH without a result. Zero is invalid. Ordinary run executes the separate main graph, showing the initial 3 and next argument 2.

- run-recursive は v2 定義群を検証し、別ファイルの definitions を一括登録して entry を実行します。メインは実行しません。どちらのファイルも変更しません。
- 参照は ID と版を持つオブジェクトです。引数は数値、真偽値、文字列、数値配列、型付きスカラー・ベクトルを使えます。テンソルなど実行時専用の値は CLI 入力に使えません。
- The command validates the v2 library, registers definitions together and invokes entry. It skips main and changes neither file. Each reference is an object with id and version.
- Supply numbers, booleans, strings, numeric arrays or typed scalars and vectors. Runtime-only values such as tensors cannot be supplied directly through this CLI.
