# 11GR　手動配置したループ内の配線 / Routing after moving loop nodes

For・While の枠内でノードの列を入れ替えたとき、配線が別のノードの裏に隠れる問題を修正しました。ノードを移動したループでは、折れ曲がった後の線分と各ノードの位置を照合します。重なるデータ線は枠内の上端または下端を回り、必要に応じて途中のノードも迂回します。分岐点は最後に決めます。

順序だけを示す線、配置データ、実行順は変更しません。大きな図で操作が止まらないよう、照合の計算量に上限を設けました。上限以降の線は従来の経路を使います。線同士の交差が残る場合があります。

After a manual rearrangement in a For or While loop, check the final data paths against the actual card positions. Route blocked paths around the cards before placing junctions. Order-only edges, saved positions and execution are unchanged. A work limit leaves later paths in very large diagrams on their original routes. Wire crossings are still possible.

共通の配線が長く続くときは、分岐点を再帰呼出しで探すとブラウザーの呼出し回数の上限に達する場合がありました。作業リストを使う方式に変更し、1,024 ノードの For を実行・展開して分岐点を確認する試験を追加しました。

Junction detection now uses an explicit worklist. The regression case runs and expands a 1,024-node For loop with thousands of shared bends.
