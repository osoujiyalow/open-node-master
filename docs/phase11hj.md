# 11HJ　日本語ケースの実行先を確認 / Verify the selected Japanese case

[シナリオ11](requirements/scenarios.md)の自動試験を強化しました。表示や計算結果が同じでも、別の分岐を誤って呼んでいないか確認します。配布するサンプルの挙動や保存形式は変更していません。

## 同じ値を返す2通りの処理

[文字列分岐の試験](../editor/test_case_workflow.py)だけで「停止」と既定の処理を同名の別版に分け、どちらも 0 を返すようにしています。保存したファイルを別の言語で開き、実行が完了して履歴が省略されていないこと、メイン以外の呼び出しが下表の1回だけであることを検査します。

| 入力 | 呼び出す処理 | 結果 |
|---|---|---|
| 測定開始 | 開始用の定義・版1 | 1 |
| 停止 | 停止用の定義・版1 | 0 |
| 停止中 | 既定用の定義・版2 | 0 |

## 列挙項目の名前とID

[列挙型の試験](../editor/test_enumeration.py)では、変換を一度取り消してから「測定開始」「停止」を確定します。変更を適用し、取消・やり直しの後に UTF-8 で保存します。日本語から英語、英語から日本語の両方向で、別文書を経由して開き直し、名称・ID・分岐・配線を照合します。ID 2 は 42、ID 0 は 0 を返すことを確認します。

## 再現 / Reproduction

[ブラウザー版をビルド](phase11ha.md)した後に実行します。

```sh
python3 editor/test_case_workflow.py
python3 editor/test_enumeration.py
```

These tests use Chromium composition events and the offline engine. The text case test compares actual call history with the expected definition and version, including a fallback returning the same result as Stop. The enum test verifies stable IDs after renaming, undo, redo and reload in the other language. Neither test certifies native Windows IME behavior.
