# 11BT　枠内の真偽値定数 / Boolean constants in expanded loops

1. 例 `early_exit` の For を展開し、「＋ 枠内に追加」から「真偽値定数」を選びます。初期値は偽です。
2. 鉛筆で真に変更して適用し、定数の出力の丸を押して「停止条件」に接続します。
3. 実行すると最初の加算で終了し、履歴は [3] です。偽に変えると5回実行され、[3, 4, 5, 6, 7] になります。

Expand the For in **early_exit**. Choose **+ Add inside → Boolean constant**. Use the pencil to change False to True. Select the output circle, then Stop. Run to see [3]. Change the value back to False to run all five iterations and get [3, 4, 5, 6, 7].

While に偽を直接つなぐと停止条件が成立せず、反復上限でエラーになります。未接続で参照されていない定数は右クリックで削除できます。メイン画面で本体を共有していないループが対象です。保存には従来の真偽値を使用します。

A constant False wired to While's Stop reaches the iteration limit and reports an error. Right-click an isolated, unreferenced constant to remove it. This shortcut applies to unshared top-level loops. Files use existing Boolean literals.
