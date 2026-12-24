# 11CL　計測時刻の地域別表示 / Local timestamp display

## 日本語

timestamp サンプルを実行し、出力の「地域別の日時」を開きます。地域 ID と書式を入力し、「変換」で指定時点の現地日時を表示します。時差と夏時間はブラウザー内蔵の地域データに依存します。表示専用で、実行結果や保存データは変えません。

年 %Y、月 %m、日 %d、時 %H、分 %M、秒 %S、ナノ秒 %N、UTC 時差 %z、パーセント %% を使えます。書式は1～4096 Unicode スカラーです。不明なコードは先頭位置を0から数え、途中までの結果は表示しません。時刻は Unix 秒の絶対値 8,640,000,000,000 以内で、ナノ秒は別に保持します。

## English

Run the timestamp example and choose Local date and time in the output. Enter a region ID and format. Conversion uses browser time-zone data at that instant, including daylight saving. This display action leaves the project and raw result unchanged.

Use %Y year, %m month, %d day, %H hour, %M minute, %S second, %N nanoseconds, %z UTC offset and %% percent. Patterns contain 1 to 4096 Unicode scalars. Invalid codes report their zero-based starting position without partial output. Unix seconds must be within ±8,640,000,000,000. Nanoseconds are retained separately.

`python3 editor/test_time_format.py`
