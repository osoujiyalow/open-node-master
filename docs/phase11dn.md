# 11DN　呼び出し先と変換のプレビュー / Preview call targets and casts

1. [typed_call](../examples/typed_call.onm) を開き、メインの「計測 / Measure」を選択します。
2. 「配線型で選択…」で版2と版3を選び「プレビュー」を押します。どちらも損失なしで変換可能なので、曖昧と表示され、適用できません。
3. 版3だけを選んで再度プレビューします。接続先と入力1の f64 変換を確認し「適用」を押します。変更を一度で取り消せます。再実行すると出力は0から16に変わります。

1. Open typed_call and select Measure on the main graph.
2. Choose **Choose by input types…**, check versions 2 and 3 and preview. Both conversions are lossless, so the choice is ambiguous and Apply stays disabled.
3. Keep only version 3 and preview again. Review the target and the f64 cast on input 1. Apply, then run to see 16 instead of 0. One Undo reverses the edit.

プレビューは Rust の[配線型判定](phase11dm.md)を使い、実行も保存もしません。候補変更や文書の切り替えで結果を破棄します。メインの call のみが対象です。候補と文書を合わせた要求の上限は8 MiBです。

Preview uses the Rust binder without running or saving the graph. Changing candidates or loading another file discards the preview. Only main calls are supported. The combined request including candidate references must fit in 8 MiB.
