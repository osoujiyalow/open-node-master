# 11FP　通常のデータ配線を直角に表示 / Use right angles for automatic data wires

構造枠を閉じた配線図では、通常の自動データ配線が水平・垂直に曲がります。同じ高さで右向きなら直線です。逆方向の配線では両端のノードの間に上下の隙間があればそこを通り、なければ上または下を回り込みます。途中にある別のノードの自動回避は未対応です。

手動の経由点、展開した構造枠の迂回処理、順序線、ドラッグ中の仮線は従来どおりです。自動経路は表示専用で、保存ファイルや実行順序を変更しません。

With structure frames collapsed, automatic data wires use horizontal and vertical segments. Level forward wires stay straight. Reverse wires pass between vertically separated endpoint cards or go around their top or bottom. Other intervening cards are not yet avoided.

Manual waypoints, expanded-frame routing, order edges and drag previews retain their existing behavior. Automatic paths affect display only. They never change the saved document or execution order.
