# 11DG　出力ごとの余白と最小サイズ / Output margins and minimum sizes (UI-021)

別画面の出力モニターで「余白と最小サイズ」を開き、端子 ID を選びます。上下左右の余白と最小幅・最小高さをピクセルで入力し、適用します。各値は 0 ～ 100 万 px です。不正な値があれば全項目を適用前の状態に保ちます。

出力カードは割り当てられた枠内で縦横に伸縮します。左右余白が各 10、最小幅が 80 の場合、枠幅 200 ならカード幅 180、枠幅 70 なら 80 となり、その枠でスクロールできます。端子の切替や日英の切替で入力途中の値を保持します。ウィンドウを閉じると設定を破棄します。

In the detached output monitor, expand Margins and minimum size. Select a terminal ID, enter the four margins and minimum width and height in pixels, and apply. Each field accepts 0 to 1,000,000 px. Invalid input leaves the previous geometry intact.

Each card follows the available space on both axes. With left and right margins of 10 and minimum width 80, a 200-pixel slot gives width 180. A 70-pixel slot gives width 80 with local scrolling. Drafts survive terminal and language switches. Closing the window discards these view preferences.

## 検証 / Verification

`python3 editor/test_anchored.py` and `python3 editor/test_panel_mirror.py` check sizing, overflow, independent terminal settings, resizing, language changes and unaffected sessions.
