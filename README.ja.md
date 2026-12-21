# Open Node Master（ONM・仮称）

**[フェーズ11K　同期収録](docs/phase11k.md)**　出力と画像の対応、期限切れ、再トリガを模擬計測で試せます。

**[フェーズ11H　波形と周波数変換](docs/phase11h.md)**　標本を時間軸に表示し、FFT と逆変換の誤差を確認できます。

**[フェーズ11G　CSV 列の平均](docs/phase11g.md)**　単表の列平均と複数表の行別平均を日英画面と CLI で計算できます。

**[フェーズ11F　購読イベントの待機](docs/phase11f.md)**　状態保持サブグラフの更新と期限切れを Rust で試せます。

**[フェーズ11E　配線経路と注釈](docs/phase11e.md)**　グラフごとに中継点と注釈を保存できます。

**[フェーズ11D　列挙選択と列挙分岐](docs/phase11d.md)**　項目 ID を保持して日本語名を変更。複数ノードの左揃えにも対応。

**[フェーズ11C　複数エラーの表示](docs/phase11c.md)**　通常処理と後始末で発生したエラーを呼出経路付きで確認。

**[フェーズ11A　状態保持サブグラフ](docs/phase11a.md)**　状態の版と変更イベントを確認する積算例、IME入力の保護。

**[フェーズ10.9　周期実行とジッター](docs/phase109.md)**　待機方式の比較、並列ループの実測、CSVのグラフ表示。

**[フェーズ10.8　並列処理と同期](docs/phase108.md)**　生産者・消費者と同期モニターの配線例、表示と記録を分離した模擬収録。

**[フェーズ10.7　数値型と型変換](docs/phase107.md)**　整数8種類、単精度・倍精度、型変換、計測データの精度保持。

**[フェーズ10.6　点検後の修正](docs/phase106.md)**　同期収録、配列のサブグラフ入力、内部配線の複製、整数の精度を修正。

**[フェーズ10.5　実装点検](docs/audit/phase105/README.md)**　454件の要求別判定と修正候補、再現手順。

**[フェーズ10 計測データの移行](docs/phase10.md)**　Bridge で CSV・TSV を配線図に変換し、移行候補を確認できます。

**[フェーズ9.5の同期収録](docs/phase95.md)**　synchronized を実行すると、模擬波形を確認して CSV を保存できます。

**[フェーズ9の模擬計測](docs/phase9.md)**　DAQ 画面でトリガや期限を試し、収録結果を配線図に挿入できます。

**[フェーズ8の拡張部品と SDK](docs/phase8.md)**　自作サブグラフを部品化し、入出力を確認して別のプロジェクトに挿入できます。

**[フェーズ7.5の変換例](docs/phase75.md)**　日英の「変換」画面で加算ループ、日本語の文字列分岐、配列、複数の戻り値など14種類を試せます。

**[フェーズ7のコード変換](docs/phase7.md)**　「変換」で Python・Rust の小さな計算関数をサブグラフとして取り込み、対応する配線図からコードを書き出せます。

**[フェーズ6のMCP連携](docs/mcp.md)**　日英の設定画面とローカルサーバーを追加しました。保存済みのプロジェクトを指定し、読取、編集、実行を個別に許可します。

**[フェーズ5のデバッグ手順](docs/phase5.md)**　日英の配線図で停止点を設定し、サブグラフへのステップイン、配線の値と実行時間の確認ができます。デバッグには WebAssembly JSPI 対応ブラウザーを使います。実機制御は未実装です。

LabVIEWユーザーが移行しやすく、ノード・テキストコード・AIを相互に利用できる独立した開発環境を目指す。研究・計測・機器制御にも一般的な開発にも利用できるよう、Rustを中心に設計する。

[フェーズ2.5の実行方法と4例](docs/phase25.md) ・ [温度判定のサブグラフ](examples/phase25/inspection.onm)

## 確定した方針

- 初版から日本語と英語の両方に対応する。画面・検索・診断を日英で提供し、言語を切り替えてもUTF-8のプロジェクトデータとIDを維持する。
- Rust主体。必要な部分のみ他言語・外部SDKを利用する。
- Windows、macOS、Linux、iOS/iPadOS、Androidを目標とし、Webも検討する。
- GUI候補はDioxus。試作で操作性・描画速度・移植性を検証し、必要ならwgpuを検討する。
- GUI、CLI、MCP Server/Client、実行エンジン、共通IRを分離する。
- データフロー・自動並列実行・明示的な実行順序を扱う。
- `.onm`（UTF-8 JSON）、永続ID、JSON Schema、バージョン管理、GUI配置と処理の分離。
- テキストコードとの相互変換。Rust・Pythonを優先し、C/C++/C#等を段階追加。
- AIベンダーに依存しないMCP Server/Client。AI必須ではない。機器操作・実行は権限を分離する。
- GitHub Public、Codespaces、Codex Cloud等のAI、GitHub Actionsによる開発基盤。
- 本体は MIT OR Apache-2.0。公式配布は無償を方針とし、商用利用・別ブランドでの再配布は各ライセンスの条件に従い許可する。名称とロゴ等は別規定。
- 独自の実装・UI・設計とする。既存製品のコードや画像を複製しない。

## 開発

```sh
cargo test --workspace --locked
cargo run --locked -p onm-cli -- --jobs 4 --trace run examples/bilingual.onm
```

[実行例とファイル仕様](docs/phase2.md)

[Architecture](docs/architecture.md) / [保存形式](docs/file-format.md) / [言語変換](docs/conversion.md) / [MCP](docs/mcp.md) / [ロードマップ](docs/roadmap.md) / [開発環境](docs/development.md)
