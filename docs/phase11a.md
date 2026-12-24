# 11A　状態保持サブグラフ / Stateful subgraphs

## 積算を試す

1. `python3 editor/build.py` で作成した `target/ONM-Phase11DF.html` を開き、例から **accumulator** を選択する。通常の実行では1回加算した結果が 1 になる。
2. **状態** を開き、サブグラフ「積算」を選ぶ。初期値 0 で「読出 → サブグラフ実行 → 初期化」を実行すると、値は 0 → 1 → 0 になる。操作を追加し、サブグラフ実行の引数を `[2]` にすると 2 を加算できる。
3. 同じ値を設定すると版だけが進む。変更イベントの欄に番号が付くのは値が変わったときだけ。読出ではどちらも変化しない。

CLI では次の例をリポジトリのルートから実行できる。

```sh
cargo run --locked -p onm-cli -- --lang ja state run examples/state/accumulator.onm examples/state/steps.json
```

| 操作 / Operation | 値 / Value | 版 / Revision | 通知 / Change |
|---|---:|---:|---|
| set [10] | 10 | 1 | ✓ |
| apply [2] | 12 | 2 | ✓ |
| apply [] | 13 | 3 | ✓ |
| set [13] | 13 | 4 | — |
| read | 13 | 4 | — |
| reset | 0 | 5 | ✓ |
| read | 0 | 5 | — |

[操作例](../examples/state/steps.json)でインスタンス、初期値、1〜256 件の操作を指定する。第1入力と主出力は初期値と同じ型にする。追加引数を省略する場合、対応する入力に既定値が必要。操作失敗時はその更新を破棄し、CLI は 0 始まりの操作位置と診断を返す。操作列の途中結果は出力しない。状態は実行ごとに独立し、プロジェクトやディスクには保存されない。

## Try the accumulator

Build with `python3 editor/build.py`, open `target/ONM-Phase11DF.html`, choose **accumulator**, then open **State**. The main graph shows a single increment when run normally. Start at zero and run Read, Apply and Reset to see 0, 1 and 0. Use the command above with `--lang en` to reproduce the table. The sample [transition](../examples/state/accumulator.onm) adds a delta to the previous value. Its default delta is one.

The first parameter receives the current value. Its type and the main output type must match the initial value. Supply extra arguments as a JSON array. Each run starts fresh and accepts 1–256 operations. A failed operation leaves its slot unchanged. The command returns a diagnostic with a zero-based step index instead of a partial trace. The editor and CLI never persist state between runs.

## エンジン / Engine

- `StateSession::invoke_with_ports` は確定した次状態と公開ポートの値を返す。グラフ ID・版・インスタンスごとに分離。履歴の初期列は `StateRun::define_with_history` で古い順に渡す。履歴不足は欠損。初期化時は初期列を含む履歴を空にする。状態ごとの動的バッファ上限は 64 MiB。
- `EventBus` は発行時の購読先へ登録順に同期配送する。配送中の登録変更は次の発行に適用。再帰通知を拒否し、抑止範囲を抜けると元に戻す。
- 入力処理は IME の確定先を元の編集欄に限定する。終了要求と待機の個別解除は Rust API で提供する。Windows 実機の日本語 IME は別途検証が必要。

Each instance is keyed by graph ID, version and instance ID. The Rust API exposes additional output ports, seeded history (oldest first) and targeted cancellation. A slot retains up to 64 MiB of dynamic buffers. Reset clears history, including seeds. Subscribers receive a synchronous snapshot in registration order. Recursive notifications are rejected. The editor protects the original IME target. Automated Chromium tests do not certify a Windows IME.
