# 11GI　For 作成と同時に反復履歴を表示 / Create a For loop with its history

メインで加算器などを選び、For で囲むときに「反復ごとの値を配列で表示」を選べます。既定ではオフです。オンにすると、反復ごとに更新した値を集めるノードと表示器を合わせて作成します。取り消しは 1 回です。0 回では最終値は初期値、履歴は空配列です。While の作成時も上限に全角数字を入力できます。

When wrapping a selection in Main, select Display values by iteration as an array. This optional setting adds the history and indicator in the same undo step as the For loop. Zero iterations return the seed and an empty history. The While limit now accepts full-width decimal digits too.

## シナリオ 12.3 のループ操作 / Scenario 12.3 loop workflow

空白の配線図から定数を 2 個、加算器、表示器を配置し、操作パネルで 2 と 1 を入力して配線しました。For で 3 回反復すると最終値 5、履歴 [3, 4, 5] となりました。元の加算器に戻して比較器を加え、While では初回の 3 > 2 で停止しました。上限は 4 回です。既存の履歴ボタンを使う経路と、作成時のチェック欄を使う経路を別々に自動試験しています。

Offline Chromium, Linux, Japanese and English. The blank-canvas test exercises the original history button with 2 + 1, three For passes and a While that stops on the first pass. Separate tests cover the new option. Experienced-user visual acceptance, native IME and the case portion of the scenario remain separate.

| 配線図 / Diagram | 日本語 | English |
|---|---|---|
| For | [最終値と履歴](audit/phase11gi/for-ja.png) | [Final and history](audit/phase11gi/for-en.png) |
| While | [初回停止](audit/phase11gi/while-ja.png) | [First-pass stop](audit/phase11gi/while-en.png) |
