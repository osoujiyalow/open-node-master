# ONM 移行 UI 観察票 / Migration UI observation sheet

[シナリオ 12](../../requirements/scenarios.md) の経験者評価用。各 UI 言語で新しい記録を使う。初見と 2 回目以降を区別し、標準設定・模擬データで実施する。画面例や解答は試行後に比較する。記録には個人名、研究データ、実機情報を含めない。

Use one sheet per UI language. Identify repeat attempts. Start with default settings and simulated data. Show only the task prompts before the attempt. Exclude personal details, research data and device identifiers from the record.

| 条件 / Environment | 記録 / Record |
|---|---|
| ONM・ブラウザーの版 / ONM and browser versions | |
| LabVIEW 使用経験のある版 / Previously used versions | |
| OS・表示倍率・画面寸法 / OS, scaling and screen size | |
| UI 言語・試行順 / UI language and attempt order | |

## 課題 / Tasks

1. 操作画面、配線画面、実行と停止、部品の配置場所を示し、両画面を並べてください。図の表示位置を変えてから画面を往復してください。Locate both views, run and stop controls, and component placement. Show both views together. Move the diagram and switch views twice.
2. 40 と 2 を入力して和を表示し、同じ値をもう 1 か所にも送りましょう。型の合わない線を試し、問題の位置を探して修正してください。Display the sum of 40 and 2. Send a value to two destinations. Try a mismatched wire, locate the problem and fix it.
3. 初期値 2 に 1 を 3 回足し、各回の結果を表示してください。While では初回に停止させてください。文字列の分岐を「測定開始」と「停止」で切り替えてください。Start at 2, add 1 three times and show the history. Stop a While loop on its first pass. Switch a text case between 測定開始 and 停止.
4. 加算を再利用できる形にまとめ、端子と内部の処理を確認して元に戻ってください。停止点とプローブで途中の値を確認してください。Make the addition reusable. Inspect its terminals and definition, return to the caller, and check intermediate values with a breakpoint and probe.

## 観察者用 / Observer only

各欄に合格・不合格・未評価を記入する。操作場所の発見、見た目の近さ、追加説明なしでの完遂は個別に評価する。助言が必要だった箇所は手順とともに記録する。

Record pass, fail or unassessed independently for each criterion. Note any assistance and the step where it was needed.

| 課題 / Task | 操作場所の発見 / Located | 見た目 / Familiarity | 自力で完遂 / Unassisted | 操作順・迷い・相違点と理由・画面記録 / Steps, hesitation, differences, reasons and evidence |
|---|---|---|---|---|
| 12.1 | | | | |
| 12.2 | | | | |
| 12.3 | | | | |
| 12.4 | | | | |

- 図の位置・配線・結果の変化 / Changes to viewport, wiring and results
- 意図しない動作・中断理由 / Unexpected actions or reason for stopping
