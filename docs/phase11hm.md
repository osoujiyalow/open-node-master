# 11HM　日本語入力の不一致を調べる / Diagnose manual IME checks

[手動確認](phase11hl.md)には **11HM 以降の専用 HTML** を使ってください。11HL の専用画面では開始ボタンにフォーカスがあると、F5 で模擬グラフのデバッグが始まり、Delete で選択ノードが削除される場合がありました。11HM で専用画面から通常エディターへのショートカットの伝播を抑止しました。通常版のショートカットは変更していません。

## 不一致になったとき

画面には直近の試行で確認した変換開始・終了、B の押下、フォーカスとクリックの順序を表示します。通知の種類は最大12件で、次の試行を始めると消えます。入力内容やキー列は結果に含めません。

| 表示の意味 | 確認すること |
|---|---|
| 変換開始・終了が各1回にならない | 変換を途中でやり直したか、終了の通知が重複または欠落したか |
| 確定・取消の通知が一致しない | 後から打ち直した文字だけで判定せず、通知された内容も照合する |
| B を押したときの状態が選択した操作と違う | 変換中の移動と、確定・取消後のクリックの違いを確認する |
| A または B の値が違う | 元の入力欄が「測定開始」、取消なら「準備」であり、B は「停止」のままか |
| B のクリック後に2秒を超えた | 画面が応答しなかったか、終了通知がまだ届かなかったかを調べる |

B のクリックより後に届く A の変換終了を最長2秒待ちます。成功表示の後で同じ試行に2回目の終了通知が来た場合は、成功を取り消して失敗に数えます。画面自身の処理が止まっている間は判定も進みません。[別プロセスで監視する試験](phase11hk.md)とは計測範囲が異なります。

## English

Use the dedicated checker from 11HM or later. The start button no longer dispatches editor shortcuts. The checker compares the composition result and the final field separately. It shows fixed event categories without typed data, waits up to two seconds for a delayed end after clicking B, and withdraws a pass if a duplicate end arrives during the same trial. It cannot detect a completely stalled renderer until the page resumes.

[模擬入力による試験 / Synthetic input tests](../editor/test_manual_ime.py)
