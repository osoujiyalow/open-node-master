# 基本設計

[Phase 2.5の拡張](phase25.md) にサブグラフ、制御領域と配列の現行仕様を記載する。

実装範囲は [Phase 2](phase2.md) を参照。以下は将来の構成も含む。

## 層構造

```text
Editor / CLI / MCP / Import & Export adapters
                    |
                Core API
                    |
              Typed Graph IR
                    |
             Execution Engine
                    |
   Device / Language / Platform adapters
```

- データ型、ID、グラフ構造と検証はcore/IRの責務。
- 実行エンジンは画面を意識せず、CLIからも利用可能にする。GUIやMCPの直接依存を禁止する。
- DioxusをGUI第一候補とし、パン・ズーム・配線・選択・ドラッグ・大規模グラフを試作検証する。必要に応じwgpu検討。フレームワークをこの段階では依存関係に追加しない。
- プラットフォーム固有ドライバはアダプタ化。NI-DAQmx、Thorlabs Kinesis、カメラSDK、USB、シリアル、TCP/IP、Modbus等は将来の候補。各SDKのライセンス・OS要件に従う。
- 操作パネル、波形、画像、状態、エラー、実行時間、ループ周期、デバッグ、ボトルネック可視化を段階実装する。
- LabVIEWデータ交換はファイル・通信・Bridgeから開始。既存VI直接インポートは未確定。

## 実行モデル

1. データフロー：入力が揃ったノードが実行可能になる。
2. 独立した処理は並列実行可能とする。
3. 順次実行領域と明示制御エッジ（完了依存）を設け、必要な処理順序を指定する。
4. ループ・分岐は明示的な制御領域と状態を持たせる。任意の循環配線を実行可能とは扱わない。
5. 外部リソースの競合、状態の共有、エラー伝搬、キャンセル、停止の動作をIRとエンジンで定義する。
6. ソフトウェアスケジューリングの順序とハードウェアタイミング保証は区別する。実機向け実行は別途許可・検証する。

Phase 1で型・ポート・制御領域・効果（副作用）・エラー・サブグラフの形式をテストとともに定める。初期は小さな逐次スケジューラで意味を確認し、並列実装を段階導入する。

## 将来のcrates構成（案）

`onm-core`, `onm-ir`, `onm-engine`, `onm-editor`, `onm-project`, `onm-cli`, `onm-importer`, `onm-exporter`, `onm-mcp-server`, `onm-mcp-client`, `onm-sdk`, `onm-labview-bridge`.

Phase 2はcore、engine、CLIの3つ。未実装機能を空crateとして量産しない。
