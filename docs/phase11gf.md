# 11GF　操作パネルの自由配置 / Free layout on the front panel

空の文書で操作パネルを開くと、自由配置から始まります。空白を右クリックして制御器か表示器を選ぶと、その位置を左上にして配置します。16 px 単位で位置を合わせ、既存の部品と重なる場合は下の空き位置へ移します。配線図の端子は従来どおり自動配置されます。1 回の取り消しで追加前に戻ります。

既存の配置指定がない文書にノードがある場合は従来の並びで開きます。「自由配置」で切り替えられます。タブと自由配置は同時には使いません。Shift+F10 で追加する部品と配置未指定の部品は自動で並びます。狭い画面ではパネルをスクロールし、大きな波形や設定は各部品内でスクロールできます。

指定した位置は既存のレイアウト領域 `layout.panelPositions.main` にメインの端子 ID ごとの `{x,y}` として保存します。表示切替だけでは保存内容を変えません。配置済みの文書は再読込すると自由配置で開きます。別ウィンドウの出力モニターには適用しません。

An empty document starts in Free layout. Right-click a blank area and choose a control or indicator to place its top left on the 16 px grid. Occupied positions move down to a free slot. Diagram terminals keep their independent automatic placement. Undo removes the addition and its position together.

Existing graphs without positions keep their original layout. Free layout and Tabs are mutually exclusive. Shift+F10 and unplaced cards use automatic placement. Scroll the panel for offscreen controls and scroll within a card for large plots and settings.

Explicit positions are stored by Main terminal ID under `layout.panelPositions.main` as `{x,y}`. View switches alone do not edit the document. Reloading placed controls restores Free layout. The separate output monitor is unchanged.
