# 11HB　順次領域の手順と後始末で定数を編集 / Edit sequence constants

[順次領域を展開](phase11gw.md)し、手順または後始末の「配線を表示」を押します。定数の鉛筆を押し、定義の ID と版、定数の ID を確認して値を適用します。表示していた手順にとどまり、スクロール位置と鉛筆へのフォーカスが戻ります。変更は1回で取り消せます。

例えば、初期値 17 に手順1で 1、手順2で 2 を足すと結果は 20 です。手順2で足す値を 6 に変えると 24 になります。後始末は元の入力を受け取り、その出力は通常の結果には使いません。後始末で足す値だけを変えた場合、結果は 20 のままです。

同じ定義を別の手順、後始末、ほかの呼出箇所で参照する場合、鉛筆を表示しません。上位の定義が共有されている場合も同様です。適用時に表示中の手順と参照を再確認します。変換中は入力の確定を待ちます。

## English

Expand a sequence, choose **Show wiring** on a step or cleanup, and use the pencil beside a constant. Check the definition ID, version and node ID before applying. Changes can be undone in one action. The editor checks the entire call path again before applying. Shared definitions have no inline pencil. Cleanup still receives the original input and does not supply the sequence result.

[回帰試験 / Regression test](../editor/test_sequence_constants.py) · [ビルド / Build](phase11ha.md)
