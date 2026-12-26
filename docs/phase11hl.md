# 11HL　Windows 日本語 IME の手動確認 / Manual Japanese IME check

[11HM の修正点と不一致の見方](phase11hm.md)を確認し、11HM 以降の専用画面を使用してください。

Windows で生成済みの `-IME.html` を開きます。専用ページは通常のエディターの入力欄と同梱の模擬データを使います。外部ファイルを選んだり、機器につないだりする必要はありません。確認には指定した語だけを使ってください。

1. 表示言語と「文字列ケース」または「列挙項目」を選びます。
2. 表の操作を選んで **1回試す** を押します。上の A 欄の「準備」が選択されます。
3. 日本語 IME で「そくていかいし」と入力し、選んだ操作を行います。最後に下の B 欄の「停止」をクリックします。

| 操作 | 確認すること |
|---|---|
| 候補をクリック | 「測定開始」を候補一覧でクリックして確定し、B へ移動する |
| Enter 確定 | 「測定開始」を Enter で確定し、B へ移動する |
| Esc 取消 | Esc で変換を完全に取り消してから B へ移動し、A の「準備」が残る |
| 変換中に移動 | 「測定開始」を候補にしたまま B をクリックし、A に確定される |

A で変換開始と終了を各1回検出し、B の値とフォーカス、元の入力欄、文書・履歴が保たれているかを確認します。変換中の移動で IME が取消を選んだ場合など、期待した確定と異なる動作も不一致になります。不一致だけでは原因は分かりません。候補クリックと Enter の区別は本人が選んだ操作に基づきます。

回数は言語と入力欄の組み合わせごとに、4操作の内訳と失敗数を画面内だけに表示します。再読込すると消えます。結果には入力文字、キー履歴や利用者のパスを保存しません。

## 判定の範囲

100回は反復の目安です。画面に一致と表示されても[シナリオ11](requirements/scenarios.md)全体の合格にはなりません。Windows・IME・ブラウザー・ONM の版、操作と発生順、成否を別に記録します。確定後の連続クリック、重複診断、再編集、保存・別言語での再読込と[実行先の確認](phase11hj.md)は通常版で行います。[別プロセスによる応答監視](phase11hk.md)は模擬入力の自動試験です。専用ページ自体が停止した場合は同じ画面上で判定できません。

## 生成と試験 / Build and test

[ビルド環境](phase11ha.md)を準備した後、リポジトリのルートで実行します。最後の試験だけ Python Playwright と Chromium が必要です。

```sh
python3 editor/build.py
python3 editor/ime_check.py
python3 editor/test_manual_ime.py
```

Open the generated `-IME.html` in a desktop browser with the Japanese IME enabled. Choose a language, field and action. Start one trial and follow the instructions. Use only the sample words. Counts reset on reload. The selected method is self-reported. The automated test exercises these controls with synthetic events, without operating a Windows candidate window. Verify native composition, timeouts and actual project round trips separately.
