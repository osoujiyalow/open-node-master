# 11CS　2次元配列の表 / Two-dimensional tables

## 日本語

matrix サンプルを操作パネルで実行し、「変更後」の「表を表示」を選びます。列名に `["温度","電圧"]`、小数桁数に `[1,3]` を入力し「表示に適用」を選びます。軸0は行、軸1は列です。各設定は空欄で自動、列単位で桁を省く場合は null を指定します。

数値と真偽値の2次元配列に対応します。真偽値の桁指定、桁数が0〜15以外の数値、列数と異なる設定はエラーとして直前の表を残します。最大50行・12列ずつ表示し、0行でも列名を表示します。列設定は各入力欄 1,048,576 UTF-16 コード単位までです。表示を変えても元の配列やプロジェクトは変わりません。

## English

Run matrix in the front panel and choose Table on Reshaped. Try column names `["Temperature","Voltage"]` and decimal places `[1,3]`. Axis zero is rows, axis one is columns. Blank settings use defaults. A null entry skips formatting for a specific column.

Numeric and Boolean tensors of rank two are supported. Invalid settings leave the previous table intact. Numeric precision is 0–15 places. Boolean cells reject decimal formatting. Up to 50 rows and 12 columns appear per page, with headers retained for zero rows. Each settings field accepts up to 1,048,576 UTF-16 code units. Formatting never rewrites data or the project.

`python3 editor/test_table_view.py`
