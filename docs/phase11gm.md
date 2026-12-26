# 11GM　空白からサブグラフ作成とデバッグを検証 / From a blank diagram to debugging a subgraph

配線図と端子ヘルプに合わせ、ウォッチでも最初の入力を 1 と表示します。停止条件式は従来の 0 始まりです。ウォッチの入力にポインターを合わせると条件式で使う番号を確認できます。抽出時の配線元 ID とラベルが同じ場合は端子説明に一度だけ表示します。

The watch pane numbers inputs from 1 to match the diagram and port help. Existing breakpoint expressions still use zero-based indices. Hover over a watched input for its expression index. Extracted pins omit redundant source labels.

## シナリオ 12.4 / Scenario 12.4

Linux のオフライン Chromium で空の文書から定数 40 と 2、加算、表示器を配置し、接続しました。加算を選んで右クリックから部品化し、端子の対応を確認後にダブルクリックで開きます。親子に同じローカル ID があっても個別に停止点を設定できます。プローブは内部の第 1 入力で 40、呼出元の出力で 42 を示しました。デバッグ操作で文書と取り消し履歴が変化しないことを確認しています。

The bilingual browser test wires 40 + 2, extracts a reusable graph and opens it from the call. Independent breakpoints distinguish identical local IDs in the two scopes. The inner input probe reads 40 and the caller output reads 42 after stepping out. The document and undo history stay unchanged. User familiarity and native IME testing remain open.

| 場面 / Step | 日本語 | English |
|---|---|---|
| 端子の対応 / Mapping | [端子ヘルプ](audit/phase11gm/ports-ja.png) | [Port help](audit/phase11gm/ports-en.png) |
| 定義内 / Inside | [内部入力](audit/phase11gm/body-ja.png) | [Input](audit/phase11gm/body-en.png) |
| 復帰後 / After return | [出力](audit/phase11gm/caller-ja.png) | [Output](audit/phase11gm/caller-en.png) |
