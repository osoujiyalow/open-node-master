# 11GU　順次領域の手順に戻る / Return to a sequence step

配線図で順次領域を展開し、手順や後始末を開いてから左上の戻るボタンを押すと、元の倍率、表示位置、ページと横スクロール位置が復元されます。キーボードのフォーカスもその区画に戻ります。内部で別の手順を選んだり順番を変えたりした場合は、現在の手順に戻ります。

同じ定義を複数回使う場合も手順の位置で区別します。表示状態は一時的なもので、保存データや実行順を変更しません。親や参照先を一意に確認できないときは復元しません。

Open a step or cleanup in an expanded sequence and use Back to restore the diagram viewport, sequence page, scroll position and keyboard focus. Switching tabs or moving a step follows its current position, even for repeated definitions. These view settings are transient. Ambiguous references do not trigger restoration.
