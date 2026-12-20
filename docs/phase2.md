# Phase 2　Rustグラフ実行基盤

[Phase 2.5の拡張](phase25.md) にサブグラフ、制御領域と配列の現行仕様を記載する。

Rust stableを導入した環境で、リポジトリ直下から実行する。外部コード、機器、通信を使わずに試せる。入力ファイルを書き換えない。

```sh
cargo run --locked -p onm-cli -- search 加算
cargo run --locked -p onm-cli -- --lang en search NUM-002
cargo run --locked -p onm-cli -- check examples/bilingual.onm
cargo run --locked -p onm-cli -- --jobs 4 --trace run examples/bilingual.onm
cargo run --locked -p onm-cli -- --lang en run examples/temperature.onm
```

## 結果の読み方

[日英サンプル](../examples/bilingual.onm) では、操作名「測定開始」に対して20を選び、2倍して2を加える。同じ操作名から独立にスカラー数とUTF-8バイト数も求める。標準出力は表示ノードIDをキーにしたJSONになる。

```json
{"show_bytes":12.0,"show_length":4.0,"show_value":42.0}
```

言語設定を英語にしても値は変わらない。ファイルを複製し、command の定数だけを Start に変えると両方の長さが5になり、計算結果は42のまま。校正では22、未知の文字列では既定値0を経て2になる。文字列ケースは値選択だけを実装しており、任意の処理領域を起動する機能は未実装。

[温度サンプル](../examples/temperature.onm) は模擬入力275 mVを10 mV/°Cで割り、27.5 °Cとしきい値25 °C超の判定 true を返す。実機への接続は行わない。

## ファイルと実行契約

- 暫定形式はUTF-8 JSON、schema_version は1。graph.nodes にノードを列挙し、layout は任意の配置用オブジェクトとして実行対象から外す。正式な保存・移行設計はフェーズ4で行う。以前の試作ファイルとの互換性は未保証。
- 各ノードは空白だけではない一意の文字列 id と演算 op を持つ。任意の label は表示用。inputs は入力ポート順に並べた出力元ID列。after は値を受け取らず完了だけを待つID列。双方を含めて循環を検査する。現在は各ノード1出力で、端子や辺の独立IDは未導入。
- constant は有限な f64、真偽値、UTF-8文字列を供給する。整数専用型は未実装で、正確な大整数の処理には使えない。add、multiply、divide、greater は数値2個を受け取る。ゼロ除算と非有限の演算結果はエラー。
- concat は文字列2個を連結し、length と byte_length は各長さを数値で返す。文字数はUnicodeスカラー単位。case は文字列入力を arms のキーと正規化なしで照合し、未一致なら default を返す。全候補は同型が必須。display は値をそのまま後続にも渡す。
- check は読込・型・依存検査までを行う。ゼロ除算などの実行時エラーは run で検出する。未対応の演算や未知の意味フィールドを拒否する。失敗時は標準エラーに固定コード、日英いずれかの説明、該当時はノードIDを出し、終了コード2を返す。部分結果は公開しない。
- 既定は日本語、1並列。--jobs は1〜64。依存段階ごとに合流し、同じ段階の結果と失敗はID順に確定する。段階が異なると独立な枝も前の段階全体を待つ。短い計算ではスレッド生成の負荷が勝る場合がある。
- --trace は段階、ノードID、各評価時間を標準エラーに出す。総時間は検証後から出力収集まで。計測は単調時計による観測でハードウェア時刻の保証はない。
- CLIの入力上限は8 MiB。単一文字列結果は16 MiB、全ノードの文字列結果合計は64 MiB。プロセス全体のメモリ上限ではない。

## English quick reference

Run the commands above from the workspace root. Use `--lang en` before the command for English help and diagnostics. Search accepts Japanese, English and feature IDs. The language option never translates case keys, user labels or node IDs. Both sample files are UTF-8.

Check validates the graph without executing it. Run evaluates only built-in operations. The bilingual example returns 42, four Unicode scalars and twelve UTF-8 bytes. The temperature example returns 27.5 and true. JSON results go to stdout, timings and diagnostics to stderr. The file format is experimental. GUI editing, IME handling, subgraph calls and physical I/O are outside this build.
