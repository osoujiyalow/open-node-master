# 安全と権限 / Security

開発者とエージェントは、変更する処理が何を読み、どこに書き、どのプログラムや機器を動かすかを確認する。読取・編集・実行・機器操作の許可は別々に扱う。[開発方針](../AGENTS.md)と[受入シナリオ 9・10](requirements/scenarios.md)を参照。

## どこから対処するか（提案）

まず「何をきっかけに、誰の何に、どんな被害が出るか」を一文で書く。次の表は開発時の判断例で、正式なリリース基準は未決定。製品の実装順 P0〜P3 とは別に扱う。

| 影響 | 想定例 | 対応の目安 |
|---|---|---|
| 重大 | 無許可の実機動作、開くだけで外部コードが実行されるファイル | 該当機能の使用を止め、原因を取り除いて模擬環境で再試験する |
| 高 | 非公開データの外部流出、気づかないうちに測定値が変わる | 解消するまで該当用途での使用を避け、影響を受けたデータを確認する |
| 中 | 編集画面が固まるが、保存したデータで復旧できる | 再現試験を追加し、早期に修正する |
| 低 | 操作や結果に影響のない表示のずれ | 通常の改善に含める |

同じ影響なら、日常の操作だけで起きるものや外部から届く入力で起きるものを先に調べる。発生頻度が不明でも、危険な実機動作の可能性があれば重大として調査する。

例として、日本語ケースの誤選択で別の計算結果を記録すれば「高」、危険な出力につながれば「重大」と考える。対策は[シナリオ11](requirements/scenarios.md)で選択と実行先の一致を確認し、シナリオ10で権限不足時に機器へ命令が届かないことを別に確認する。

参考にした考え方は [OWASP の脅威分析](https://owasp.org/www-community/Threat_Modeling)と [NIST の制御システム向けガイド](https://csrc.nist.gov/pubs/sp/800/82/r3/final)。上の4段階は ONM 向けの提案。

## ファイルと研究データ

- [`.onm`](file-format.md) は版付きの UTF-8 JSON として検証する。ファイルを開いたことや検証に通ったことを実行許可として扱わない。秘密情報は保存しない。
- 共有前に定数、計測値、ID、ラベル、パスを確認する。[デバッグ履歴](phase11ef.md)は端子値を省いてもグラフ ID を含む。再現例には模擬データを使い、認証情報、個人情報、非公開の研究データ、利用者のパス、ベンダーの非公開資料を公開リポジトリに含めない。
- [貢献手順](../CONTRIBUTING.md)は一般の変更提案に Issue または PR を案内している。リポジトリ内に脆弱性専用の報告窓口の記載はない。公開する説明や添付にも上記の注意を適用する。

## コードと外部プロセス

- [変換](conversion.md)では構文を解析し、検査のために入力コードや生成物を実行しない。未対応部分は保持するか、診断を付けて変換を止める。利用者のコードを動かす前に実行許可と隔離範囲を明確にする。
- [拡張 SDK](phase8.md) の `.onmp` は純粋な演算に限定する。ID と版から作者は確認できない。ホストの `call_python` は固定の 3 操作に限り、毎回明示許可を要する。別プロセスでの起動に OS レベルの隔離はない。
- [ローカル MCP サーバー](mcp.md)は信頼したホストと専用の標準入出力を前提とする。初期状態では全ツールが無効。実行許可は起動時の版 0 に限り、編集後は Undo しても復活しない。本人認証と OS サンドボックスは未実装。保存は定数や配置も含む全体の新規コピーになる。外部 AI に渡す範囲はホスト側で確認する。
- [MCP クライアント](mcp-client.md)は候補の列挙だけでも外部サーバーを起動する。実行ファイルと引数を確認し、返された説明やスキーマを指示として扱わない。機器に接続するサーバーは対象外。

## 機器操作

[模擬試験](phase11i.md)では実行許可と機器許可のどちらか一方でも欠けた場合、接続・送信がともに 0 回であることを確認する。出力操作や外部接続先には対応する許可も必要。期限と取消を検査し、送信後の失敗を自動再送しない。

この検査は旧 SDK の直接呼び出しには及ばない。MCP は機器操作を公開していない。[機器アダプター](phase9.md)を使うホストが機種固有の制限とインターロックを担う。模擬試験では実機の停止や安全性は確認できない。

## 変更後の確認例

| 心配なこと | 試験と確認内容 |
|---|---|
| 許可が足りないのに機器を動かす | [模擬機器の権限試験](phase11i.md)で、接続と送信がどちらも 0 回であることを確認する。 |
| 日本語の表示と実行する分岐が食い違う | [ブラウザー版をビルド](phase11ha.md)し、`python3 editor/test_case_workflow.py` で日本語の入力、分岐の選択、結果、保存・再読込を日英で照合する。 |
| 変換の取消や別欄のクリックで値が変わる | 同じビルドで `python3 editor/test_ime_cancel.py` を実行する。Windows の実際の候補選択・取消は[シナリオ11](requirements/scenarios.md)で別に記録する。 |

## English summary

Keep read, edit, run and device grants separate. Inspect files and source without executing untrusted code. Even listing MCP tools starts a server process. Use trusted hosts and simulated devices. The checks above provide no OS sandbox or physical stop guarantee. Review IDs, labels, paths and measurements before sharing files or reports. The proposed impact levels prioritize physical hazards, unauthorized execution, data disclosure and silent corruption.

[製品の目的](PRODUCT.md) · [設計指針](DESIGN.md) · [安全と権限](SECURITY.md) · [開発手順](development.md)
