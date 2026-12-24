# 11DL　入力型によるサブグラフ選択 / Select subgraphs by input type (SUB-005)

`onm-cli select-implementation PROJECT.onm REQUEST.json` はサブグラフの公開入力を検証し、候補から 1 つの ID と版を JSON で返します。グラフは変更・実行しません。

```json
{
  "candidates": [{"id":"convert","version":1},{"id":"convert","version":2}],
  "inputs": [{"scalar":"i32"}]
}
```

- 例として版 1 が i32、版 2 が f64 の入力を受けるとします。i32 なら版 1 の完全一致を優先します。i16 なら両方へ損失なく昇格できるため AMBIGUOUS_IMPLEMENTATION、文字列なら NO_IMPLEMENTATION です。
- 型は .onm の入力端子と同じ形式です。f64 は `"number"`、文字列は `"text"` です。数値の昇格は型の全域で情報を失わない場合に限ります。配列などは型の完全一致が必要です。
- 末尾の既定値付き入力だけを省略できます。同じ ID と版を重複指定しても候補は 1 件です。未知の版は UNKNOWN_GRAPH です。候補の順番は判定に使いません。

The CLI validates the library and returns the chosen versioned reference as JSON. It does not edit or execute the graph. The Rust API is `onm_core::select_implementation`.

For an i32 and an f64 implementation, i32 chooses the exact match. An i16 input is ambiguous because both promotions are lossless. Text is unsupported. Parameter types use the .onm spelling, including "number" for f64 and "text" for a string. Promotions must preserve every possible source value. Containers require exact matches.

Only trailing parameters with defaults may be omitted. Identical references are counted once. Unknown versions are rejected. Candidate order never breaks a tie.

## 検証 / Verification

`cargo test --locked -p onm-core overload` and `cargo test --locked -p onm-cli --test select_implementation`
