# 11DR　サブグラフの端子ヘルプ / Subgraph port help

[SUB-011](requirements/operation-specs.md#sub-011ヘルプ生成) · [サンプル / Sample](../examples/typed_call.onm)

次の内容を UTF-8 の help.json に保存します。 / Save this request in UTF-8 as help.json.

```json
{"target":{"id":"計測","version":2},"descriptions":{"arg":"入力値 / Sample"}}
```

```sh
onm-cli --lang ja subgraph-help examples/typed_call.onm help.json
onm-cli --lang en subgraph-help examples/typed_call.onm help.json
```

```text
計測 · 版2
入力 1 · arg · i32 · 必須 · 入力値 / Sample
出力 1 · answer · i32 · 未記入
```

指定した版の入力を端子番号順に、主出力と追加出力を宣言順に表示します。任意入力には既定値を表示します。descriptions は端子のノード ID をキーとし、省略できます。定義の検証だけを行い、メインもサブグラフも実行しません。説明のタグは文字として扱い、CLI では改行とタブ以外の制御文字を ? に置換します。

The SDK function onm_sdk::subgraph_help validates the library without running any graph. Inputs follow parameter indices, with defaults for optional arguments. The primary output precedes exports in declaration order. The optional descriptions map uses port node IDs. Missing descriptions show “Not provided”. Treat the result as plain text, including markup. The CLI replaces control characters other than line feeds and tabs with ?. Generated help is limited to 8 MiB.
