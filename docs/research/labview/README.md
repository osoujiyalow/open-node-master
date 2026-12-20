# LabVIEW 公開機能調査｜2026-12-20
[フェーズ1.6 詳細照合と仕様差](phase16/README.md)

[全454件の一次照合とサブグラフの比較](comparison.md)

[ONM機能台帳](../../requirements/feature-matrix.md) ・ [出典キー](sources.json)

## 調査範囲
基準は Windows 版 2026 Q1。以下は公開英語版目次を対象にした探索結果。更新型の資料には別の版や旧製品も含まれる。重複するパスを資料内で除外し、節・説明・エラー・プロパティも数えた。件数は機能数でも、本文を精読した件数でもない。各項目とエディションの対応、全追加製品、個別SDK、第三者プラグインは未確定。

資料 | 一意の参照先 | 公開目次
---|---:|---
[labview-api-ref](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/intro.html) | 11004 | [JSON](https://docs-be.ni.com/api/bundle/labview-api-ref/toc)
[labview](https://www.ni.com/docs/en-US/bundle/labview/page/user-manual-welcome.html) | 1687 | [JSON](https://docs-be.ni.com/api/bundle/labview/toc)
[ni-daqmx-labview-api-ref](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/api-reference.html) | 2341 | [JSON](https://docs-be.ni.com/api/bundle/ni-daqmx-labview-api-ref/toc)
[ni-visa-api-ref](https://www.ni.com/docs/en-US/bundle/ni-visa-api-ref/page/ni-visa-api-ref/ni-visa-api-ref.html) | 271 | [JSON](https://docs-be.ni.com/api/bundle/ni-visa-api-ref/toc)
[labview-real-time-module](https://www.ni.com/docs/en-US/bundle/labview-real-time-module/page/user-manual-welcome.html) | 94 | [JSON](https://docs-be.ni.com/api/bundle/labview-real-time-module/toc)
[labview-fpga-module](https://www.ni.com/docs/en-US/bundle/labview-fpga-module/page/user-manual-welcome.html) | 219 | [JSON](https://docs-be.ni.com/api/bundle/labview-fpga-module/toc)
[labview-sound-and-vibration-toolkit](https://www.ni.com/docs/en-US/bundle/labview-sound-and-vibration-toolkit/page/user-manual-welcome.html) | 165 | [JSON](https://docs-be.ni.com/api/bundle/labview-sound-and-vibration-toolkit/toc)
[labview-unit-test-framework-toolkit](https://www.ni.com/docs/en-US/bundle/labview-unit-test-framework-toolkit/page/user-manual-welcome.html) | 86 | [JSON](https://docs-be.ni.com/api/bundle/labview-unit-test-framework-toolkit/toc)
[labview-control-design-and-simulation-module](https://www.ni.com/docs/en-US/bundle/labview-control-design-and-simulation-module/page/lvsimconcepts/sim_c_intro.html) | 178 | [JSON](https://docs-be.ni.com/api/bundle/labview-control-design-and-simulation-module/toc)
[labview-vi-analyzer-toolkit](https://www.ni.com/docs/en-US/bundle/labview-vi-analyzer-toolkit/page/373631d.pdf) | 1 | [JSON](https://docs-be.ni.com/api/bundle/labview-vi-analyzer-toolkit/toc)

参照先の合計は 16046 件。再調査にはリポジトリのルートで `python docs/research/labview/inventory.py local-urls.txt` を実行する。公開目次からURLのみを抽出して新規ファイルに保存する。再取得時に件数は変わり得る。出力は調査用でコミットしない。

## 版・提供元の区別
- [Q1](https://forums.ni.com/t5/LabVIEW/Announcing-LabVIEW-2026-Q1/td-p/4468102)　2026 Q1 の発表で、AIの補完、プロジェクトと機器の情報参照、デバッグ設定の分離、ブラウザ部品、コンテナ利用、比較機能の改善を確認。個々の利用条件は要確認。
- [COMPAT](https://www.ni.com/en/support/documentation/compatibility/25/labview-compatibility-with-the-labview-fpga-and-real-time-modules.html)　リアルタイムとFPGAは本体との対応表を別に管理。旧制御系資料の存在は現行版での提供を意味しない。
- [VISION](https://knowledge.ni.com/KnowledgeArticleDetails?id=kA00Z000000P6OASA0&l=en-US)　カメラ入力と画像解析を分け、機器SDKごとの対応を確認する。DAQmx・VISAもドライバ依存として扱う。

## 本文まで確認した代表操作
ONMの境界条件は独自の案。NI製品との同一動作を保証する記述ではない。

### [ARR-003](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/index-array.html)
添字を指定して要素や下位次元を参照できる。

ONM案　Array<T,N> と軸ごとの位置 → T または部分配列

試験　先頭を0と定義。範囲外では要素を捏造せず軸と添字を報告。

### [CTL-001](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html)
回数と配列入力が反復を制御する。

ONM案　非負整数、初期状態、処理領域 → 最終状態と収集列

試験　回数ゼロで副作用なし。空の収集列と初期状態を返す。

### [SYN-006](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/dequeue-element.html)
空のキューで待機期限を検出できる。

ONM案　Queue<T> と期限 → 受信値または期限切れ・閉鎖

試験　空のまま期限に到達した場合と値ゼロの受信を区別する。

### [DAQ-019](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-wait-until-done-vi.html)
計測または出力の完了まで待つ操作に制限時間を指定できる。

ONM案　Task と期限 → 完了・期限切れ・機器エラー

試験　模擬機器が未完了なら次の正常処理へ進めず、停止と解放に移る。

## 標準リファレンスの探索範囲
分類をまたぐ同じ参照先があるため、この表は合算しない。
分野 | 節内の参照先
---|---:
[序文](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/intro.html) | 1
[関数群](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/root-mnu.html) | 3644
[プロパティとメソッド](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/intro.html) | 6426
[開発環境](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/environment/intro.html) | 25
[ダイアログ](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/dialog-boxes/labview-dialog-box-help.html) | 498
[エラー](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/errors/error-codes-and-messages.html) | 410
[基礎プログラミング](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/dir-mnu.html) | 1517
[計測入出力](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/measurement/dir-mnu.html) | 23
[計測器通信](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/instrument/dir-mnu.html) | 133
[画像と動作制御](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/visionmotion/dir-mnu.html) | 1
[数学](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/mathematics/dir-mnu.html) | 894
[信号処理](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/signal-processing/dir-mnu.html) | 484
[データ通信](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/data-communication/dir-mnu.html) | 326
[外部連携](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/computer/dir-mnu.html) | 138
[制御とシミュレーション](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/design-simulation/dir-mnu.html) | 89
[設定式処理](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/express/dir-mnu.html) | 32
[拡張](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/addons/dir-mnu.html) | 3
[お気に入り](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/favorites-mnu.html) | 1
[利用者ライブラリ](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/user-lib/dir-mnu.html) | 2
[構造](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/plat/structs-mnu.html) | 37
[配列](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/array-mnu.html) | 55
[複合型](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/cluster-mnu.html) | 50
[数値](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/mathematics/annumeric-mnu.html) | 138
[真偽](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/boolfunc-mnu.html) | 14
[文字列](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/string-mnu.html) | 76
[比較](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/compare-mnu.html) | 48
[波形](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/waveforms-mnu.html) | 314
[コレクション](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/collections-mnu.html) | 29
[ファイル](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/file-mnu.html) | 279
[時間](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/timing-mnu.html) | 16
[対話](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/timedlg-mnu.html) | 61
[同期](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/synch-mnu.html) | 42
[描画音声](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/plat-graphics-mnu.html) | 225
[アプリ制御](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/appctl-mnu.html) | 54
[報告書](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/plat-nireport-mnu.html) | 78
