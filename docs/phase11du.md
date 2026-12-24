# 11DU　深さを制限した自己再帰と相互再帰 / Bounded recursion

[SUB-001・009](requirements/operation-specs.md#sub-009再帰) · [Rust 試験 / Tests](../crates/onm-engine/tests/recursive.rs)

RecursiveLibrary は通常のサブグラフを組み合わせて再帰を明示する Rust API です。各 RecursiveDef は固定版の key と下表の参照を持ちます。自己参照や相互参照を同じバッチで登録できます。参照切れ、重複、型や端子数の不一致があれば全件を拒否し、登録済みの版は変更しません。

RecursiveLibrary combines ordinary subgraphs through explicit, versioned RecursiveDef entries. Register mutually recursive entries together. Missing references, duplicates or incompatible port types and counts reject the entire batch without changing existing entries.

| 参照 / Reference | 動作 / Operation | 階乗 / Factorial |
|---|---|---|
| guard | 終了判定 / Test for base case | n = 0 |
| base | 終了時の値 / Base result | 1 |
| descend | 子の引数 / Child arguments | n − 1 |
| target | 再帰先 / Recursive entry | 階乗 / Factorial |
| combine | 元の引数と子の結果を結合 / Combine original inputs and child result | n × child |

最初の呼び出しを深さ1とし、相互再帰でも同じ上限を共有します。入力3なら上限4で6を返し、上限3で DEPTH、上限0で ARGUMENT です。引数は全端子に渡します。descend は主出力・追加出力の順で次の引数を作り、ほかの処理は単一出力です。1段につき再帰先は1件です。各段の引数は明示的なスタックに保存し、内側から解放します。全体で実行エンジンの処理量とメモリーの上限を共有します。

The initial call counts as depth one, including across mutual calls. For input 3, limit 4 yields 6, limit 3 yields DEPTH, and zero yields ARGUMENT. Supply all positional arguments. Only descend supports extra exports, in declaration order after the primary result. Each level has one recursive child. An explicit stack releases frames inside out, sharing one engine budget across the invocation.

通常の .onm の直接循環は引き続き拒否します。再帰定義はホスト側で登録し、この段階では図面に保存されません。

Direct cycles in ordinary .onm graphs remain invalid. The host registers recursive entries separately from the saved graph.
