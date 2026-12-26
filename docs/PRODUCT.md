# Open Node Master（ONM・仮称）の製品方針

ONM は、研究・計測・機器制御に携わる人や、処理の流れを図で組み立てたい開発者のための独立した開発環境です。LabVIEW 経験者が、見慣れた位置と手順で入力を配置し、処理を配線して、測定値や途中の値を確認できることを目指します。[基本方針](../README.ja.md)に沿い、Rust を中心に開発します。

ONM is an independent visual dataflow environment for measurement, control and general programming. It aims to make familiar LabVIEW workflows accessible in Japanese and English, with optional code and AI integration.

## 優先する作業

[実装順の初期案](requirements/priorities.md)をもとに、使う人の作業を3つに整理しています。

1. **組み立てて確かめる。** 操作パネルと配線図を行き来し、数値演算、ループ、分岐を組み合わせます。型や配線の誤りを見つけ、停止点やプローブで値を追います。
2. **計測して判断する。** CSV や模擬収録のデータを集計し、波形を確認します。収録と表示を分け、停止や失敗の後も資源を解放します。
3. **保存して再利用する。** 処理をサブグラフにまとめ、[UTF-8 の .onm](file-format.md) に保存します。必要に応じて [Rust・Python との変換](conversion.md)や [MCP 連携](mcp.md)を使います。AI の利用は任意です。

## 現在地と仕様判断

[操作パネルと配線図の並列表示](phase11fx.md)、[模擬収録](phase95.md)、[サブグラフのデバッグ](phase11gm.md)は試せます。[正式要求](requirements/operation-specs.md)の454件は採用した仕様の総数です。各機能の実装範囲と制約は[ロードマップ](roadmap.md)から該当する開発記録を確認してください。

- 仕様の変更はプロジェクトオーナーが決めます。判断の根拠は[採用決定](requirements/decisions.md)と正式要求です。既存の調査記録と異なる場合は正式要求を優先します。
- [移行UI要求](requirements/migration-ui.md)に沿って標準画面と操作を近づけ、図柄・コードは独自に作ります。既存 VI の直接読込は未確定です。変換できない処理を黙って置き換えません。
- 読取・編集・実行・機器操作の権限を分けます。模擬試験の結果から実機対応やハードウェアの時間精度を保証しません。

## 受入判定

機能ごとの合格条件と[検証シナリオ](requirements/scenarios.md)を照合します。[日英の受入条件](research/labview/phase16/text.md)に従い、初版から言語を切り替えても配線・ID・結果が変わらないことを確認します。シナリオ11では Windows の日本語 IME で「測定開始」と「停止」の登録、確定・取消、クリック、再読込を確認します。

シナリオ12では、[初期値2に1を3回足して履歴が `[3, 4, 5]` になる操作](phase11gi.md)などを日英で試します。自動試験の結果と、経験者が標準画面で操作場所を見つけられるか、見た目が近いと感じるかの評価は分けて記録します。

[製品の目的](PRODUCT.md) · [設計指針](DESIGN.md) · [安全と権限](SECURITY.md) · [開発手順](development.md)
