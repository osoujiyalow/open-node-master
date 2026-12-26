# ONM 10.7　数値型と型変換 / Numeric types and conversion

## 操作例

1. ONMのHTMLファイルを開き、例の一覧から **numeric** を選択して実行する。
2. 昇格結果は i16 の 254、カウンターは u64 の 18446744073709551615、丸め結果は i8 の 2 になる。
3. 「数値変換」を選び「正確な値のみ」に変更して適用する。2.5 は i8 に正確に変換できず、実行時に INEXACT が出る。「最近接偶数」に戻すと 2 になる。
4. 新しい定数では、型の選択欄で u64 を選んで 9007199254740993 と入力する。保存して開き直しても末尾は 3 のまま。

[例の配線図](../examples/numeric.onm)と[カウンターの測定表](../examples/bridge/counter.csv)を同梱した。Bridge で後者を開き、配線図に変換して実行すると、2点を u64 の配列として確認できる。

## 型の規則

[正式要求](requirements/operation-specs.md)の TYP-001～004、022、023 と NUM-001～005 を参照。型名は言語に依存しない。

| 入力 | 規則 |
|---|---|
| i8・i16・i32・i64、u8・u16・u32・u64 | 整数の定数と加減乗算は型の範囲内に限る。桁あふれを NUM_RANGE で停止する。 |
| f32・f64 | 有限値のみ。f32 リテラルは単精度で読み、演算も単精度で丸める。 |
| 加算、減算、乗算、大なり比較 | 両方の型の全範囲を正確に表せる最小の共通型を選ぶ。i32 と f32 は f64、i64 と u64 は PROMOTION。 |
| 除算 | 入力型の全範囲が f64 で表せる場合に実行。±0 による除算は DIV_ZERO。 |
| 数値変換 | 既定は exact。値が変わる場合は INEXACT。nearest_even を指定すると最も近い表現へ丸め、中間は偶数側。範囲超過は拒否する。 |
| 型付き配列 | 要素数、要素取得、同型の追加、合計をサポートする。合計は配列と同じ型で先頭から加算し、途中の桁あふれでも停止する。 |

## 保存と互換性

v2 の数値表現を拡張した。整数を JavaScript の Number に通すと値が変わるため、型付きの値は十進文字列で保存する。入力例は次のとおり。

```json
{"constant":{"dtype":"u64","value":"18446744073709551615"}}
```

```json
{"constant":{"dtype":"i64","values":["-9223372036854775808","0"]}}
```

```json
{"cast":{"dtype":"i8","rounding":"nearest_even"}}
```

型付きサブグラフ入力は {"scalar":"i16"} や {"vector":"u64"}。通常の f64 端子は従来の number。従来の数値と数値配列は f64 として扱う。v1 には新しい型を保存できない。旧版のエディターでは新しい型を含む文書を開けない。

[Bridge](phase10.md) の縦形式では dtype 列に型を指定する。型省略時と時刻は引き続き f64。型を省略したまま 9007199254740993 を読み込むと PRECISION になる。以前の i16、u16、i32、u32 の通常配列も範囲検査して出力できる。TDMS の入出力には任意の Python アダプターが必要。

今回の対象は数値定数、基本演算、変換、型付き計測配列。従来の配列生成ノード、ループ履歴、模擬収録の波形は f64 のまま。型付き配列は値を表示する。Python・Rust ソース相互変換の対象言語機能は拡張していない。

## English

Open the generated ONM HTML file, select EN, choose **numeric** and run. The three outputs are i16 (254), u64 (18446744073709551615) and i8 (2). Switch Numeric cast to Exact only to see INEXACT for 2.5. Nearest even permits rounding. Integer overflow stops execution. Arithmetic and comparison require a lossless common type. Division requires types that convert losslessly to f64.

Choose an explicit integer type in the constant inspector. Typed scalars and arrays use decimal strings in v2 documents. For measurement files, supply the dtype column as in examples/bridge/counter.csv. Untyped values, timestamps, legacy arrays and virtual DAQ continue to use f64. The optional TDMS adapter preserves all ten supported measurement types. Older editors cannot read the new typed values.
