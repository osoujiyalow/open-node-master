# 11GC　サブグラフの端子名と必須入力 / Subgraph ports and required inputs

サブグラフ呼び出しの端子にポインターを合わせると、参照先の端子 ID と名前を確認できます。入力には「必須」または既定値が表示されます。未接続の必須入力は赤い輪で示し、読み上げ用にも無効な状態を伝えます。呼び出し本体と入出力端子の右クリックから、その版の「端子ヘルプ」を開けます。

入力の並びは定義内の引数番号に従います。参照先や引数の対応を一意に決められない場合は、推測で端子を表示しません。配線と実行の規則は従来どおりです。

Hover over a call terminal to inspect its ID and name. Inputs show Required or a default value. An unwired required input has a red outline and an accessible invalid state. Right-click the call or either kind of terminal to open Port help for the referenced version.

Inputs follow the declared parameter order. The diagram skips ambiguous mappings. Wiring and runtime semantics are unchanged.
