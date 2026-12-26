# 11HK　日本語入力が止まったときの検出 / Detect unresponsive Japanese input

[ブラウザー版をビルド](phase11ha.md)した後、リポジトリのルートで次の試験を実行します。

```sh
python3 editor/test_ime_response.py
```

[シナリオ11](requirements/scenarios.md)のうち、変換直後の応答を確認する自動試験です。日英2表示のそれぞれで、文字列ケースと列挙項目の2種類を100回ずつ繰り返します。毎回、次の3操作を行います。

| 操作 | 次の欄をクリックした後に期待する状態 |
|---|---|
| 「そくていかいし」を変換中に取り消す | 元の値が残る |
| 「測定開始」を確定してすぐ移動する | 元の欄が「測定開始」になる |
| 「測定開始」を変換中に次の欄へ移動する | Chromium が元の欄に候補を確定する |

次の欄にフォーカスが移り「停止」が保たれること、入力欄が置き換わらず変換開始・終了が各1回であることも確認します。入力だけで実行用のワーカーを起動したり、プロジェクトや編集履歴を変更したりした場合も失敗します。

## 監視する範囲

1,200回の操作について、確定・取消の送信または移動の直前から、次の欄のクリック後に描画と状態確認が返るまでを、別の Python プロセスで計ります。2秒を超えた場合は言語・対象・反復番号・操作を示して試験を停止します。ブラウザーの準備や読みの入力はこの2秒に含みません。準備時の応答待ちには別途90秒の上限があります。

負荷やプロセス間の通信時間も含むため、上限超過だけで原因を断定できません。試験は専用の一時ブラウザーと同梱の模擬データを使います。Chromium への変換操作の送信であり、Windows の日本語 IME による候補選択や Esc 操作の合格判定は別途必要です。[保存・再読込後の分岐先の確認](phase11hj.md)も参照してください。

## English

A separate Python process watches the response to cancellation, commit and clicking a second field during composition. The test runs 100 cycles for each combination of UI language and field type. Each action must respond within two seconds, including communication and scheduling time. The preparation deadline is separate. This is an offline Chromium simulation using bundled fixtures. It does not establish native Windows IME support or real-time performance.
