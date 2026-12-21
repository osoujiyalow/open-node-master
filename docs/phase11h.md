# 11H　波形と周波数変換 / Waveforms and FFT

## ブラウザーで試す

1. `python3 editor/build.py` で作成した `target/ONM-Phase11AO.html` を開き、画面下部の **波形 FFT** を押す。
2. **波形表示と FFT 往復** を実行する。初期値は Unix 10 秒から 0.25 秒ごとに取った [0, 1, 0, −1]。相対時刻は 0、0.25、0.5、0.75 秒。絶対時刻に切り替えると 10 秒から 10.75 秒になる。
3. 窓を掛けずに順変換し、逆変換した値と元の標本の差を確認する。例の最大複素絶対誤差は 1e−12 以下。表示表は 50 点ずつ切り替えられる。
4. 間隔を 0.5 秒、標本を `[1,null,3]` にすると 10 秒と 11 秒に独立した点が現れる。欠測値をまたぐ線は引かず、周波数変換も行わない。`[]` は軸だけを表示する。間隔 0 は波形の作成時に拒否する。

## CLI

```sh
onm-cli signal examples/signal/roundtrip.json
```

[入力例](../examples/signal/roundtrip.json) の seconds は整数秒を文字列で保持する。nanos は 0〜999999999 の整数。各点の絶対時刻は開始時刻に、個別に最近接偶数丸めした経過ナノ秒を加算する。相対時刻は標本番号と間隔の積。Rust の時刻 API では 1904 年と 1970 年の UTC 基準を指定して変換できる。

この試作の画面と CLI は実数標本 4096 点、JSON 入力 256 KiB まで。FFT の出力順はビン番号順。複素数は [実部, 虚部]。Rust API は複素入力にも対応する。計算画面と実行中のグラフは独立している。実機収録と汎用波形ノードの配線は対象外。

## Try the example

Open **Wave FFT** and choose **Plot and run FFT round trip**. The four samples start at Unix second 10 and use 0.25 s spacing. Relative times are [0, 0.25, 0.5, 0.75]. Switch the axis to absolute time to see 10 through 10.75. The default example uses no window. Expect a maximum complex round-trip error of at most 1e−12.

Try `[1,null,3]` with a 0.5 s interval. The graph shows two isolated points at 10 and 11 seconds. Gaps skip the transform. Empty input draws axes only. Zero spacing fails before the FFT runs.

The CLI uses the same calculation. Whole Unix seconds are strings to preserve precision. Each absolute timestamp adds an independently rounded offset in nanoseconds to the integer start time. Ties round to even. Rust callers can convert between 1904 and 1970 UTC epochs. The panel and CLI accept up to 4096 real samples and 256 KiB of JSON. Bins and reconstructed samples use [real, imaginary] pairs. The Rust API also accepts complex inputs. The panel runs independently of the graph and uses no hardware.
