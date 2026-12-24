# 11DW　画面から自己再帰を試す / Try recursion in the editor

1. サンプル factorial を開き、プロジェクトツリーの「再帰を試す」を選びます。
2. 「階乗の設定を入力」で4つの役割と引数 [3]、上限4が入ります。まだ処理は開始しません。
3. 「再帰を実行」を押すと結果は 6.0 です。上限を3に変えると前の結果は消え、再実行時に深さ超過を表示します。引数 [0]、上限1なら 1.0 です。

1. Open the factorial example and choose **Try recursion** in the project tree.
2. **Fill factorial example** selects the four roles, arguments [3] and limit 4 without running anything.
3. **Run recursion** returns 6.0. Changing the limit to 3 clears the old result. Running again reports a depth error. With [0] and limit 1 the result is 1.0.

ほかの定義でも[各役割の端子](phase11du.md)が合えば実行できます。この画面は1つの自己再帰を試すためのもので、設定と結果は文書に保存されません。通常の実行ボタンはメインを処理します。相互再帰は[CLI](phase11dv.md)で指定します。文書、引数、役割指定の合計は8 MiBまでで、ワーカーの応答待ちは15秒です。

Other definitions work if the role signatures match. This dialog tests one self-recursive entry. Its settings and result are temporary. The ordinary Run button still executes main. Use the CLI for mutual recursion. The combined document, arguments and role selections must fit in 8 MiB. The worker request times out after 15 seconds.
