# 11ES　全反復から値を収集 / Collect every For iteration

メインの For を展開し、「収集」で本体の値を選びます。「すべての反復を収集」にチェックすると、条件を手動で設定せずに反復順で値を取り出せます。以前の条件付き収集はチェックを外した状態で使えます。全件収集の追加は単独で使っている本体に限ります。

例として collect の state を選ぶと、初期値2から加算して5で終了するまで、加算前の値 [2, 3, 4] を取り出せます。加算後の履歴は [3, 4, 5] です。反復しない場合は空列です。

この操作は常に真となる条件を通常のノードで表します。本体の停止条件は流用しません。利用できる公開済みの真定数がなければ追加し、必要な内部値をプロジェクト内の追加出力にします。生成した定数を後で偽に変更すると収集条件も変わります。取り消し1回で追加前に戻ります。

Expand a For in Main, open Collect, select a value and check Collect every iteration. This option requires an unshared body. Leave it unchecked for conditional collection.

In the collect example, collecting state gives [2, 3, 4] before the increments, while history shows [3, 4, 5] after them. A zero-trip loop returns an empty sequence. The action uses an eligible exported true constant or creates one, keeping the stop signal separate. Editing that constant later changes the predicate. Undo reverses the addition in one step.
