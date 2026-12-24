# 11E　配線経路と注釈 / Wire routes and annotations

## 操作例

1. `python3 editor/build.py` で作った `target/ONM-Phase11DQ.html` を開く。例の **enumeration** を実行して、結果が 42 になることを確認する。
2. 接続済みのデータ入力端子を右クリックし、**配線経路を編集** を選ぶ。検査欄の **経路** でも開ける。**＋ 中継点** で点を追加し、キャンバス座標を入力する。上下の矢印で順序を変え、**適用** で確定する。**自動経路** を選んで適用すると元の曲線に戻る。
3. キャンバスの空白を右クリックし、**注釈を追加** を選ぶ。`<A>` と改行、その下に「計測開始」を入力して適用する。見出しをドラッグすると移動できる。本文のダブルクリックか **編集** で修正・削除できる。
4. 保存し、英語に切り替えて開き直す。文字と改行、配線の折れ点を確認し、再実行する。出力は 42 のまま。

中継点には有限の数値が必要。空白だけの注釈は保存できない。配置は `layout.wireRoutes` と `layout.annotations` にグラフ別で記録する。中継点は接続元、接続先、入力番号の組に対応する。線を切断するとその経路も消える。ノードの複製やサブグラフ化では選択内の線の経路を引き継ぐ。注釈は元のグラフに残る。サブグラフを書き出すと依存先の配置も含まれ、取り込み時に再利用する既存定義の配置は維持される。

## Try it in English

1. Build with `python3 editor/build.py`, open `target/ONM-Phase11DQ.html`, switch to English and run **enumeration**. Expect 42.
2. Right-click a connected data input and choose **Edit wire route**, or select **Route** in the inspector. Add waypoints in canvas coordinates, reorder them with the arrows and choose **Apply**. Choose **Automatic** and apply to restore the curve.
3. Right-click empty canvas space, choose **Add annotation** and enter `<A>` followed by a newline and `計測開始`. Drag the header to move it. Double-click the body or use **Edit** to change or delete it.
4. Save, switch to Japanese, reopen and run. Check the text, line break and bends. The output stays at 42.

Coordinates must be finite and notes need visible text. Per-graph layout keys store notes and routes separately from execution. A route follows a source, target and input index. Disconnecting removes its route. Duplication and extraction carry internal routes, while notes stay in their original graph. Library exports include dependency layouts. Imports keep local layouts for reused definitions.
