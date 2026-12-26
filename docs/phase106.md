# ONM 10.6　点検後の修正 / Regression fixes

> ここでは10.6時点の動作を記録しています。型を明示した整数は[10.7](phase107.md)から64ビットまで保持できます。
> In 10.7, explicit integer types support up to 64 bits. This report describes 10.6.

[10.5 の点検記録](audit/phase105/README.md)のうち、次の4件を修正した。454件の判定表は点検時の記録として残した。使い方は[同期収録](phase95.md)、[編集操作](phase35.md)、[Bridge](phase10.md)を参照。

| 対象 | 操作と期待結果 |
|---|---|
| DAQ-019 関連 | synchronized の di0 の期限を 51 ms にして記録する。登録順によらず TIMEOUT で正常出力を止める。部分 CSV は ai0 が10点、di0 が5点、最後はどちらも 50 ms。仮想時計は 1 ms ごとに全タスクを確認し、通常の通知は 25 ms ごと、終了時には未通知分も渡す。 |
| ED-020 | synchronized の count だけを右クリックして「サブグラフ化」。収録ノードは外に残し、入力は array を引き継ぐ。保存して再度開いても samples は400。 |
| ED-016 | Ctrl+D で選択内のデータ線と順序線を複製する。選択外との線は引き継がない。入力1が外部、入力2が内部の場合は入力1だけが空く。検証結果を確認し、必要な入力を接続してから実行する。 |
| TYP-001・002・022、ONM-009 関連 | Bridge の CSV・TSV で整数値や整数時刻を f64 で正確に保持できない場合、PRECISION とレコード番号・項目名を表示する。9007199254740993 は拒否し、9007199254740994 は保持する。TDMS 用 Python アダプターでも整数の丸めを検査する。 |

**対象範囲**　小数は引き続き f64 の丸めに従う。汎用の64ビット整数型、見出しなしの測定表、未知の .onm 属性の保持は未対応。実機の停止タイミングはこの模擬試験から判断できない。

## English

Open the generated ONM HTML file and select EN. In synchronized, extracting count preserves the array input and returns 400 samples after reloading. Keep the acquisition node in Main. Ctrl+D copies only internal data and ordering connections. Reconnect missing inputs before running.

With a 51 ms digital deadline, both node orders time out with the last samples at 50 ms (10 analog and 5 digital). This is a virtual device test. The [Bridge](phase10.md) and optional TDMS adapter report PRECISION for integer measurements that would change when stored as f64. Fractional values retain ordinary floating-point rounding. General 64-bit integer support remains pending.

## 回帰試験 / Reproduce

Use the repository root with the Rust toolchain, editor build dependencies, Python Playwright and Chromium. The CLI replay uses temporary files and leaves the original audit results intact.

```sh
cargo test --workspace --locked
cargo build --locked -p onm-cli
python3 docs/audit/phase106/check.py
python3 editor/build.py
python3 editor/test_extract.py
python3 editor/test_workbench.py
python3 editor/test_bridge.py
python3 tools/test_tdms.py
```

The TDMS tests require NumPy and npTDMS. Pass a CLI path to check.py to test a packaged binary.
