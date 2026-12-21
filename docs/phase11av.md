# 11AV　複数配列の反復回数 / Trip count for multiple arrays

[例題 array_pairs](../examples/array_pairs.onm) では、測定値 [2, 3, 4] と重み [10, 20, 30] の同じ位置の要素を掛け合わせ、足し込む。結果は 20 ＋ 60 ＋ 120 で 200。

1. 重みを [10, 20] に変更する。既定では長さ不一致を ARRAY_LENGTH_MISMATCH として報告し、対象の For を実行しない。
2. 「共通の長さ」を選び「最短の配列に合わせる」にチェックを入れて適用する。先頭の 2 組を使い、結果は 80 になる。
3. さらに上限を指定する場合は共通の長さを 0 と上限の間に制限し、For の回数に接続する。長さの検査は上限を適用する前に行う。

長さを検査する対象は回数ノードに接続した配列だけ。配列を追加するときは、回数ノードとループの両方に配線する。

新しい array_trip_count は v2 の数値配列を二つ以上受け取り、数値を返す。shortest の省略は false と同じ。既存の For の保存形式は変わらない。各配列を固定入力として渡し、反復番号で要素を取り出す配線は例題で確認できる。

The **array_pairs** example multiplies matching entries and sums the products to get 200. Shortening Weights to [10, 20] reports ARRAY_LENGTH_MISMATCH before the loop runs. Enable **Use the shortest array** on Common length to process two pairs and get 80.

The v2 operation accepts at least two numeric arrays and returns a number. An omitted shortest flag defaults to false. Apply a separate Clamp to the count for an optional upper limit. This preserves length checks even when the limit is zero. Wire each array to both the count node and the loop. The For representation is unchanged.
