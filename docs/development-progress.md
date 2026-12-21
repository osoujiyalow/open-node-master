# 開発記録 / Development progress

## 11A　実行ごとの状態管理 / Run-local state

10.9 を起点に、[正式要求](requirements/operation-specs.md)の VAR-001〜009 に共通するエンジン API を追加。既存の .onm 形式とエディターに変更はない。ロードマップの各 OS での動作確認は引き続き独立して実施する。

- [StateRun](../crates/onm-engine/src/state.rs) を実行ごとに作り、開始前に define で型・初期値・履歴長を登録する。bind は指定した範囲だけを検索する。共有状態も実行終了時に破棄する。
- set は版が一致した場合だけ確定する。update は一つの状態をロックして計算し、成功した値だけを履歴に反映する。コールバックは純粋な計算に限定する。同一スレッドでの再入を拒否する。別スレッドの状態操作を待つとデッドロックし得る。
- delayed(0) は現在値、履歴不足は None。reset は更新の確定を待って初期値に戻し、履歴を消去して版を進める。retire 後の読書きは拒否する。

Create a StateRun per execution. Define typed slots before starting workers and bind by exact scope. Use set for version-checked writes and update for serialized, pure calculations. Never wait on other state operations inside a callback. Failed updates preserve the last commit. Reset clears history and advances the version. Retiring a slot invalidates outstanding handles.

## 次の作業 / Next steps

1. VAR-007・009 の実行経路に接続し、同じ呼出先への設定・読出・初期化と、並行インスタンスの履歴分離をグラフで検証する。
2. EVT-001〜005 の型付きイベント、購読解除、同値通知の抑止、再帰検出を実装する。続いて EVT-006〜010 と[受入シナリオ](requirements/scenarios.md)を確認する。
3. 日英 UI と日本語 IME の操作を検証する。現段階ではエディターから状態操作を実行できない。

Graph execution, event delivery and bilingual editor integration remain pending. Verify independent subgraph histories, subscription lifetimes and Japanese IME behavior before marking the requirements complete.

## 検証 / Verification

- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo test --workspace --locked

全 237 件成功。うち[状態管理の試験](../crates/onm-engine/tests/state.rs)は 6 件。4 スレッド合計 1,000 回の加算、競合、初期化、失敗時の履歴保持を含む。

All 237 tests passed, including six new state tests. Formatting and Clippy passed.
