# 11DH　対象環境ごとの実行計画 / Target-specific execution plans (IDE-003)

対象を指定してプロジェクトを検証し、その都度実行順を組み立てます。グラフの実行、収録の開始、機器への書き込みは行いません。ファイルは変更しません。

```sh
onm-cli --lang ja plan-target compute examples/daq/synchronized.onm
onm-cli --lang en plan-target mock examples/daq/synchronized.onm
```

- `compute` は収録なしの計算環境です。この例では `source0` と `source1` の `acquire` を未対応として報告します。
- `mock` は模擬収録に対応した環境です。メインと各サブグラフについて、依存関係による実行段階をノード ID で表示します。同じ段階の並びは実行時刻を保証しません。

JSON の `unsupported` が空かどうかで対象への適合を判定してください。未対応ノードがあれば計画の一部だけを返すことはせず、`graphs` を空にします。未知の対象やグラフのエラーは診断と非ゼロ終了で報告します。

Each invocation validates the project and builds a fresh schedule without executing nodes, starting acquisition, writing to devices or modifying the document.

- `compute` excludes acquisition. The example identifies both source0 and source1 as unsupported.
- `mock` supports simulated acquisition. Graphs are grouped by main or versioned definition. Each level contains node IDs grouped by dependencies, with no timing guarantee.

Check the JSON unsupported list for compatibility. A valid but incompatible project yields a successful report with no partial graphs. Unknown targets and invalid graphs produce a diagnostic and a nonzero exit code.

## 検証 / Verification

`cargo test --locked -p onm-cli --test plan_target` and `cargo test --locked -p onm-sdk target_plan`
