# 11GK　ケース検索と文字列分岐 / Search for a case or a wired text branch

左側の一覧や配線図の右クリックで「ケース」「ケースストラクチャー」「Case Structure」を検索できます。Enter では通常のケースを配置します。文字列から処理を分ける動作を試すには「文字列分岐」の「配線済みの例」を選びます。入力・分岐・表示器が接続された状態で追加されます。

操作パネルで「測定開始」または「Start」を入力して適用・実行すると 1、「停止」または「Stop」では 0 を表示します。配線図で展開して表示する分岐先は確認用です。実行時には配線された入力を使います。検索では全角英数字や連続した空白も受け付けます。実行時のキーは元の文字列のまま照合します。

Search either palette for Case Structure or ケースストラクチャー. Enter places a regular case. Choose Text branch with the Wired example caption to add an input, a branch and an indicator connected together.

Apply and run with 測定開始 or Start for 1, 停止 or Stop for 0. The preview is independent of the wired key used during execution. The palette accepts full-width search terms and repeated spaces. Runtime keys retain their exact text.

## シナリオ 12.3 のケース操作 / Scenario 12.3 case workflow

日英のオフライン Chromium で、空の文書からの検索、変換直後のクリック、上記 4 つの入力、UTF-8 保存と別言語での再読込を確認しました。変換試験には Chromium の CDP を使いました。実機の日本語 IME と経験者による表示評価は未確認です。

Offline tests cover both languages, placement after composition, preview versus execution, four inputs and UTF-8 reload in the other language. Chromium CDP simulates composition. Native IME behavior and experienced-user visual acceptance remain unverified.

[日本語の画面](audit/phase11gk/case-ja.png)では「停止」を確認中も入力は「測定開始」のままで、実行結果は 1 です。[English diagram](audit/phase11gk/case-en.png) shows the same preview and result.
