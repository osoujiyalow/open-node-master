# 11G　CSV 列の平均 / CSV column mean

## 操作例

1. `python3 editor/build.py` で作成した `target/ONM-Phase11AJ.html` を開き、下部の **CSV 平均** を押す。
2. 例のまま、列番号 1、小数 2 桁で計算する。列番号は 0 から始まる。下の見出しなし CSV では、値は 1.875、表示は 1.88 になる。
3. 2 行目を `1` に変えると列数の不一致、空欄では標本なしになる。入力を変えた時点で以前の結果は消える。

```csv
0,1.25
1,2.50
```

単一の表は指定列を上から下へ平均する。複数ファイルを選ぶと、全表の行数と列数の一致を検査し、同じ行の指定列をファイル間で平均する。例えば指定列が [1,3,5] と [5,9,7] なら結果は [3,6,6]。結果の行番号は 1 から始まる。100 行ごとにページを切り替えられる。

CSV は UTF-8 で読み、BOM は先頭の文字として保持する。区切りはカンマ。行末は LF または CRLF。引用符内ではカンマや改行を保持し、二重の引用符を 1 文字に戻す。対象列の数値は ASCII 十進表記で、空白や単位を含む場合は計算を中止する。小数桁数は 0〜15。丸めは表示だけに適用し、ちょうど中間なら偶数側に寄せる。

## CLI

```sh
onm-cli --lang ja mean 1 2 sample.csv
onm-cli --lang en mean 1 2 first.csv second.csv
```

## Try it in English

Open **CSV mean** in the offline editor. The sample above uses zero-based column 1 and two decimal places. The result contains the numeric value 1.875 and the separate display string 1.88. Change the last row to `1` to see a column count error. Clear the text to see the no-samples diagnostic. Editing input clears stale results.

One file produces a mean down the column. Multiple files must have equal shapes. Each result averages the selected column at the same row across files. Columns [1,3,5] and [5,9,7] produce [3,6,6]. Results use one-based row numbers and 100 rows per page.

Use headerless UTF-8 CSV with LF or CRLF. A BOM remains part of the first field. Quoted cells preserve commas, line breaks and escaped quotes. The selected column requires strict ASCII decimal numbers without whitespace or units. Display precision accepts 0–15 digits with ties rounded to even.

## 制限 / Limits

最大 256 表、合計 20 万セル。CLI は入力ファイル合計 8 MiB、エディターは送信 JSON 全体で 8 MiB、結果 JSON は 8 MiB まで。計測時系列用の Bridge は従来どおり。CSV 平均は独立した計算画面で、汎用の二次元表の配線やファイル参照ノードは未実装。

Up to 256 tables and 200,000 cells in total. The 8 MiB input limit applies to combined file bytes in the CLI and the encoded JSON request in the editor. Output JSON is limited to 8 MiB. This standalone calculator leaves the time-series Bridge unchanged. General 2D table wires and file-reference nodes remain open.
