# 11GY　分岐の表示位置に戻る / Return to the selected branch

真偽・文字列分岐を展開し、「開く」または内部のノードから定義に移動して、左上の戻るボタンを押します。親の倍率・表示位置、選んでいた分岐と内部のスクロール位置が復元されます。

同じ定義を複数のキーから参照していても、「測定開始」、文字列の `default`、該当キーがない場合の既定の分岐を区別します。表示中のキーを実行入力に書き込むことはありません。親や参照先の ID と版を一意に確認できるときに限り復帰します。

Use Open or select a node inside an expanded Boolean or text branch, then use Back. The diagram restores the parent viewport, the previewed key and the inner scroll position. A literal `default` key and the fallback remain distinct, including when multiple arms share one definition. The wired selector is unchanged.
