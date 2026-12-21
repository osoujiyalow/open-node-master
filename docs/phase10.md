# Phase 10 · 計測データの移行 / Measurement Bridge

## ブラウザーで試す

1. `ONM-Phase11AF.html` の上部で **Bridge → 日本語の例を試す** を選ぶ。電圧と温度が各 3 点、間隔が 500 ms と表示される。
2. 「新しい配線図で開く」を押すと、時刻と値がチャンネルごとの配列定数になり、表示ノードに接続される。「実行」で値を確認し、「保存」で .onm をダウンロードする。
3. 「Bridge → 現在の配線図を確認」で元の測定配列を選び、CSV または TSV を保存できる。再出力は Bridge が作った time0、value0 等の定数と layout.bridge の対応情報を使う。演算後の値や追加配線は書き出さない。「新しい配線図で開く」は測定配列から再構築するため、編集済みの配線図をそのまま開く場合は通常の「開く」を使う。
4. 実データを試す前に `examples/bridge/synchronized.csv` を選ぶ。フェーズ9.5の模擬収録例で、ai0 が 400 点、di0 が 200 点。全点に時刻がある。トリガ間の空白を埋めたり、異なる周期の端子を補間したりしない。

## LabVIEW からの移行手順

- 使用中の計測環境から、時刻列とチャンネル別数値列を持つ UTF-8 の CSV または TSV を用意する。見出しと単位は下記の形式に合わせる。元ファイルは保存しておく。
- Bridge で最大 32 ファイルを選択し、検査結果を「移行レポート」で JSON として保存する。選択したファイルを外部送信したり、自動実行したりしない。一度に開く測定表は 1 件。
- 処理の移植を計画する場合、使用機能名を 1 行 1 件で記載した UTF-8 の `.nodes.txt` も選ぶ。例は `examples/bridge/migration.nodes.txt`。最大 64 KiB、512 件。日英のカタログ名と内部 ID を NFKC 正規化・小文字化して完全一致で照合する。候補の端子、単位、型、異常時動作は別途確認する。未一致は手動確認扱い。VI 内部の機能抽出、プログラム変換、実機接続は行わない。
- .vi、.ctl、.lvproj、.lvlib は拡張子から手動対応と判定する。TDMS は下記の任意アダプターを使う。

## Formats

Use **Bridge → Try sample → Open as new diagram → Run**. Each series gets separate time and value arrays. To export the original or edited input constants, choose **Inspect current project** and download CSV or TSV. Export excludes computed results. Preserve the original graph via Save. Use Open to reload an edited graph. The migration report lists file-level diagnostics and optional name matches from a UTF-8 .nodes.txt inventory. No VI code is read or executed.

Wide table, UTF-8 with optional BOM. Use time_s or time_ms, then unique channel names with optional units in brackets.

```csv
time_s,電圧 [mV],温度 [°C]
0,1,23.1
0.5,2,23.3
```

Long table, required for different clocks or typed data. The last two columns are optional as a pair. Index starts at zero per task and channel. Relative times must increase strictly. Units, types and start labels must stay consistent. Task and channel identifiers are text.

```csv
task,channel,index,time_ms,value,unit,dtype,start_utc
実験A,電圧 V,0,0,1,mV,i16,2026-01-02T03:04:05.000000Z
実験A,電圧 V,1,500,2,mV,i16,2026-01-02T03:04:05.000000Z
```

CSV・TSV 出力は縦形式に統一。時刻は相対 ms、開始時刻は任意の文字列として保持する。UTC 書式の検証は TDMS 変換時に行う。[10.7](phase107.md) の型は i8、u8、i16、u16、i32、u32、i64、u64、f32、f64。型省略時と時刻は f64。整数値は指定した型の範囲を検査する。元の文字列書式や行順、絶対時刻以外の機器設定は復元しない。

Limits per file are 8 MiB, 64 channels and 100,000 total samples. Converted documents also have an 8 MiB limit. Decimal point only. Empty or nonfinite samples, bad quotes, differing column counts, missing indices and non-increasing times are rejected. Labels cannot contain control characters or begin with =, +, - or @ after trimming. Header and sample errors identify the logical record where possible. A partial recording with an intact prefix cannot be distinguished from a shorter complete run using the CSV alone.

## CLI

展開先から Windows PowerShell では `.\onm-cli.exe`、Linux では `./linux-x86_64/onm-cli` を使う。出力は新規ファイルのみ。検査・変換では配線図を実行しない。

```sh
onm-cli bridge inspect csv examples/bridge/synchronized.csv
onm-cli bridge convert tsv examples/bridge/measurement.tsv onm measurement.onm
onm-cli check measurement.onm
onm-cli run measurement.onm
onm-cli bridge convert onm measurement.onm csv readings.csv
```

## TDMS · Optional Python adapter

Python、NumPy、npTDMS は ZIP に同梱していない。専用環境で必要な場合だけ導入する。Python 3.12、NumPy 2.3.5、npTDMS 1.14.0 で検証した。

```sh
python -m pip install numpy==2.3.5 npTDMS==1.14.0
python tools/onm_tdms.py examples/bridge/typed.csv sample.tdms
python tools/onm_tdms.py sample.tdms sample.csv
onm-cli bridge convert csv sample.csv onm sample.onm
onm-cli bridge convert onm sample.onm csv restored.csv
python tools/onm_tdms.py restored.csv restored.tdms
```

TDMS のグループ名、端子名、unit_string、対応数値型、wf_increment、wf_start_offset、任意の wf_start_time を対象にする。読み込み時の wf_increment は必須。書き込みは等間隔で 2 点以上のチャンネル限定。非対応型、スケーリング付きデータ、不完全なセグメントなどは中止する。時刻間隔は浮動小数点で変換する。グループやファイルの独自プロパティ、独自のチャンネル属性、セグメント構成は移行対象外。元データを残し、別ファイルで検証する。

This optional adapter handles a numeric waveform subset only. Keep originals. Tested against synthetic fixtures using npTDMS. Interoperability with an installed LabVIEW system remains unverified. See the npTDMS guides for [reading](https://nptdms.readthedocs.io/en/stable/reading.html) and [writing](https://nptdms.readthedocs.io/en/stable/writing.html).
