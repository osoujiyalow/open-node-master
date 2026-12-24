# 11DM　配線から呼び出し先を選ぶ / Bind from wired input types

[SUB-005](requirements/operation-specs.md#sub-005型別実装) · [例 / Example](../examples/typed_call.onm)

候補ファイル candidates.json を UTF-8 で作成します。 / Save candidates.json as UTF-8.

```json
[{"id":"計測","version":3}]
```

```sh
onm-cli run examples/typed_call.onm
onm-cli bind-implementation examples/typed_call.onm invoke candidates.json chosen.onm
onm-cli run chosen.onm
```

メインの invoke は初期状態で 8 − 8 = 0 を返します。版3を選ぶと i16 から f64 への厳密変換を追加し、8 + 8 = 16 を返します。版2と版3を一緒に指定すると曖昧で停止します。版1も含めれば完全一致が優先されます。省略できるのは既定値付きの末尾引数です。

Initially invoke subtracts 8 from 8. Selecting version 3 inserts an exact i16 to f64 cast and adds 8 to 8. Versions 2 and 3 together are ambiguous. Including version 1 gives an exact match. Only trailing arguments with defaults may be omitted.

v2 メインの call が対象です。上流の型から選択し、変更後の全体を検証して新規ファイルに保存します。実行は別操作です。既存の変換は残り、再選択にはその出力型が使われます。配線型を戻す場合は元の出力に配線し直してください。

For a v2 main call, bind_implementation infers upstream types independently of the old target. The CLI validates the complete result and writes a new file without executing it. Rebinding uses the outputs of any existing casts. Reconnect the original wires to use their types again.
