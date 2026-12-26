# Phase 8 · 拡張部品と SDK / Plugins and SDK

## まず試す

1. `ONM-Phase11GX.html` を開き、画面上部の「拡張」から「サンプルを確認」を選ぶ。
2. 「倍率補正」(`lab.gain` 版 1) の入力と出力が number であることを確認し、「登録」する。初期状態は無効。
3. 「有効化」し、引数に `[20]` を指定して「挿入」する。メインに定数、呼び出し、表示が加わる。「実行」で新しい表示に 42 が出る。
4. 保存した .onm は部品の定義を含む。登録解除やページの再読み込み後も実行できる。入力定数や配線は通常どおり編集できる。

日本語の分岐を試すには、ZIP 内の `examples/plugins/command.onmp` を「拡張」から読み込む。引数が `["開始"]` なら 1、`["停止"]` なら 2、それ以外の文字列なら 0 が返る。

自作部品は「拡張」でサブグラフを選択し、ID、版、日本語名、英語名を指定して作成する。入口から参照する定義だけを収録する。ループ本体や順次領域の後処理も対象になる。メインの作業内容と画面配置は含めない。配布前に定数やラベルに私的な情報がないか確認する。

## Try the editor

Open `ONM-Phase11GX.html`, switch to English and choose **Plugins → Inspect sample → Register**.
Enable Gain, enter `[20]`, insert and run. The new display shows 42. To share a graph, select a subgraph in Plugins, supply an ID, version and both names, then build and download it. Check constants and labels before sharing. The package includes the entry and its dependencies, including cleanup handlers.

The catalog lasts for this page. Opening another project clears all grants. Enable one version per ID at a time. Insertion copies definitions into the project. Disabling or removing a package leaves existing copies intact. Replacing a package does not upgrade earlier copies.

## CLI

Run the following from the repository or extracted directory with the CLI on PATH. On Windows use `.\onm-cli.exe` in PowerShell and on Linux use `./linux-x86_64/onm-cli` if needed. Each destination must be new.

```sh
onm-cli plugin inspect examples/plugins/gain.onmp
onm-cli plugin run examples/plugins/gain.onmp '[20]' --allow-pure
onm-cli plugin build python examples/conversion/gain.py demo.gain 1 倍率補正 Gain gain.onmp
onm-cli plugin build rust examples/conversion/gain.rs demo.rust 1 補正 Correction rust.onmp
onm-cli plugin pack examples/phase25/calibration.onm pressure 2 demo.pressure 1 圧力 Pressure p.onmp
onm-cli plugin run p.onmp '[12.5]' --allow-pure
onm-cli plugin insert p.onmp examples/phase25/calibration.onm '[12.5]' linked.onm --allow-pure
```

`pack` の pressure 2 は参照元の定義と版、demo.pressure 1 は配布用の ID と版。校正結果は 50。引数は既定値のある端子も含めて全入力を順番に並べた JSON 配列。挿入と実行は別に許可する。検査、登録、変換、挿入ではグラフを実行しない。
The entry version and package version are independent. Pass every argument in port order, including ports with defaults. The pressure example returns 50. Each insert or run needs its own grant. Inspection, registration, conversion and insertion do not run the graph.

## Python / Rust

Python 3.9+ の標準ライブラリを使う。展開先を専用の作業場所にし、信頼できる CLI の絶対パスを指定する。
Run this Python example from the extracted directory using a trusted local CLI.

```python
import os
from pathlib import Path
from tools.onm_sdk import Sdk, call_python

root = Path.cwd()
cli = root / ("onm-cli.exe" if os.name == "nt" else "linux-x86_64/onm-cli")
sdk = Sdk(cli, root, lang="ja")
print(sdk.inspect("examples/plugins/gain.onmp"))
print(sdk.run("examples/plugins/gain.onmp", [20], allow_run=True))  # result = 42
print(call_python("double_i32", [4], allow_python=True))  # 8
```

Rust の [実例](../crates/onm-sdk/examples/gain.rs) はリポジトリで以下を実行する。
From a source checkout, the first command inspects the fixture and the second executes it.

```sh
cargo run --locked -p onm-sdk --example gain
cargo run --locked -p onm-sdk --example gain -- --allow-pure
```

## 形式と制限 / Format and limits

- SDK 1 の .onmp は UTF-8 JSON、最大 1 MiB。ID は英小文字、数字、ピリオド、ハイフン、下線の計 1〜64 字。版は正の u32。日英の名称を両方指定する。重複キー、未知の権限、欠落した依存、到達しない定義を拒否する。既存の .onm v2 形式を維持する。
- The manifest carries `sdk`, `id`, `version`, `ja`, `en`, `permissions` (exactly `["pure"]`), `entry` and a v2 `project`. The signature is derived from the graph. Qualified definitions use `sdk:<id>@<version>:<local>`. Conflicting definitions fail insertion. Names and versions do not verify authorship.
- `build` は [フェーズ7.5の限定構文](phase75.md) を ONM に変換する。数値は f64 で、固定幅整数の引数を必要とする入口は対象外。任意のスクリプトや共有ライブラリの読み込みには対応しない。CLI の部品実行はノード境界で 10 秒の期限を検査する。
- Conversion parses supported functions without executing source. Pure packages cannot launch Python or access devices. The CLI checks its ten-second run deadline between nodes. The Python CLI wrapper uses a 30-second subprocess timeout. Use a private directory to avoid concurrent file replacement.
- `call_python` はホスト側専用。毎回の明示許可後、現在の Python を `-I -S` で起動する。固定の double_i32、sqrt、hypot に限り、標準入力で引数を渡す。期限は既定 5 秒、上限 10 秒。OS レベルの隔離は未実装。環境台帳は申告された版とパスの照合のみで、呼び出し先の切り替えには未接続。
- The Python helper runs only the three built-in adapters under the current trusted interpreter, with a separate grant and process per call. This provides no OS sandbox. The Rust environment registry only matches declared metadata. Device adapters check capabilities and expiring grants against a mock. Physical device tests belong to Phase 9.
