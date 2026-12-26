# 11HN　パレットからループの枠を描く / Draw a loop from the palette

[練習用の配線図](audit/phase11hn/start.onm)を開くと、初期値 2 に 1 を足した結果は 3 です。次の手順で同じ加算器を繰り返し使います。

1. 配線図の空白を右クリックし、検索欄の下で **For で囲む** を選びます。
2. 空白からドラッグし、「次の値」の加算器だけを枠に入れます。完全に入ったノードが対象です。Shift キーは不要です。
3. 初期値に `initial` を選び、回数を直接 3 と入力して、反復履歴を追加します。作成して実行すると、最終値は 5、履歴は `[3, 4, 5]` になります。[作成後の例](audit/phase11hn/for.onm)も開けます。
4. 1回取り消すと元の配線図に戻ります。今度は **While で囲む** で「次の値」と「完了」の両方を囲みます。初期値を `initial`、停止条件を `done`、上限を 4 として実行すると、3回目で 4 を超えて 5 で止まります。

枠を描く前または途中で Esc を押すと取り消せます。設定画面で取り消した場合も、元の選択と履歴を維持します。通常の For・While の配置や、選択後に右クリックして囲む方法も使えます。囲める範囲には既存の型・配線制約が適用されます。

| 手順 | 日本語 | English |
|---|---|---|
| パレット | [選択](audit/phase11hn/palette-ja.png) | [Palette](audit/phase11hn/palette-en.png) |
| For | [加算器だけを囲む](audit/phase11hn/for_loop-ja.png) | [Draw For](audit/phase11hn/for_loop-en.png) |
| While | [比較も囲む](audit/phase11hn/while_loop-ja.png) | [Draw While](audit/phase11hn/while_loop-en.png) |
| For の結果 | [実行と履歴](audit/phase11hn/done-ja.png) | [Result](audit/phase11hn/done-en.png) |

Right-click empty diagram space. Choose **Draw For loop** or **Draw While loop**, then drag from empty space around the operations. Only fully enclosed nodes are included. Confirm the feedback input and count or stop condition. Escape cancels the gesture. Undo restores the original graph in one step.

[日英の試験](../editor/test_draw_loop.py)は ONM の画面と実行結果を確認します。[移行UI要求](requirements/migration-ui.md)の経験者による外観・操作の評価は未実施です。
