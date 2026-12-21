# 11V　配列と文字列の検索 / Searching arrays and text

[例題 find](../examples/find.onm) を選ぶか、`onm-cli run examples/find.onm` を実行する。

| 入力 / Input | 検索値 / Query | 開始位置 / Start | 結果 / Result |
|---|---|---|---|
| [4,2,4] | 4 | 1 | 2 |
| 😀aあa | a | 2 | 3 |
| 😀aあa | a | 4 | 未検出 / Not found |

開始位置は 0 から数え、その位置を含めて探す。例題で配列の開始位置を 0 に変更すると、結果は「位置 0」になる。未検出とは区別される。CLI の出力はそれぞれ `{"index":"0"}` と `{"index":null}`。

**配列**　1 次元の数値配列と同じ要素型の検索値、i64 の開始位置を接続する。格納値の完全一致・許容差なし。表示上は同じ 0.3 に見えても、f64 の 0.30000000000000004 は 0.3 に一致しない。

**文字列**　検索対象、検索語、u64 の開始位置を接続する。Unicode スカラー単位で数え、正規化せずに文字どおりに探す。空の検索語はエラー。どちらの検索も末尾からの検索は未検出、末尾を超える開始位置はエラーとなる。

## English

Search includes the starting position. The result distinguishes a zero-based index from no match. Numeric lookup compares values at their stored precision, with no tolerance or display rounding. Text lookup treats punctuation literally and counts Unicode scalars. An empty needle is invalid. Starting at the end yields no match, while starting past the end fails. The optional index is a runtime result and cannot be used as a saved constant.
