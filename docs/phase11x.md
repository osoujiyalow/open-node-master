# 11X　範囲判定と条件選択 / Bounds and selection

[例題 bounds](../examples/bounds.onm) を選ぶか、`onm-cli run examples/bounds.onm` を実行する。

- **範囲判定**　5 は 2 以上 5 以下なので true。上限のチェックを外すと 5 未満が条件になり、結果が false に変わる。
- **範囲制限**　6 を区間 [2,5] に制限すると 5 になる。範囲判定のチェックはこの演算には影響しない。
- **条件選択**　範囲内なら 7、範囲外なら 9 を返す。両候補の計算が終わってから選択するため、選択されない側のエラーも伝わる。

下限と上限が同じとき、範囲判定でその値を含めるには両方のチェックが必要。下限が上限を超えたときは INVALID_BOUNDS として実行を停止する。

## English

The example tests whether 5 lies between 2 and 5. Both endpoints are included by default. Excluding the upper endpoint changes the selected value from 7 to 9. Clamp always uses a closed interval, so it still limits 6 to 5.

Select waits for both inputs, including the unchosen candidate. Errors from either candidate propagate. The numeric common type is chosen from all declared input ranges. Inverted bounds produce an error.

条件選択は共通数値型に昇格できる値と、同型の非列挙値を扱う。列挙型は型 ID の一致を判別できるようになるまで対象外。検索結果を使う選択処理をサブグラフ化する場合は、検索ノードも選ぶ。

Select accepts compatible numeric types or identical non-enum types. Enum definition identity is unavailable at this boundary. When extracting a subgraph, include the nodes that produce optional search results.
