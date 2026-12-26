# 11FZ　空の文書から加算・分岐・型エラー修正を確認 / Addition, fan-out and type repair

[シナリオ12の手順2](requirements/scenarios.md)をオフラインの Chromium、1600 × 1000、日英両表示で自動試験しました。初期データを注入せず、新規文書からマウスとキーボードで組み立てています。右側の操作ガイドにもパレット、分岐、検証、並べて表示の使い方を追加しました。

| 操作 | 確認した結果 |
|---|---|
| 操作パネルの空白を右クリック | 数値入力2個、文字列入力1個、表示器3個を追加 |
| 配線図で加算器を追加 | 40と2を接続し、出力を2個の表示器へ分岐 |
| 入力2を文字列に差し替えて検証 | 入力2だけが型エラー。もう一方の表示器へ届く文字列は有効 |
| 数値に戻して検証・実行 | エラーが消え、2つの表示器がともに42 |
| UTF-8保存・別言語で再読込・再実行 | 日本語、英字、絵文字、結合文字と合成済み文字を区別したまま保持 |

[試験コード](../editor/test_migration_workflow.py) · [作成した文書](audit/phase11fz/paired-add.onm) · [型エラーの画面](audit/phase11fz/check-ja.png) · [修正後の実行画面](audit/phase11fz/run-ja.png)

経験者が迷わず操作できるか、画面が見慣れた配置に感じられるかは未評価です。日本語変換はイベントによる模擬で、Windows の実機 IME は未確認です。操作パネル内の配置は自動整列です。

The automated portion of scenario 12 step 2 used an empty document and UI gestures in offline Chromium at 1600 × 1000 in both languages. Two numeric inputs feed an adder with two displays. Replacing the second operand with text marks only that input. Restoring the number clears the diagnostic and shows 42 twice. Saving and reopening in the other language preserves the connections and exact Unicode text, including separate combining and precomposed sequences.

[Type failure](audit/phase11fz/check-en.png) · [Repaired result](audit/phase11fz/run-en.png)

Human familiarity, visual acceptance and native Windows IME remain untested. The test simulates composition. Panel items use automatic layout.
