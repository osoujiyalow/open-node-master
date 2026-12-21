# 11C　複数エラーの表示 / Multiple diagnostics

## 試し方

[失敗を再現するサンプル](fixtures/cleanup-failure.onm)をエディターで開き、実行する。この例は計算だけで通常処理と後始末の失敗を再現する。機器への接続はない。同じエラーコードでも呼び出し元の違いから、どの処理で失敗したか分かる。

```text
主原因 [DIV_ZERO] ゼロで除算できません。 "run[0]/処理@1/ratio"
関連原因 [DIV_ZERO] ゼロで除算できません。 "run[cleanup]/解放@1/ratio"
```

CLI から試す場合は次のコマンドを実行する。意図的に失敗する例なので終了コードは 2 になる。診断は標準エラー出力に表示され、標準出力に途中結果は残らない。

```sh
cargo run --locked -p onm-cli -- --lang ja run docs/fixtures/cleanup-failure.onm
```

## How to reproduce

Open [the failing example](fixtures/cleanup-failure.onm) in the editor and run it, or use the command above with `--lang en`. Both the main step and its cleanup divide by zero. No device is involved. The CLI exits with status 2, writes diagnostics to stderr and returns no partial output on stdout.

```text
Primary [DIV_ZERO] Division by zero. "run[0]/処理@1/ratio"
Related [DIV_ZERO] Division by zero. "run[cleanup]/解放@1/ratio"
```

## 順序と範囲 / Ordering and scope

- 明示的な診断入力列は [11B](phase11b.md) の `Failures::merge_indexed` で入力順に統合し、同じ発生 ID の重複を取り除く。
- グラフで同じ段階の独立した純粋演算には相互の入力順がない。既存の実行計画のノード ID 順で報告し、保存時の並べ替え、ワーカー数、完了順に左右されない。
- 失敗後は後続の通常ステップを開始しない。後始末にも失敗した場合は元の失敗を先に表示する。後始末だけの失敗も主原因にできる。
- 複数件の収集は同一段階が純粋演算だけの場合と、後始末中の失敗に対応。制御構造などが混在する段階では通常処理の最初の失敗で止まる。デバッガと既存の Rust API は従来どおり単一診断を返す。
- 詳細は Rust の `run_project_detailed` で取得できる。CLI とエディターの複数行表示は 64 KiB 以内で、残りの件数を示す。1,024 バイトを超える長い経路は中間を省略する。

Explicit error inputs merge in input order by occurrence ID. Independent nodes in a pure level follow the stable scheduler order by node ID, even after saving and reopening. Normal sequence steps stop on failure. Cleanup still runs and its failures follow the original cause. If only cleanup fails, it supplies the primary error.

Use `run_project_detailed` for all collected failures. Mixed levels stop at the first ordinary failure. The debugger and legacy Rust API still return a single diagnostic. Multi-error messages in the CLI and editor abbreviate paths over 1,024 bytes and report omitted rows when the 64 KiB display budget is reached.
