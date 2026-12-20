# フェーズ1.6　NI公開資料とONMの仕様差

[判定と出典](comparison.json) ・ [日本語と英語の設計案](text.md) ・ [ONMの仕様案](../../../requirements/operation-specs.md)

## 判定の読み方

一次照合の候補を見直し、機能ID単位で具体的な処理、境界条件、利用できる範囲を公開資料と比較した。先行調査の ED-020 と SUB 11件も収録した。従来の機能台帳は変更していない。

全454件のうち、共通115件、差異98件、部分213件、未確認6件、独自22件。

### 未確認の6件

- [IDE-011](https://www.ni.com/docs/en-US/bundle/labview/page/using-configuration-file-vis.html)　NIの資料は設定ファイルの読み書きを説明するが、ONMのような共有実行設定と個人表示設定の分離は未確認。
- [TIM-009](https://www.ni.com/docs/en-US/bundle/labview/page/controlling-the-timing-on-loops.html)　NI資料はループの実行速度の制御を扱い、ONMのように隣接する開始時刻の差を記録する仕様は確認できない。
- [EVT-010](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/event-structure.html)　NI資料はイベントとタイムアウトによる待機終了を説明するが、ONMの待機IDによる無期限待機の取消は確認できない。
- [MAT-022](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/mathematics/coordinate/ancomputationalgeometry-mnu.html)　NIの計算幾何一覧には多角形の内外判定などがあるが、ONMの点から線分への最近点と距離に対応する処理は確認できない。
- [ERR-005](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/call-chain.html)　NIの呼出連鎖は呼出元VI名をたどる機能で、ONMの原因IDによる診断連鎖と循環打切りは確認できない。
- [ERR-008](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/error-llb/clear-errors-vi.html)　NIのエラー消去は指定エラーなどの状態を初期化する機能で、ONMの失敗分類別の再試行制御は確認できない。

- 共通は記載した処理に限って同じ挙動が期待できるもの。
- 差異は入力、結果、失敗時の契約などに違いがあり、直接置き換えると意味が変わり得るもの。
- 部分は機能の一部を対応付けられるが、範囲や保証の違いが残るもの。
- 未確認は対応を判断する根拠が不足しているもの。リンクは調査した資料を示し、機能が存在しないとは判断しない。
- 独自はONM固有の22要件。NI側の有無の判定対象から外した。

比較目標はWindows版2026 Q1。参照したNI公開ページは更新されるため、Q1以後に追加された機能や別製品、追加モジュールを含む。特にUTF-8文字列対応は2026 Q3の情報を区別する。個別の版・OS・ライセンス・実機上の動作や完全互換性は未検証。

## 移植で優先する試験

対象 | 入力と観測点 | ONMでの扱い
---|---|---
NUM-006 | −7 ÷ 3 でNIの商 −3、余り 2 に対し、ONMは −2、−1 | 負数があり得る場合に丸め方向の差を報告
ARR-003 | 空の整数配列から先頭を取得。NIは既定値、ONMは範囲エラー | 既定値が後続の判定に使われていないか確認
ARR-012 | [1,2] から 3 を検索。未検出は −1 と None | 未検出の分岐を明示してから添字を利用
STR-002、003 | UTF-8 の AあB で B の位置はバイト基準で4、スカラー基準で2 | 位置の単位を記録し通信長と分離
SUB-010 | サブVIへの Abort と協調停止 | 子の終了・資源解放を確認できるまで自動置換を保留
FPGA-007 | 実機向けビットファイルと模擬ネットリスト | シミュレーション結果から実機動作を推定しない

## 再生成

リポジトリ直下から次のコマンドを実行する。出力先には新しいファイル名を指定する。本文の取得は不要で、検索はオフラインで動作する。リンクを開く場合だけ通信が発生する。

```sh
python docs/research/labview/phase16/build.py ONM-Phase1.6.html
```

検索画面で表示する合格条件はONMの試験案。NI資料に記載された試験結果を示すものではない。
