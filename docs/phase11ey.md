# 11EY　利用者・文書別のデバッグ設定検査 / Validate debug settings by user and document

[DBG-012](requirements/operation-specs.md#dbg-012デバッグ設定分離) の設定を独立した UTF-8 JSON に保存するための形式です。以下の内容を debug.json として用意します。

```json
{"version":1,"user":"担当A","document":"試験01","breaks":[{"graph":null,"id":"out","condition":"0 >= 3"}],"probes":[{"graph":{"id":"計算","version":2},"id":"sum"}]}
```

```sh
onm-cli editor-debug-config '担当A' '試験01' < debug.json
```

標準入力の設定が指定した2つのIDと完全一致し、形式検査に合格した場合のみ、検査した設定を標準出力に返します。上限は1 MiBです。メインの graph は明示的に null を指定します。無条件停止は condition を省略します。同種設定の同一対象への重複、未知項目、重複キーは拒否します。式の構文と文書中の参照先はエディターで別途確認します。

ID は設定の取り違えを防ぐためのラベルです。本人認証や暗号化の機能はありません。条件式には文字列などが含まれるため、設定ファイルの共有範囲に注意してください。

The command reads UTF-8 JSON from stdin and emits the validated settings only when both supplied IDs match exactly. The input and serialized payload are each capped at 1 MiB. Use explicit null for the main graph. Omit condition for an unconditional breakpoint. Duplicate keys, unknown fields and repeated targets within a setting kind are rejected. Expression syntax and graph references are editor checks. IDs are labels, with no authentication or encryption. Conditions may contain private literals.
