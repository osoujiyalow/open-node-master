# NI公開資料とONMの一次照合

対象は31分野の454件。公開英語版の更新型資料を使用。Windows 2026 Q1固定版、エディション、追加製品の要否、実機動作は未検証。ONMの仕様変更は行っていない。

「個別比較」は記載した論点のみ本文と比較。「資料候補」の右端はONM側の要件であり、NIの挙動を示さない。「資料候補」は目次・名称で抽出し本文の取得を確認した段階で、機能の一致を意味しない。「再調査」は個別資料未確定。「独自要件」は直接対応を仮定しない。

個別比較 18件、再調査 88件、資料候補 326件、独自要件 22件

[ONMの入出力・異常時・合格条件](../../requirements/operation-specs.md)


## サブグラフ

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
ED-020 サブグラフ化 | 個別比較 | [Creating SubVIs from Sections of a VI](https://www.ni.com/docs/en-US/bundle/labview/page/creating-subvis-from-sections-of-a-vi.html) | NIは選択部分を呼出ノードに置換し外部配線を接続する。ONMは内部IDの維持も要求。選択が循環を生む場合の拒否を追加検討。
SUB-001 サブグラフ定義 | 個別比較 | [Creating VIs and SubVIs](https://www.ni.com/docs/en-US/bundle/labview/page/creating-vis-and-subvis.html) | NIは頻用処理をVIとして再利用可能。ONMでは定義IDと版を固定し、再帰群は一括登録。
SUB-002 入出力宣言 | 個別比較 | [Building the Connector Pane](https://www.ni.com/docs/en-US/bundle/labview/page/building-the-connector-pane.html) | NIはコネクタペーンで接続を定義。ONMは表示名から独立した端子IDを使う。
SUB-003 必須端子 | 個別比較 | [Setting Required, Recommended, and Optional Inputs and Outputs](https://www.ni.com/docs/en-US/bundle/labview/page/setting-required-recommended-and-optional-inputs-and-outputs.html) | NIも必須入力の未配線で実行不可。ONMでは拒否した端子IDを列挙する。
SUB-004 既定値 | 個別比較 | [Setting Required, Recommended, and Optional Inputs and Outputs](https://www.ni.com/docs/en-US/bundle/labview/page/setting-required-recommended-and-optional-inputs-and-outputs.html) | NIは推奨・任意端子の未配線を許す。既定値の選び方はこの資料だけでは未確認。ONMは未配線時だけ既定値を使う。
SUB-005 型別実装 | 個別比較 | [Polymorphic VIs](https://www.ni.com/docs/en-US/bundle/labview/page/polymorphic-vis.html) | NIは同じ端子パターンの複数実装を型に応じて使う。ONMは完全一致を優先し、無損失昇格を次候補にする。
SUB-006 再入呼出 | 個別比較 | [Reentrancy: Allowing Simultaneous Calls to the Same SubVI](https://www.ni.com/docs/en-US/bundle/labview/page/reentrancy-allowing-simultaneous-calls-to-the-same-subvi.html) | NIは複数のデータ領域を使い並行呼出可能。ONMは呼出ごとにローカル状態を独立させる。複製方式の同等性は未確認。
SUB-007 非再入呼出 | 個別比較 | [Reentrancy: Allowing Simultaneous Calls to the Same SubVI](https://www.ni.com/docs/en-US/bundle/labview/page/reentrancy-allowing-simultaneous-calls-to-the-same-subvi.html) | NIの非再入実行は同時に1件。ONMの受付順保証は別途検証が必要。
SUB-008 動的呼出 | 個別比較 | [Dynamically Loading and Dynamically Calling VIs](https://www.ni.com/docs/en-US/bundle/labview/page/dynamically-loading-and-calling-vis.html) | NIは実行時ロード・呼出をサポート。ONMは登録済み固定版の署名と実行権限を照合する。
SUB-009 再帰 | 個別比較 | [Creating a Recursive VI](https://www.ni.com/docs/en-US/bundle/labview/page/creating-a-recursive-vi.html) | NIは自分自身を直接または他のVI経由で呼べる。ONMは深さ上限を指定する。
SUB-010 制御された終了 | 個別比較 | [Abort VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/vi-server/vi/abort.html) | NIのAbort VIは最上位向けで、サブVIに対してはエラー1000。ONMの取消と後始末に直接置換できない。協調停止の別方式は未照合。
SUB-011 ヘルプ生成 | 個別比較 | [Documenting VIs](https://www.ni.com/docs/en-US/bundle/labview/page/documenting-vis.html) | NIはVIやオブジェクトの文書化・表示・出力に対応。ONMの署名からの自動生成と同一とは確認できない。

## IDE

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
IDE-001 プロジェクト作成 | 再調査 | — | 個別の根拠資料を要確認
IDE-002 再読込 | 再調査 | — | 個別の根拠資料を要確認
IDE-003 対象環境切替 | 再調査 | — | 個別の根拠資料を要確認
IDE-004 依存関係表示 | 資料候補 | [Dependencies](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/activex/project-item/target-item/dependencies.html) | 未解決参照は残し、既訪問 ID の再展開を止める。
IDE-005 相対パス解決 | 再調査 | — | 個別の根拠資料を要確認
IDE-006 フォルダ移動 | 再調査 | — | 個別の根拠資料を要確認
IDE-007 参照先修復 | 再調査 | — | 個別の根拠資料を要確認
IDE-008 検索置換 | 再調査 | — | 個別の根拠資料を要確認
IDE-009 差分表示 | 資料候補 | [Comparing VIs](https://www.ni.com/docs/en-US/bundle/labview/page/comparing-vis.html) | 片側だけの ID は追加または削除として扱う。
IDE-010 競合検出 | 資料候補 | [Resolving Project Conflicts](https://www.ni.com/docs/en-US/bundle/labview/page/resolving-project-conflicts.html) | 削除と編集の競合を残し、同じ値への変更は統合する。
IDE-011 設定分離 | 資料候補 | [Using Configuration File VIs](https://www.ni.com/docs/en-US/bundle/labview/page/using-configuration-file-vis.html) | 個人設定にある実行設定は無視して診断する。
IDE-012 無画面起動 | 資料候補 | [Predefined Command Line Operations](https://www.ni.com/docs/en-US/bundle/labview/page/predefined-command-line-operations.html) | 不正引数、検証失敗、未許可の実機操作は非ゼロで終了する。

## UI

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
UI-001 数値入力 | 資料候補 | [Numeric Controls and Numeric Indicators](https://www.ni.com/docs/en-US/bundle/labview/page/numeric-controls-and-indicators.html) | 編集中の負号だけでは更新せず、不正確定時は旧値を保持する。
UI-002 押しボタン | 資料候補 | [Boolean Controls and Indicators](https://www.ni.com/docs/en-US/bundle/labview/page/boolean-controls-and-indicators.html) | 重複押下を無視し、操作取消やフォーカス喪失時は解除する。
UI-003 トグル | 資料候補 | [Mechanical Action of Boolean Controls](https://www.ni.com/docs/en-US/bundle/labview/page/mechanical-action-boolean-controls.html) | 途中取消とキーの自動反復では反転しない。
UI-004 ランプ | 資料候補 | [Boolean Controls and Indicators](https://www.ni.com/docs/en-US/bundle/labview/page/boolean-controls-and-indicators.html) | 値未着を消灯と区別し、表示操作で入力値を変更しない。
UI-005 文字入力 | 資料候補 | [String Controls and Indicators](https://www.ni.com/docs/en-US/bundle/labview/page/string-controls-indicators.html) | 変換途中の通知を抑え、空文字と改行を許可する。
UI-006 列挙選択 | 資料候補 | [Enumerated Type Controls](https://www.ni.com/docs/en-US/bundle/labview/page/enumerated-type-controls.html) | 削除済み ID は未解決と表示し、先頭項目に切り替えない。
UI-007 スライダー | 資料候補 | [Slide](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/vi-server/generic/gobject/control/numeric/numericwithscale/slide.html) | 位置を 0〜1 に制限し、刻み 0 以下や逆転範囲は拒否する。
UI-008 ダイヤル | 資料候補 | [Numeric Controls and Numeric Indicators](https://www.ni.com/docs/en-US/bundle/labview/page/numeric-controls-and-indicators.html) | 角度境界は短い側の変化を採用し、上下限で停止する。
UI-009 ゲージ | 資料候補 | [Numeric Controls and Numeric Indicators](https://www.ni.com/docs/en-US/bundle/labview/page/numeric-controls-and-indicators.html) | 範囲外は針を端に留め超過を示し、同じ上下限を拒否する。
UI-010 表 | 再調査 | — | 個別の根拠資料を要確認
UI-011 タブ | 資料候補 | [Configuring Tab Control Pages Programmatically](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-tab-control-pages-programmatically.html) | 未知 ID は拒否し、空の一覧では未選択とする。
UI-012 ツリー | 資料候補 | [Creating a Tree Control](https://www.ni.com/docs/en-US/bundle/labview/page/creating-a-tree-control.html) | 親の循環と重複 ID を拒否する。
UI-013 波形グラフ | 資料候補 | [Waveform Graphs](https://www.ni.com/docs/en-US/bundle/labview/page/waveform-graphs.html) | 空列では軸のみ表示し、非有限標本の前後を結ばない。
UI-014 履歴チャート | 資料候補 | [Waveform Charts](https://www.ni.com/docs/en-US/bundle/labview/page/waveform-charts.html) | 容量 0 を拒否し、超過時は最古の標本から除く。
UI-015 XYグラフ | 資料候補 | [Graphs and Charts](https://www.ni.com/docs/en-US/bundle/labview/page/graphs-and-charts.html) | 長さ不一致を拒否し、空列同士なら軸のみ表示する。
UI-016 画像表示 | 再調査 | — | 個別の根拠資料を要確認
UI-017 表示桁設定 | 再調査 | — | 個別の根拠資料を要確認
UI-018 単位表示 | 資料候補 | [Units in LabVIEW](https://www.ni.com/docs/en-US/bundle/labview/page/units-in-labview.html) | 空単位では空白も付けず、ラベル変更で数値を換算しない。
UI-019 値の上下限 | 再調査 | — | 個別の根拠資料を要確認
UI-020 有効無効切替 | 再調査 | — | 個別の根拠資料を要確認
UI-021 サイズ追従 | 再調査 | — | 個別の根拠資料を要確認
UI-022 操作画面分離 | 資料候補 | [Building the Front Panel](https://www.ni.com/docs/en-US/bundle/labview/page/building-the-front-panel.html) | 参照切れは該当部品だけを無効化し、画面を閉じても実行を暗黙停止しない。

## ED

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
ED-001 ノード追加 | 再調査 | — | 個別の根拠資料を要確認
ED-002 ノード削除 | 資料候補 | [Deleting Objects](https://www.ni.com/docs/en-US/bundle/labview/page/deleting-objects.html) | 未知 ID は変更せず診断し、無関係な線は残す。
ED-003 位置変更 | 資料候補 | [Moving Objects](https://www.ni.com/docs/en-US/bundle/labview/page/moving-objects.html) | 非有限座標を拒否し、配線端点の ID は維持する。
ED-004 端子配線 | 資料候補 | [Automatically Wiring Objects](https://www.ni.com/docs/en-US/bundle/labview/page/automatically-wiring-objects.html) | 単一入力の二重接続や不正な向きを拒否する。
ED-005 配線削除 | 再調査 | — | 個別の根拠資料を要確認
ED-006 配線分岐 | 再調査 | — | 個別の根拠資料を要確認
ED-007 型検査 | 再調査 | — | 個別の根拠資料を要確認
ED-008 循環検出 | 資料候補 | [Creating Cycles Among Nodes](https://www.ni.com/docs/en-US/bundle/labview/page/creating-cycles-among-nodes.html) | 自己依存を検出し、明示した前回値からの読出しを同段階の依存から除く。
ED-009 ズーム | 再調査 | — | 個別の根拠資料を要確認
ED-010 パン | 再調査 | — | 個別の根拠資料を要確認
ED-011 検索 | 再調査 | — | 個別の根拠資料を要確認
ED-012 取消 | 資料候補 | [Setting Undo](https://www.ni.com/docs/en-US/bundle/labview/page/setting-undo.html) | 履歴が空なら無変更。関連する意味と配置を同時に復元する。
ED-013 再適用 | 再調査 | — | 個別の根拠資料を要確認
ED-014 全体表示 | 資料候補 | [Navigation Window](https://www.ni.com/docs/en-US/bundle/labview/page/navigation-window.html) | 空図面は等倍で原点中心。余白で表示領域が消える指定を拒否する。
ED-015 複数選択 | 資料候補 | [Selecting Objects](https://www.ni.com/docs/en-US/bundle/labview/page/selecting-objects.html) | 境界一致を含め、逆方向のドラッグでも同じ範囲を使う。
ED-016 複製 | 再調査 | — | 個別の根拠資料を要確認
ED-017 自動整列 | 資料候補 | [Aligning Objects After Placement](https://www.ni.com/docs/en-US/bundle/labview/page/aligning-objects.html) | 選択が 1 個以下なら無変更。端子と接続関係を維持する。
ED-018 配線経路変更 | 再調査 | — | 個別の根拠資料を要確認
ED-019 注釈 | 資料候補 | [Creating Free Labels](https://www.ni.com/docs/en-US/bundle/labview/page/creating-free-labels.html) | 空白だけの本文は拒否し、記号や改行は文字として保持する。

## TYP

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
TYP-001 符号付き整数 | 資料候補 | [To Byte Integer Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/to-byte-integer.html) | 範囲は −2^(w−1) 〜 2^(w−1)−1。演算結果も範囲外なら拒否する。
TYP-002 符号なし整数 | 資料候補 | [Assert Unsigned Integer Type VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/typeassert/assert-unsigned-integer-type-vim.html) | 上限は 2^w−1。負値と上限超過を拒否する。
TYP-003 単精度実数 | 資料候補 | [To Single Precision Float Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/to-single-precision-float.html) | 符号付きゼロと非正規化数を保持し、有限値が無限大に丸まる場合は診断する。
TYP-004 倍精度実数 | 資料候補 | [To Double Precision Float Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/to-double-precision-float.html) | NaN と正負の無限大を区別し、有限値が無限大に丸まる場合は診断する。
TYP-005 複素数 | 資料候補 | [Complex Numbers](https://www.ni.com/docs/en-US/bundle/labview/page/complex-numbers.html) | 異なる成分型は共通型を決めてから構築し、非有限値は成分ごとに保持する。
TYP-006 固定小数点 | 資料候補 | [Fixed-Point Numbers](https://www.ni.com/docs/en-US/bundle/labview/page/fixed-point-numbers.html) | 0 ≤ f < w とし、格納範囲を超える結果を拒否する。
TYP-007 真偽値 | 資料候補 | [Boolean](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/vi-server/generic/gobject/control/boolean.html) | 数値、文字列、未設定値を暗黙変換しない。
TYP-008 文字列 | 資料候補 | [String Constant](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/constants/string.html) | 空文字を許可し、不正な UTF-8 は先頭の不正バイト位置を返す。
TYP-009 バイト列 | 資料候補 | [Byte Array To String Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/byte-array-to-string.html) | 空列、ゼロ、非 UTF-8 データを許可する。
TYP-010 パス | 資料候補 | [Path Constant](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/constants/path.html) | 空文字と NUL を拒否し、親ディレクトリ要素は保持する。
TYP-011 時刻 | 資料候補 | [Time Stamp Constant](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/constants/time-stamp.html) | ナノ秒は 0〜999999999。負の時刻は秒を負の方向へ切り下げる。
TYP-012 列挙体 | 資料候補 | [Enumerated Type Controls](https://www.ni.com/docs/en-US/bundle/labview/page/enumerated-type-controls.html) | 未登録 ID と定義内の重複 ID を拒否する。
TYP-013 ビット集合 | 再調査 | — | 個別の根拠資料を要確認
TYP-014 レコード | 資料候補 | [Cluster Constant](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/constants/cluster.html) | 必須項目の欠落、重複、未知項目、型不一致を拒否する。
TYP-015 多次元配列 | 再調査 | — | 個別の根拠資料を要確認
TYP-016 集合 | 資料候補 | [Sharing Palette Sets](https://www.ni.com/docs/en-US/bundle/labview/page/sharing-palette-sets.html) | 空集合を許可し、同値関係を定義できない型を拒否する。
TYP-017 辞書 | 資料候補 | [Collection Maps](https://www.ni.com/docs/en-US/bundle/labview/page/grouping-data-with-collection-maps.html) | 構築時の重複キーを拒否し、未登録キーの検索は None を返す。
TYP-018 波形 | 資料候補 | [Waveform Data Type](https://www.ni.com/docs/en-US/bundle/labview/page/waveform-data-type.html) | dt は有限かつ正とし、空標本では開始と間隔のみ保持する。
TYP-019 参照 | 資料候補 | [RefNum](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/vi-server/generic/gobject/control/refnum.html) | 解放済み、世代違い、型違いの参照は使用を拒否する。
TYP-020 動的値 | 資料候補 | [Variant Data](https://www.ni.com/docs/en-US/bundle/labview/page/variant-data.html) | 取り出し時の暗黙変換を禁止し、不一致なら実型と要求型を報告する。
TYP-021 型定義 | 資料候補 | [Creating Type Definitions and Strict Type Definitions](https://www.ni.com/docs/en-US/bundle/labview/page/creating-type-definitions-and-strict-type-definitions.html) | 同一 ID・同一版の異なる定義、未解決参照、値の無限再帰を拒否する。
TYP-022 型変換 | 資料候補 | [Numeric Conversion](https://www.ni.com/docs/en-US/bundle/labview/page/numeric-conversion.html) | 丸め後の範囲超過と非有限値の整数化を拒否する。
TYP-023 数値昇格 | 資料候補 | [Coercion Dots](https://www.ni.com/docs/en-US/bundle/labview/page/coercion-dots.html) | 実際の入力値で型を変えず、共通型がなければ明示変換を求める。

## CTL

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
CTL-001 回数指定ループ | 資料候補 | [For Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html) | 負数と非整数は拒否
CTL-002 条件ループ | 資料候補 | [While Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/while-loop.html) | 判定未配線は拒否、取消時は後始末へ
CTL-003 条件分岐 | 資料候補 | [Case Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/case-structure.html) | 片側の出力欠落を拒否
CTL-004 列挙分岐 | 資料候補 | [Case Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/case-structure.html) | 網羅漏れで既定分岐もなければ拒否
CTL-005 順次領域 | 資料候補 | [Flat Sequence Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/flat-sequence.html) | 失敗後の通常領域を飛ばし後始末は実行
CTL-006 イベント待機 | 資料候補 | [Event Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/event-structure.html) | 購読解除は閉鎖として返す
CTL-007 早期終了 | 資料候補 | [For Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html) | ループ外での使用を拒否
CTL-008 配列自動展開 | 資料候補 | [For Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html) | 異なる長さは既定で拒否し最短打切りは明示指定
CTL-009 結果自動収集 | 資料候補 | [Conditionally Writing Values to Loop Output Tunnels](https://www.ni.com/docs/en-US/bundle/labview/page/conditionally-writing-values-to-loop-output-tunnels.html) | 混在型を拒否
CTL-010 ループ境界端子 | 資料候補 | [Conditionally Writing Values to Loop Output Tunnels](https://www.ni.com/docs/en-US/bundle/labview/page/conditionally-writing-values-to-loop-output-tunnels.html) | 出力未定義の経路を報告
CTL-011 フィードバック | 資料候補 | [Feedback Nodes: Storing Data between Loop Iterations](https://www.ni.com/docs/en-US/bundle/labview/page/feedback-nodes-storing-data-between-loop-iterations.html) | 遅延なしの循環を拒否
CTL-012 条件付き無効化 | 資料候補 | [Conditional Disable Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/conditional-disable-structure.html) | 複数有効または不明条件を拒否
CTL-013 タイミング指定領域 | 資料候補 | [Timed Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/timed-loop.html) | 未対応の厳密保証は拒否

## NUM

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
NUM-001 数値定数 | 資料候補 | [DBL Numeric Constant VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/dlg-ctls-llb/dbl-numeric-constant.html) | 末尾の余分な文字、非有限値、型の範囲超過を編集時に拒否
NUM-002 加算 | 資料候補 | [Add Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/add.html) | 共通型なし、整数桁あふれ、非有限の実数入力・結果はエラー
NUM-003 減算 | 資料候補 | [Subtract Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/subtract.html) | 共通型なし、整数の範囲超過、非有限の実数入力・結果はエラー
NUM-004 乗算 | 資料候補 | [Multiply Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/multiply.html) | 共通型なし、整数桁あふれ、非有限の実数入力・結果はエラー
NUM-005 除算 | 個別比較 | [Divide Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/divide.html) | NIは配列やクラスタも対象。ONMの当該仕様はf64の商で、配列の要素別処理は未規定。
NUM-006 商と余り | 個別比較 | [Quotient & Remainder Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/quotient-remainder.html) | NIは商を負の無限大方向、ONMはゼロ方向に丸める。−7÷3 の商は順に −3 と −2。
NUM-007 符号反転 | 資料候補 | [Negate Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/negate.html) | 符号付き整数の最小値と非有限値はエラー。浮動小数点のゼロも符号を反転
NUM-008 絶対値 | 資料候補 | [Absolute Value Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/absolute-value.html) | 符号付き整数の最小値と非有限値はエラー。負のゼロは正のゼロへ変換
NUM-009 逆数 | 資料候補 | [Reciprocal Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/reciprocal.html) | ±0、非有限の入力・結果はエラー
NUM-010 累乗 | 資料候補 | [Power Of X Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/power-of-x.html) | 0 の0乗と負数乗、負の底の非整数乗、非有限の入力・結果はエラー
NUM-011 平方根 | 資料候補 | [Square Root Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/square-root.html) | 負数と非有限値はエラー。±0 は +0 を返す
NUM-012 対数 | 資料候補 | [Natural Logarithm Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/natural-logarithm.html) | x≤0、b≤0、b=1、非有限の入力・結果はエラー
NUM-013 指数 | 資料候補 | [Exponential Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/exponential.html) | 非有限の入力・結果はエラー。小さな正の結果が丸めで +0 になる場合は許容
NUM-014 正弦 | 資料候補 | [Sine Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/sine.html) | 非有限の角度はエラー。負角も許可
NUM-015 余弦 | 資料候補 | [Cosine Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/cosine.html) | 非有限の角度はエラー。負角も許可
NUM-016 正接 | 資料候補 | [Tangent Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tangent.html) | 非有限の入力・結果はエラー。極の近傍は有限なら値を切り詰めない
NUM-017 逆三角関数 | 資料候補 | [Inverse Sine Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/inverse-sine.html) | 非有限値は全種で拒否。asin と acos は閉区間 [-1,1] 外を拒否
NUM-018 丸め | 個別比較 | [Round To Nearest Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/round-to-nearest.html) | 中間値を偶数側に丸める点が共通。2.5 は 2。
NUM-019 切り上げ | 資料候補 | [Round Toward +Infinity Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/round-toward-infinity-2.html) | 非有限値はエラー。整数値は変更しない
NUM-020 切り捨て | 資料候補 | [Round Toward -Infinity Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/round-toward-infinity.html) | 非有限値はエラー。整数値は変更しない
NUM-021 乱数 | 資料候補 | [Random Number (0-1) Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/random-number-0-1.html) | 範囲は0以上1未満。シード0も有効。異なる方式・版の状態は拒否。暗号用途は対象外
NUM-022 複素数合成 | 資料候補 | [Re/Im To Complex Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/re-im-to-complex.html) | 成分型の混在は TYP-023 で揃える。非有限値とゼロの符号を成分ごとに保持
NUM-023 実虚部分離 | 資料候補 | [Complex To Re/Im Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/complex-to-re-im.html) | 非有限値も成分ごとに出力。精度とゼロの符号を維持

## ARR

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
ARR-001 配列初期化 | 資料候補 | [Initialize Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/initialize-array.html) | 長さ0の軸も保持する。要素数や必要バイト数が上限を超えたら確保前に失敗する
ARR-002 配列サイズ取得 | 資料候補 | [Array Size Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/array-size.html) | 空配列でも全軸の長さを返し、総要素数は0とする
ARR-003 配列要素取得 | 個別比較 | [Index Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/index-array.html) | NIは空配列で型の既定値を返す。ONMは空配列の要素参照を拒否。
ARR-004 配列構築 | 資料候補 | [Build Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/build-array.html) | 型が異なる入力や形状の不一致は端子を示して拒否する。入力端子を1個以上必要とする
ARR-005 部分配列取得 | 資料候補 | [Array Subset](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/array-subset.html) | 負の位置や残りを超える長さは軸番号付きで拒否。軸末尾の直後は長さ0だけ許可する
ARR-006 配列要素置換 | 資料候補 | [Replace Array Subset](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/replace-array-subset.html) | 負数または軸長以上の添字は該当軸を報告する。入力配列は変更しない
ARR-007 配列への挿入 | 資料候補 | [Insert Into Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/insert-into-array.html) | 位置が軸長なら末尾に追加し、負数か軸長超過なら軸0を報告。結果の長さが上限を超えたら失敗する
ARR-008 配列から削除 | 資料候補 | [Delete From Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/delete-from-array.html) | 開始位置は0から軸長まで許可し、範囲外や残数超過なら軸0を報告。個数0は変更なし
ARR-009 配列の転置 | 資料候補 | [Transpose 2D Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/transpose-2d-array.html) | 空の軸も交換する。2次元以外の入力は型検査で拒否する
ARR-010 配列の次元変更 | 資料候補 | [Reshape Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/reshape-array.html) | 新形状の総要素数が一致しない場合や積が上限を超える場合は拒否。補充や切り捨ては行わない
ARR-011 配列の並べ替え | 資料候補 | [Sort 1D Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/sort-1d-array.html) | NaN を含む場合は最初の該当位置を報告。空列は空のまま返す
ARR-012 配列内検索 | 資料候補 | [Search 1D Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/search-1d-array.html) | 開始位置が軸長または一致なしなら None、負数か軸長超過なら軸0を報告する
ARR-013 連結 | 資料候補 | [Build Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/build-array.html) | 軸が0以上 N 未満でない場合や他軸の長さが異なる場合は該当軸を報告。長さの加算あふれは拒否する
ARR-014 反転 | 資料候補 | [Reverse 1D Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/reverse-1d-array.html) | 負数か N 以上の軸は報告。軸長0または1では入力と同じ値を返す
ARR-015 回転 | 資料候補 | [Rotate 1D Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/rotate-1d-array.html) | 空列は剰余を求めず [] を返す。空でなければ軸長を法として移動量を正規化する
ARR-016 重複除去 | 再調査 | — | 個別の根拠資料を要確認
ARR-017 行列分離 | 再調査 | — | 個別の根拠資料を要確認
ARR-018 間引き | 資料候補 | [Decimate 1D Array](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/decimate-1d-array.html) | 間隔0は拒否。開始位置が軸長なら []、負数か軸長超過なら軸0を報告。次の位置が表現範囲を超える前に終了する
ARR-019 最大最小 | 資料候補 | [Array Max & Min Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/array-max-min.html) | 空列は極値なしのエラー。比較不能な型を拒否し、NaN は最初の該当位置を報告する
ARR-020 抽出条件指定 | 再調査 | — | 個別の根拠資料を要確認

## STR

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
STR-001 連結 | 資料候補 | [Concatenate Strings](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/concatenate-strings.html) | 空列は空文字。UTF-8の合計バイト数が出力上限を超える場合は生成前に拒否する
STR-002 長さ取得 | 個別比較 | [String Length Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/string-length.html) | NIはバイト数、ONMはUnicodeスカラー数。UTF-8の「あ」なら3と1。
STR-003 部分文字列 | 個別比較 | [String Subset Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/string-subset.html) | NIの位置と長さはバイト単位。ONMはUnicodeスカラー単位。UTF-8の「あB」のBは位置3と1。
STR-004 分割 | 資料候補 | [Search/Split String Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/search-split-string.html) | 空の区切りは拒否する。入力が空なら空文字1件を返す
STR-005 検索 | 資料候補 | [Match Pattern Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/match-pattern.html) | 空の検索語と末尾を超える開始位置を拒否する。未検出はNoneとする
STR-006 置換 | 資料候補 | [Search and Replace String Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/search-and-replace-string.html) | 空の検索語は拒否し、空の置換語は削除として扱う。置換後の語を再検索しない
STR-007 正規表現 | 資料候補 | [Special Characters for Match Regular Expression and Search and Replace String](https://www.ni.com/docs/en-US/bundle/labview/page/special-characters-for-match-regular-expression-and-search-and-replace-string.html) | 不正構文や未対応の後方参照は診断し、未検出のNoneと区別する。長さ0の一致も許可する
STR-008 大小変換 | 資料候補 | [To Upper Case Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/to-upper-case.html) | 変換で長さが増える場合も全結果を保持し、出力上限を超えたら切り詰めず拒否する
STR-009 空白除去 | 資料候補 | [Trim Whitespace VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/error-llb/trim-whitespace-vi.html) | 内部の空白を保持し、全て空白なら空文字を返す
STR-010 数値化 | 資料候補 | [Decimal String To Number Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/decimal-string-to-number.html) | 空白・桁区切り・末尾の余分な文字・符号なし型の負号・範囲超過・非有限値を拒否する。小数部と指数部は指定時にそれぞれ1桁以上の数字を必要とする
STR-011 書式化 | 資料候補 | [Format Into String](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/format-into-string.html) | 非有限値、桁数18超を拒否する。桁数0では小数点を付けない
STR-012 バイト変換 | 資料候補 | [String To Byte Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/string-to-byte-array.html) | 不正なUTF-8は最初の不正列の開始バイト位置を0起点で報告し、代替文字に置き換えない
STR-013 文字コード変換 | 再調査 | — | 個別の根拠資料を要確認
STR-014 区切り表読込 | 資料候補 | [Spreadsheet String To Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/spreadsheet-string-to-array.html) | 空入力は0行0列。末尾改行で余分な行を作らない。区切りに引用符・CR・LFは不可。閉じ忘れ、不正な引用や列数不一致には行と列を報告する
STR-015 区切り表出力 | 資料候補 | [Array To Spreadsheet String Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/array-to-spreadsheet-string.html) | 区切りに二重引用符・CR・LFは不可。0行0列は空文字、片方の次元だけが0の表は形状を復元できないため拒否する

## LOG

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
LOG-001 一致 | 資料候補 | [Equal? Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/equal.html) | 共通型を一意に決められない場合は明示変換を要求。浮動小数点の比較に許容差を設けず、NaNは自身とも一致しない。
LOG-002 不一致 | 資料候補 | [Not Equal? Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/not-equal.html) | 型エラーはそのまま報告。片方でもNaNならtrue。
LOG-003 より大きい | 資料候補 | [Greater? Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/greater.html) | 複素数は拒否。等値または片方でもNaNならfalse。
LOG-004 より小さい | 資料候補 | [Less? Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/less.html) | 複素数は拒否。等値または片方でもNaNならfalse。
LOG-005 以上 | 資料候補 | [Greater Or Equal? Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/greater-or-equal.html) | 複素数は拒否。片方でもNaNならfalse。
LOG-006 以下 | 資料候補 | [Less Or Equal? Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/less-or-equal.html) | 複素数は拒否。片方でもNaNならfalse。
LOG-007 範囲判定 | 資料候補 | [In Range and Coerce Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/in-range-and-coerce.html) | L>Hまたは端点がNaNならエラー。xがNaNならfalse。L=Hでは両端を含む場合だけ一致値を許容。
LOG-008 範囲制限 | 資料候補 | [In Range and Coerce Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/in-range-and-coerce.html) | L>HまたはいずれかがNaNならエラー。L=Hを許可。
LOG-009 条件選択 | 資料候補 | [Select Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/select.html) | 両値の型が両立しなければ拒否。選択しない側の実行も省略せず、入力エラーは伝播する。
LOG-010 論理積 | 資料候補 | [And Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/and.html) | 数値からの暗黙変換を拒否。aがfalseでもbの到着を待ち、入力エラーを伝播する。
LOG-011 論理和 | 資料候補 | [Or Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/or.html) | 数値からの暗黙変換を拒否。aがtrueでもbの到着を待ち、入力エラーを伝播する。
LOG-012 排他的論理和 | 資料候補 | [Exclusive Or Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/exclusive-or.html) | 整数のビット演算には転用せず、bool以外は拒否。
LOG-013 否定 | 資料候補 | [Not Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/not.html) | 0、1や文字列を真偽値とみなさず型エラーを報告。
LOG-014 ビットシフト | 資料候補 | [Logical Shift Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/logical-shift.html) | k=0で元の値。k≥Wは拒否し、移動量を自動で剰余化しない。
LOG-015 ビット回転 | 資料候補 | [Rotate Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/rotate.html) | 回転量はkをWで割った余り。0または幅の倍数なら元の値。
LOG-016 ビット抽出 | 資料候補 | [Number To Boolean Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/number-to-boolean-array.html) | p≥W、n=0、n>W−pは拒否。全幅の抽出を許可。
LOG-017 全要素判定 | 資料候補 | [And Array Elements Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/and-array-elements.html) | 要素数0はtrue。真偽値以外の要素型を拒否。

## VAR

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
VAR-001 ローカル状態 | 資料候補 | [Local Variables](https://www.ni.com/docs/en-US/bundle/labview/page/local-variables.html) | スコープ外参照は拒否
VAR-002 共有状態 | 資料候補 | [Global Variables](https://www.ni.com/docs/en-US/bundle/labview/page/global-variables.html) | 更新競合を通知し上書きしない
VAR-003 初期化 | 資料候補 | [Resetting the Initial Value of Shift Registers](https://www.ni.com/docs/en-US/bundle/labview/page/resetting-the-initial-value-of-shift-registers.html) | 初期値の型不一致は拒否
VAR-004 前回値保持 | 資料候補 | [Shift Registers: Passing Values between Loop Iterations](https://www.ni.com/docs/en-US/bundle/labview/page/shift-registers-passing-values-between-loop-iterations.html) | 反復失敗時は更新を取り消す
VAR-005 複数回前の参照 | 資料候補 | [Shift Registers: Passing Values between Loop Iterations](https://www.ni.com/docs/en-US/bundle/labview/page/shift-registers-passing-values-between-loop-iterations.html) | 履歴不足は欠損を返す
VAR-006 状態リセット | 資料候補 | [Resetting the Initial Value of Shift Registers](https://www.ni.com/docs/en-US/bundle/labview/page/resetting-the-initial-value-of-shift-registers.html) | 更新中なら確定境界まで待つ
VAR-007 状態保持サブグラフ | 資料候補 | [Reentrancy: Allowing Simultaneous Calls to the Same SubVI](https://www.ni.com/docs/en-US/bundle/labview/page/reentrancy-allowing-simultaneous-calls-to-the-same-subvi.html) | 不明操作で状態を変えない
VAR-008 排他的更新 | 再調査 | — | 個別の根拠資料を要確認
VAR-009 インスタンス分離 | 資料候補 | [Reentrancy: Allowing Simultaneous Calls to the Same SubVI](https://www.ni.com/docs/en-US/bundle/labview/page/reentrancy-allowing-simultaneous-calls-to-the-same-subvi.html) | 終了済みIDを拒否

## TIM

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
TIM-001 相対待機 | 資料候補 | [Wait (ms) Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/wait-ms.html) | 負値は拒否、取消時は即時復帰
TIM-002 周期境界待機 | 資料候補 | [Wait Until Next ms Multiple Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/wait-until-next-ms-multiple.html) | 周期ゼロを拒否
TIM-003 経過時間 | 資料候補 | [Tick Count (ms) Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tick-count-ms.html) | 逆順や異種時計を拒否
TIM-004 単調時計 | 資料候補 | [Tick Count (ms) Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tick-count-ms.html) | 再起動前の時刻との比較を拒否
TIM-005 現在時刻 | 資料候補 | [Get Date/Time In Seconds Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/get-date-time-in-seconds.html) | 取得不能なら欠損を通知
TIM-006 日時変換 | 資料候補 | [Format Date/Time String Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/format-date-time-string.html) | 未知の地域と不正書式を拒否
TIM-007 タイムアウト | 資料候補 | [Dequeue Element Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/dequeue-element.html) | 取消と期限切れを区別
TIM-008 期限超過検出 | 資料候補 | [Timed Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/timed-loop.html) | 時刻基準の混在を拒否
TIM-009 実測周期記録 | 資料候補 | [Controlling the Timing on Loops](https://www.ni.com/docs/en-US/bundle/labview/page/controlling-the-timing-on-loops.html) | 逆順を検出し該当区間を無効化
TIM-010 ジッター集計 | 資料候補 | [Avoid Jitter](https://www.ni.com/docs/en-US/bundle/labview-real-time-module/page/avoid-jitter-real-time-module.html) | 有効標本ゼロなら未計測

## SYN

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
SYN-001 依存順序判定 | 資料候補 | [Block Diagram Data Flow](https://www.ni.com/docs/en-US/bundle/labview/page/block-diagram-data-flow.html) | 循環時は該当IDを返す
SYN-002 並列候補の抽出 | 資料候補 | [Block Diagram Data Flow](https://www.ni.com/docs/en-US/bundle/labview/page/block-diagram-data-flow.html) | 同一排他資源なら直列化
SYN-003 順序制約 | 資料候補 | [Flat Sequence Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/flat-sequence.html) | 自己参照と逆向きの循環を拒否
SYN-004 キュー生成 | 資料候補 | [Obtain Queue Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/obtain-queue.html) | 容量ゼロを拒否
SYN-005 キュー送信 | 資料候補 | [Enqueue Element Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/enqueue-element.html) | 満杯時は期限まで待ち失敗時は未挿入
SYN-006 キュー受信 | 資料候補 | [Dequeue Element Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/dequeue-element.html) | 閉鎖時は待機解除
SYN-007 キュー破棄 | 資料候補 | [Release Queue Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/release-queue.html) | 二重解放は無操作
SYN-008 キュー残数 | 資料候補 | [Get Queue Status Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/get-queue-status.html) | 閉鎖後は無効を返す
SYN-009 最新値通知 | 資料候補 | [Send Notification Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/send-notification.html) | 切断済み購読者を除外
SYN-010 セマフォ | 資料候補 | [Acquire Semaphore VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/semaphor-llb/acquire-semaphore-vi.html) | 期限切れでは枠を消費しない
SYN-011 バリア | 資料候補 | [Wait at Rendezvous VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/rendezvs-llb/wait-at-rendezvous-vi.html) | 取消で同世代全員を解除
SYN-012 排他区間 | 再調査 | — | 個別の根拠資料を要確認
SYN-013 有界バッファ | 資料候補 | [Obtain Queue Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/obtain-queue.html) | 上限超過は方針に従い待機または拒否
SYN-014 過負荷時の破棄 | 資料候補 | [Lossy Enqueue Element Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/lossy-enqueue-element.html) | 破棄許可なしでは上書きしない
SYN-015 キャンセル合流 | 再調査 | — | 個別の根拠資料を要確認

## EVT

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
EVT-001 イベント生成 | 資料候補 | [Create User Event Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/create-user-event.html) | 未定義型を拒否
EVT-002 登録 | 資料候補 | [Register For Events](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/register-for-events.html) | 同じ購読の重複を拒否
EVT-003 登録解除 | 資料候補 | [Unregister For Events Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/unregister-for-events.html) | 解除済みなら無操作
EVT-004 発火 | 資料候補 | [Generate User Event Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/generate-user-event.html) | 型不一致は全配送を拒否
EVT-005 値変更通知 | 資料候補 | [Configuring Events Handled by the Event Structure](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-events-handled-by-the-event-structure.html) | 通知の再帰を検出
EVT-006 キー入力 | 資料候補 | [Configuring Events Handled by the Event Structure](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-events-handled-by-the-event-structure.html) | IME変換中のショートカットを抑止
EVT-007 マウス入力 | 資料候補 | [Configuring Events Handled by the Event Structure](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-events-handled-by-the-event-structure.html) | 範囲外のドロップを取消
EVT-008 終了要求 | 再調査 | — | 個別の根拠資料を要確認
EVT-009 イベント抑止 | 資料候補 | [One Case Handling Multiple Filter Events](https://www.ni.com/docs/en-US/bundle/labview/page/one-case-handling-multiple-filter-events.html) | 例外時にも元の状態を復元
EVT-010 待機解除 | 資料候補 | [Event Structure](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/event-structure.html) | 解除済みの場合は無操作

## IO

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
IO-001 ファイル作成 | 資料候補 | [Open/Create/Replace File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/open-create-replace-file.html) | 同名既存、リンク経由の領域外参照、権限不足は作成前に拒否する。
IO-002 読込 | 資料候補 | [Read from Text File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/read-from-text-file.html) | 要求長0は空列と false。読取途中の障害は取得済みバイト数とエラーを返す。
IO-003 書込 | 資料候補 | [Write to Text File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/write-to-text-file.html) | 容量不足時は反映済みの長さと失敗を返し、その分だけ位置を進める。
IO-004 追記 | 再調査 | — | 個別の根拠資料を要確認
IO-005 シーク | 資料候補 | [Set File Position Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/set-file-position.html) | 先頭より前、末尾より後、移動不可なら元の位置を保持して失敗する。
IO-006 閉じる | 資料候補 | [Close File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/close-file.html) | 書き出し失敗でも解放を試み、両方のエラーを保持する。二重解放は既に終了と返す。
IO-007 フォルダ列挙 | 資料候補 | [List Folder Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/list-folder.html) | リンクは種別だけ返し追跡しない。列挙できない場合は空結果と区別して失敗する。
IO-008 ファイル選択 | 資料候補 | [File Dialog](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/express/express-input/filedialogblock-llb/file-dialog-source-vi.html) | 取消は None、UI がない場合は利用不可。選択だけで作成や読書きの権限を付与しない。
IO-009 テキスト入出力 | 資料候補 | [Read from Text File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/read-from-text-file.html) | 読取は現在位置から末尾まで。不正な符号列は開始位置からのバイト番号を返す。
IO-010 CSV | 資料候補 | [Read Delimited Spreadsheet VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/file-llb/read-delimited-spreadsheet-vi.html) | 閉じない引用符や列数の不一致はレコード番号付きで拒否。引用符自体は二重化する。
IO-011 バイナリ | 資料候補 | [Read from Binary File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/read-from-binary-file.html) | 幅の整数倍でない入力は余った先頭バイトの位置を返す。可変長型は拒否する。
IO-012 JSON | 資料候補 | [Flatten To JSON Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/flatten-to-json.html) | 同一オブジェクト内の重複キー、末尾の余分な値、非有限数は拒否する。
IO-013 XML | 再調査 | — | 個別の根拠資料を要確認
IO-014 設定ファイル | 資料候補 | [Open Config Data VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/config-llb/open-config-data-vi.html) | 未知キー、重複、型違いは適用前に拒否し、現行設定を維持する。
IO-015 測定データ記録 | 資料候補 | [TDMS Write Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tdms-write.html) | 末尾の不完全なブロックは未確定として報告し、直前までの確定データを読めるようにする。
IO-016 TDMS連携 | 資料候補 | [TDMS Open Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tdms-open.html) | アダプタ不在や未対応型は明示して中止し、無断で型を縮小しない。
IO-017 一時ファイル | 資料候補 | [Temporary Directory Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/temporary-directory.html) | 名前衝突は別名で再試行し、削除失敗は残ったパスを報告する。
IO-018 安全な置換 | 資料候補 | [Open/Create/Replace File Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/open-create-replace-file.html) | 原子的置換を使えない場合は拒否する。切替前の失敗では旧内容を保持し、一時ファイルを片付ける。

## MAT

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
MAT-001 平均 | 資料候補 | [Mean VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/baseanly-llb/mean-vi.html) | 空列・非有限値は拒否し、欠測を黙って除外しない。
MAT-002 分散 | 資料候補 | [Std Deviation and Variance VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/baseanly-llb/std-deviation-and-variance-vi.html) | d は0か1に限定し、N≤d または非有限値は拒否。
MAT-003 標準偏差 | 資料候補 | [Standard Deviation PtByPt VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/ptbypt/probability-statistics-llb/standard-deviation-ptbypt-vi.html) | MAT-002 の失敗を伝播し、定数列は有効な標本数なら0。
MAT-004 中央値 | 資料候補 | [Median VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/baseanly-llb/median-vi.html) | 空列・非有限値は拒否。入力順は変更しない。
MAT-005 分位点 | 再調査 | — | 個別の根拠資料を要確認
MAT-006 ヒストグラム | 資料候補 | [Histogram VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/baseanly-llb/histogram-vi.html) | 境界は2個以上かつ狭義昇順。非有限値は拒否し、空標本は全度数0。
MAT-007 相関 | 資料候補 | [Correlation Coefficient VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/gmath/statdist-llb/correlation-coefficient-vi.html) | 長さ違い、2点未満、非有限値、いずれかの分散が0なら拒否。
MAT-008 共分散 | 資料候補 | [Covariance Matrix VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/gmath/statdist-llb/covariance-matrix-vi.html) | 長さ違い、非有限値、d が0と1以外、N≤d を拒否。
MAT-009 乱数分布 | 資料候補 | [Gaussian White Noise VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/1siggen-llb/gaussian-white-noise-vi.html) | 非有限パラメータ、一様の a≥b、正規の b<0 は拒否。正規の b=0 は乱数を消費しない。
MAT-010 行列積 | 再調査 | — | 個別の根拠資料を要確認
MAT-011 連立方程式 | 資料候補 | [Solve Linear Equations VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/7linalg-llb/solve-linear-equations-vi.html) | n=0、形状不一致、非有限値、ゼロピボットでは解を出さない。
MAT-012 固有値 | 資料候補 | [Eigenvalues and Vectors VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/7linalg-llb/eigenvalues-and-vectors-vi.html) | n=0、非正方、非有限値を拒否。未収束時は成功扱いにしない。
MAT-013 補間 | 資料候補 | [Interpolate 1D Array Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/interpolate-1d-array.html) | 2点未満、長さ違い、x が狭義昇順でない場合、非有限値、範囲外を拒否。
MAT-014 外挿 | 再調査 | — | 個別の根拠資料を要確認
MAT-015 最小二乗 | 資料候補 | [Linear Fit VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/6fits-llb/linear-fit-vi.html) | 列独立かつ m≥n≥1 を要求し、非有限値と形状違いを拒否。
MAT-016 曲線近似 | 資料候補 | [Nonlinear Curve Fit VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/gmath/numericaloptimization/nonlinear-curve-fit-vi.html) | 長さ違い、相異なる x が d+1 個未満、非有限値と計算の桁あふれは拒否。
MAT-017 数値積分 | 資料候補 | [Integral x(t) VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/integral-x-t-vi.html) | 2点未満、長さ違い、非有限値、狭義昇順でない x は拒否。
MAT-018 数値微分 | 資料候補 | [Derivative x(t) VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/derivative-x-t-vi.html) | 非有限値、h≤0、2点未満を拒否。2点なら同じ傾きを両端に返す。
MAT-019 最適化 | 再調査 | — | 個別の根拠資料を要確認
MAT-020 微分方程式 | 資料候補 | [Solving ODEs in LabVIEW](https://www.ni.com/docs/en-US/bundle/labview/page/ode-solvers-in-labview.html) | h≤0 と非有限値は拒否。n=0 では右辺を呼ばない。
MAT-021 多項式 | 再調査 | — | 個別の根拠資料を要確認
MAT-022 幾何演算 | 再調査 | — | 個別の根拠資料を要確認

## SIG

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
SIG-001 波形構築 | 資料候補 | [Build Waveform](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/build-waveform.html) | dt は正かつ有限。空列では時刻情報のみ保持する。
SIG-002 時間軸抽出 | 資料候補 | [Get Waveform Time Array VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/waveform/wdtops-llb/get-waveform-time-array-vi.html) | 空波形は開始と空列。非有限になる時刻は拒否し、ナノ秒への丸めは行わない。
SIG-003 正弦波 | 資料候補 | [Sine Wave VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/1siggen-llb/sine-wave-vi.html) | 非有限値、dt≤0、A<0、f<0、f≥1/(2dt) を拒否。N=0 は空波形。
SIG-004 方形波 | 資料候補 | [Square Wave VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/1siggen-llb/square-wave-vi.html) | 非有限値、dt≤0、A<0、d が [0,1] 外、f が [0,1/(2dt)) 外なら拒否。高調波の帯域制限はしない。
SIG-005 三角波 | 資料候補 | [Triangle Wave VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/1siggen-llb/triangle-wave-vi.html) | 非有限値、dt≤0、A<0、f が [0,1/(2dt)) 外なら拒否。高調波の帯域制限はしない。
SIG-006 雑音生成 | 資料候補 | [Uniform White Noise VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/1siggen-llb/uniform-white-noise-vi.html) | 非有限の A・dt、A<0、dt≤0 は拒否。A=0 でも N 回進め、N=0 なら状態不変。
SIG-007 リサンプリング | 資料候補 | [Resample Waveform (continuous) VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/measure/maresamp-llb/resample-waveform-continuous-vi.html) | 非有限値と h≤0 は拒否。空入力は空、1点は1点。間引き時の折り返し防止フィルタは別工程とする。
SIG-008 波形連結 | 資料候補 | [Append Waveforms VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/waveform/wdtops-llb/append-waveforms-vi.html) | 開始差はナノ秒単位で比較し、期待差は最近接偶数に丸める。不連続・重複・間隔違いを拒否。
SIG-009 窓関数 | 資料候補 | [Hanning Window VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/4window-llb/hanning-window-vi.html) | 非有限値は拒否。空列は空、1点は重み1。
SIG-010 FFT | 資料候補 | [FFT VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/fft-vi.html) | 空列と非有限成分を拒否。長さを自動拡張せず、1点なら恒等変換。
SIG-011 逆FFT | 資料候補 | [Inverse FFT VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/inverse-fft-vi.html) | 空列・非有限成分を拒否。共役対称でない入力も許可。
SIG-012 スペクトル | 資料候補 | [Order Power Spectrum](https://www.ni.com/docs/en-US/bundle/labview-sound-and-vibration-toolkit/page/order-power-spectrum.html) | 空波形・非有限標本は拒否。奇数長は最終の非直流ビンも2倍する。
SIG-013 位相抽出 | 資料候補 | [Complex To Polar Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/complex-to-polar.html) | 大きさ0は None、非有限成分は拒否。負の実軸は虚部の符号を問わず π。
SIG-014 位相展開 | 資料候補 | [Unwrap Phase VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/unwrap-phase-vi.html) | None はそのまま残し次から再開。非有限値は拒否。差が −π なら +π を選ぶ。
SIG-015 畳み込み | 資料候補 | [Convolution VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/convolution-vi.html) | 一方が空なら空列。非有限値と出力長の桁あふれは拒否。
SIG-016 相互相関 | 資料候補 | [1D Cross Correlation (CDB) VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/2dsp-llb/1d-cross-correlation-cdb-vi.html) | 一方が空なら両出力を空にする。非有限値は拒否。
SIG-017 FIR | 資料候補 | [FIR Filter VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/3filter-llb/fir-filter-vi.html) | 履歴省略時はゼロ。空係数、履歴長不一致、非有限値は拒否。空標本では履歴を維持。
SIG-018 IIR | 資料候補 | [IIR Filter Characteristics in LabVIEW](https://www.ni.com/docs/en-US/bundle/labview/page/iir-filter-characteristics-in-labview.html) | 履歴省略時はゼロ。空係数、a[0]=0、履歴長不一致、非有限の入力・結果は拒否し状態を更新しない。
SIG-019 ピーク検出 | 資料候補 | [Peak Detector VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/8numeric-llb/peak-detector-vi.html) | 端に接する区間を除外し、3点未満は空。非有限値を拒否。
SIG-020 移動平均 | 再調査 | — | 個別の根拠資料を要確認
SIG-021 実効値 | 資料候補 | [RMS VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/analysis/5stat-llb/rms-vi.html) | 空列と非有限値は拒否。全点ゼロなら0。
SIG-022 逐次処理 | 再調査 | — | 個別の根拠資料を要確認

## IMG

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
IMG-001 カメラ列挙 | 再調査 | — | 個別の根拠資料を要確認
IMG-002 画像取得 | 再調査 | — | 個別の根拠資料を要確認
IMG-003 露光設定 | 再調査 | — | 個別の根拠資料を要確認
IMG-004 トリガ設定 | 再調査 | — | 個別の根拠資料を要確認
IMG-005 フレーム番号取得 | 再調査 | — | 個別の根拠資料を要確認
IMG-006 欠落検知 | 再調査 | — | 個別の根拠資料を要確認
IMG-007 画素型変換 | 再調査 | — | 個別の根拠資料を要確認
IMG-008 濃淡化 | 再調査 | — | 個別の根拠資料を要確認
IMG-009 切出し | 再調査 | — | 個別の根拠資料を要確認
IMG-010 二値化 | 再調査 | — | 個別の根拠資料を要確認
IMG-011 輪郭抽出 | 再調査 | — | 個別の根拠資料を要確認
IMG-012 画像表示 | 再調査 | — | 個別の根拠資料を要確認
IMG-013 画像保存 | 資料候補 | [Write PNG File VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/picture/png-llb/write-png-file-vi.html) | 既存ファイルは上書きしない。未対応型、保存権限不足、符号化失敗では完成ファイルを公開しない。

## NET

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
NET-001 TCP接続 | 資料候補 | [TCP Open Connection Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tcp-open-connection.html) | 許可範囲外は接続前に拒否。期限切れは未確立の資源を解放する。
NET-002 TCP待受 | 資料候補 | [TCP Listen VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/tcp-llb/tcp-listen-vi.html) | 接続権限だけでは待受不可。待機期限切れは待受を維持して None を返す。
NET-003 TCP送受信 | 資料候補 | [TCP Read Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tcp-read.html) | 途中切断と期限切れを区別し、処理済み分を返す。未送信分を自動再送しない。
NET-004 UDP送受信 | 資料候補 | [UDP Read Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/udp-read.html) | 宛先を権限照合し、上限超過は切詰めエラーにする。長さ0の到着も期限切れと区別する。
NET-005 シリアル設定 | 資料候補 | [VISA Configure Serial Port VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/instr/visa-llb/visa-configure-serial-port.html) | 組合せの対応可否を反映前に検証し、実機設定には機器操作権限を要する。
NET-006 終端文字指定 | 再調査 | — | 個別の根拠資料を要確認
NET-007 GPIB | 資料候補 | [GPIB Read Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/gpib-read.html) | 模擬を既定とし、未登録の宛先と制御器自身のアドレスは送信前に拒否する。
NET-008 VISAセッション | 資料候補 | [VISA Open Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/visa-open.html) | アダプタ不在、権限不足、排他利用中は失敗し、別の実機へ切り替えない。
NET-009 資源列挙 | 資料候補 | [VISA Find Resource Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/visa-find-resource.html) | 未登録機器の探索や自動接続は行わない。列挙権限不足は空一覧と区別する。
NET-010 デバイス照会 | 資料候補 | [VISA Write Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/visa-write.html) | 未登録項目は送信前に拒否し、応答型が違えば不正応答とする。設定変更権限は与えない。
NET-011 ネットワークストリーム | 資料候補 | [Network Stream Endpoints](https://www.ni.com/docs/en-US/bundle/labview/page/network-stream-endpoints.html) | 満杯なら期限まで待ち、期限切れで未送信を報告。型不一致時にキューを消費しない。
NET-012 共有変数 | 資料候補 | [Shared Variable](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/shared-variable.html) | 古い版、型違い、権限不足では変更しない。版の上限到達時は更新を拒否する。
NET-013 HTTP要求 | 再調査 | — | 個別の根拠資料を要確認
NET-014 Webサービス | 資料候補 | [Configure Web Services Security View](https://www.ni.com/docs/en-US/bundle/labview/page/configure-web-services-security-view.html) | 認証失敗は401、認証後の未知経路は404。機器権限を暗黙に継承せず、停止後は新規受付しない。
NET-015 Modbus候補 | 再調査 | — | 個別の根拠資料を要確認
NET-016 再接続 | 再調査 | — | 個別の根拠資料を要確認

## DAQ

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
DAQ-001 タスク生成 | 資料候補 | [DAQmx Create Task VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/task-llb/daqmx-create-task-vi.html) | 未接続や予約競合を拒否
DAQ-002 チャンネル生成 | 資料候補 | [DAQmx Create Virtual Channel VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-virtual-channel-vi.html) | 物理端子の重複と混在不可の種別を拒否
DAQ-003 アナログ入力 | 資料候補 | [DAQmx Create Channel (AI-Voltage-Basic) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-ai-voltage-basic-vi.html) | 上下限の逆転を拒否
DAQ-004 アナログ出力 | 資料候補 | [DAQmx Create Channel (AO-Voltage-Basic) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-ao-voltage-basic-vi.html) | 範囲外と非有限値を拒否
DAQ-005 デジタル入力 | 資料候補 | [DAQmx Create Channel (DI-Digital Input) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-di-digital-input-vi.html) | 存在しないラインを拒否
DAQ-006 デジタル出力 | 資料候補 | [DAQmx Create Channel (DO-Digital Output) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-do-digital-output-vi.html) | ライン数と値の幅の不一致を拒否
DAQ-007 カウンタ入力 | 資料候補 | [DAQmx Create Channel (CI-Count Edges) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-ci-count-edges-vi.html) | 対応しない信号経路を拒否
DAQ-008 カウンタ出力 | 資料候補 | [DAQmx Create Channel (CO-Pulse Generation-Frequency) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-co-pulse-generation-frequency-vi.html) | 実現不能な設定を開始前に拒否
DAQ-009 標本クロック | 資料候補 | [DAQmx Timing (Sample Clock) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-sample-clock-vi.html) | 非正の周波数や経路不一致を拒否
DAQ-010 有限収録 | 資料候補 | [DAQmx Timing (Sample Clock) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-sample-clock-vi.html) | ゼロ件を拒否
DAQ-011 連続収録 | 資料候補 | [DAQmx Timing (Sample Clock) VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-sample-clock-vi.html) | 溢れを通知し無断で欠落を隠さない
DAQ-012 単点入出力 | 資料候補 | [DAQmx Timing VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-vi.html) | クロック同期の要否を曖昧にしない
DAQ-013 開始トリガ | 資料候補 | [DAQmx Trigger VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/trigger-llb/daqmx-trigger-vi.html) | 無効な経路を拒否
DAQ-014 再トリガ | 再調査 | — | 個別の根拠資料を要確認
DAQ-015 バッファ設定 | 資料候補 | [DAQmx Configure Input Buffer VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/buffer-llb/daqmx-configure-input-buffer-vi.html) | 開始後の再構成を拒否
DAQ-016 タスク開始 | 資料候補 | [DAQmx Start Task VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-start-task-vi.html) | 二重開始を拒否
DAQ-017 読取 | 資料候補 | [DAQmx Read VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/read-llb/daqmx-read-vi.html) | 部分読取は未取得数と理由を返す
DAQ-018 書込 | 資料候補 | [DAQmx Write VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/write-llb/daqmx-write-vi.html) | 部分受付時は件数を返し全件再送しない
DAQ-019 完了待機 | 資料候補 | [DAQmx Wait Until Done VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-wait-until-done-vi.html) | 連続モードを拒否、期限切れで自動再開しない
DAQ-020 停止 | 資料候補 | [DAQmx Stop Task VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-stop-task-vi.html) | 停止失敗を残し解放を試行
DAQ-021 解放 | 資料候補 | [DAQmx Clear Task VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-clear-task-vi.html) | 解放失敗は未解放として記録
DAQ-022 機器能力照会 | 資料候補 | [DAQmx Device Property Node](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/system-llb/daqmx-device-property-node-vi.html) | 問合せ失敗を対応済みと扱わない

## EXT

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
EXT-001 Python環境選択 | 資料候補 | [Open Python Session Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/open-python-session.html) | 版不一致や未登録IDは診断し、別環境に切り替えない。検索時に処理系を起動しない
EXT-002 Python呼出 | 資料候補 | [Python Node](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/python-node.html) | 許可なしではモジュールも読込実行しない。例外は診断、期限超過はワーカー停止。機器・外部通信は既定で遮断する
EXT-003 共有ライブラリ呼出 | 資料候補 | [Call Library Function Node](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/call-library-function-node.html) | ABI、バッファ長、所有権、寿命が確認できない場合は呼出前に拒否。プロセス障害は失敗として返し機器アクセスは遮断する
EXT-004 C型変換 | 資料候補 | [Configuring the Call Library Function Node](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-the-call-library-function-node.html) | 範囲超過、配置不明、未検証のポインタは拒否し暗黙の切り詰めを行わない
EXT-005 .NETオブジェクト生成 | 資料候補 | [Constructor Node](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/constructor-node.html) | 未許可ならロードせず、型不明や初期化例外時に参照を発行しない
EXT-006 .NETメソッド呼出 | 資料候補 | [Invoke Node](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/invoke-node.html) | 失効参照、権限不足、型違いは呼出前に拒否し、例外発生後は自動再試行しない
EXT-007 .NETプロパティ操作 | 資料候補 | [Property Node](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/property-node.html) | 読取専用への書込や型不一致は呼出前に拒否。取得処理にも実行許可を要求する
EXT-008 .NETイベント購読 | 資料候補 | [Register Event Callback](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/register-event-callback.html) | 容量0は拒否。満杯時は新着を破棄して欠落数を通知し、解除後は遅延通知を渡さない
EXT-009 参照解放 | 資料候補 | [Close Reference Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/close-reference.html) | 異なる所有者からの解放は拒否。多重解放は再実行せず、解放失敗時も参照を無効化し診断する
EXT-010 ActiveX連携 | 資料候補 | [Editing ActiveX Documents](https://www.ni.com/docs/en-US/bundle/labview/page/editing-activex-documents.html) | 非対応OS、未登録、隔離不可なら生成しない。実機操作は対象別の機器許可も検査する
EXT-011 MATLAB連携 | 資料候補 | [Open MATLAB Session Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/open-matlab-session.html) | 環境・必要な利用資格・隔離機能がない場合は起動せず、未対応の戻り型は変換を拒否する
EXT-012 別プロセス実行 | 資料候補 | [System Exec VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/platform/system-llb/system-exec-vi.html) | 未許可や隔離不可なら起動しない。外部通信・機器・秘密情報へのアクセスを既定で遮断し、期限切れは子プロセスごと停止する

## OBJ

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
OBJ-001 クラス定義 | 再調査 | — | 個別の根拠資料を要確認
OBJ-002 データ隠蔽 | 資料候補 | [Defining the Private Data of a LabVIEW Class](https://www.ni.com/docs/en-US/bundle/labview/page/defining-the-private-data-of-a-labview-class.html) | 外部からの直接読書きは拒否し、公開メソッド経由でも内部状態への書換可能な別名を漏らさない
OBJ-003 継承 | 資料候補 | [Changing the Inheritance of a LabVIEW Class or Interface](https://www.ni.com/docs/en-US/bundle/labview/page/changing-the-inheritance-of-a-labview-class-or-interface.html) | 継承循環、多重の直接基底、継承禁止の型を拒否する
OBJ-004 インターフェース | 資料候補 | [LabVIEW Interfaces](https://www.ni.com/docs/en-US/bundle/labview/page/labview-interfaces.html) | 引数・戻り型の不一致や実装漏れは対象操作IDを報告して登録を拒否する
OBJ-005 動的ディスパッチ | 資料候補 | [Creating Dynamic Dispatch Terminals](https://www.ni.com/docs/en-US/bundle/labview/page/creating-dynamic-dispatch-terminals.html) | 無効な参照や具象実装のない操作は診断し、別署名に切り替えない
OBJ-006 上位型変換 | 資料候補 | [To More Generic Class Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/to-more-generic-class.html) | 無関係な型への変換は拒否し、派生固有データは切り捨てない
OBJ-007 下位型変換 | 資料候補 | [To More Specific Class Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/to-more-specific-class.html) | 実体の型が合わなければNone、失効参照なら診断を返し新しい実体を作らない
OBJ-008 オーバーライド | 資料候補 | [New Override Dialog Box](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/dialog-boxes/new-override-dialog-box.html) | 非仮想・上書き禁止の操作、署名変更、公開範囲の縮小を拒否する
OBJ-009 アクセス範囲 | 資料候補 | [Setting the Access Scope of Member VIs](https://www.ni.com/docs/en-US/bundle/labview/page/setting-the-access-scope-of-member-vis.html) | 呼出元の帰属が不明なら公開以外を拒否し、動的呼出でも同じ判定を適用する

## ERR

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
ERR-001 エラー生成 | 資料候補 | [Using Error Clusters](https://www.ni.com/docs/en-US/bundle/labview/page/using-error-clusters.html) | 空の分類を拒否
ERR-002 エラー伝播 | 資料候補 | [Using Error Clusters](https://www.ni.com/docs/en-US/bundle/labview/page/using-error-clusters.html) | 通常処理を飛ばし後始末は実行
ERR-003 警告 | 資料候補 | [Using Error Clusters](https://www.ni.com/docs/en-US/bundle/labview/page/using-error-clusters.html) | 重大な失敗を警告へ格下げしない
ERR-004 エラー統合 | 資料候補 | [Merge Errors](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/merge-errors.html) | 同一IDの重複を除く
ERR-005 原因追跡 | 再調査 | — | 個別の根拠資料を要確認
ERR-006 発生位置 | 再調査 | — | 個別の根拠資料を要確認
ERR-007 診断文生成 | 資料候補 | [Defining Custom Error Codes Using the General Error Handler VI](https://www.ni.com/docs/en-US/bundle/labview/page/defining-custom-error-codes-using-the-general-error-handler-vi.html) | 未翻訳ならコードを保持
ERR-008 回復処理 | 資料候補 | [Clear Errors VI](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/error-llb/clear-errors-vi.html) | 結果が不確定な外部出力を自動再送しない
ERR-009 後始末 | 資料候補 | [DAQmx Clear Task VI](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-clear-task-vi.html) | 解放失敗を主原因に追加
ERR-010 例外境界 | 資料候補 | [Handling Errors for Parallel For Loops in LabVIEW](https://www.ni.com/docs/en-US/bundle/labview/page/error-handling-parallel-for-loops.html) | プロセス異常終了を呼出失敗に変換

## DBG

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
DBG-001 実行停止 | 再調査 | — | 個別の根拠資料を要確認
DBG-002 一時停止 | 再調査 | — | 個別の根拠資料を要確認
DBG-003 再開 | 再調査 | — | 個別の根拠資料を要確認
DBG-004 ブレークポイント | 資料候補 | [Managing Breakpoints](https://www.ni.com/docs/en-US/bundle/labview/page/managing-breakpoints.html) | 削除済みノードは無効として通知し、同名ノードに移さない
DBG-005 条件付き停止 | 再調査 | — | 個別の根拠資料を要確認
DBG-006 ステップ実行 | 資料候補 | [Single-Stepping through a VI](https://www.ni.com/docs/en-US/bundle/labview/page/single-stepping-through-a-vi.html) | 依存待ちなら不足入力を示し、無関係の枝を進めない。子の停止点を優先する
DBG-007 ステップイン | 資料候補 | [Single-Stepping through a VI](https://www.ni.com/docs/en-US/bundle/labview/page/single-stepping-through-a-vi.html) | 本体を表示できない外部呼出では理由を返し、勝手に実行しない
DBG-008 ステップアウト | 資料候補 | [Single-Stepping through a VI](https://www.ni.com/docs/en-US/bundle/labview/page/single-stepping-through-a-vi.html) | 最上位では終了状態を返す。子の失敗を正常値に置換しない
DBG-009 値の監視 | 資料候補 | [Monitoring the Flow of Data Using History Probes](https://www.ni.com/docs/en-US/bundle/labview/page/history-probes.html) | 未発火と履歴失効を区別し、観測のために再実行しない
DBG-010 実行経路表示 | 資料候補 | [Visually Debugging VIs with Execution Highlighting](https://www.ni.com/docs/en-US/bundle/labview/page/execution-highlighting.html) | 欠落区間があれば不完全と示し、未観測を未実行と断定しない
DBG-011 呼出履歴 | 資料候補 | [Call Chain Function](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/call-chain.html) | 親の記録欠落は親不明として残し、直前の呼出に結び付けない
DBG-012 デバッグ設定分離 | 再調査 | — | 個別の根拠資料を要確認

## PERF

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
PERF-001 実行時間計測 | 資料候補 | [Managing Performance and Memory](https://www.ni.com/docs/en-US/bundle/labview/page/managing-performance-and-memory.html) | 終了欠落は未完了、時刻逆転は計測異常として除外する
PERF-002 呼出回数 | 資料候補 | [Managing Performance and Memory](https://www.ni.com/docs/en-US/bundle/labview/page/managing-performance-and-memory.html) | 開始後の失敗を含め、開始前の取消は除外。上限超過は診断する
PERF-003 メモリ計測 | 資料候補 | [Managing Performance and Memory](https://www.ni.com/docs/en-US/bundle/labview/page/managing-performance-and-memory.html) | 未知IDの解放や二重確保で不完全と表示し、プロセス全体の値と区別する
PERF-004 バッファ割当確認 | 再調査 | — | 個別の根拠資料を要確認
PERF-005 トレース | 再調査 | — | 個別の根拠資料を要確認
PERF-006 静的解析 | 再調査 | — | 個別の根拠資料を要確認
PERF-007 単体テスト | 資料候補 | [Unit Test Framework Toolbar (Project Explorer Window)](https://www.ni.com/docs/en-US/bundle/labview-unit-test-framework-toolkit/page/unit-test-framework-toolbar.html) | 権限不足や未定義の機器要求は実行を阻止し、実機へ切り替えない
PERF-008 回帰比較 | 資料候補 | [Test Results](https://www.ni.com/docs/en-US/bundle/labview-unit-test-framework-toolkit/page/test-results.html) | 負または非有限の許容差は拒否。長さ不一致や非有限の基準値・測定値は不合格
PERF-009 レポート | 資料候補 | [Formatting Data for Report Generation](https://www.ni.com/docs/en-US/bundle/labview/page/formatting-data-for-report-generation.html) | 有効標本0なら平均は算出不能。欠測を0として補わない

## BLD

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
BLD-001 実行可能形式 | 再調査 | — | 個別の根拠資料を要確認
BLD-002 共有ライブラリ | 資料候補 | [Shared Library Metrics](https://www.ni.com/docs/en-US/bundle/labview/page/shared-library-metrics.html) | 記号名重複や表現できない引数型は発行前に拒否する
BLD-003 配布パッケージ | 資料候補 | [Publishing a Web Service through a Package (Windows)](https://www.ni.com/docs/en-US/bundle/labview/page/publishing-a-web-service-through-a-package-windows.html) | 格納先の衝突、ルート外参照、必要な許諾文書の欠落で中止する
BLD-004 インストーラー | 資料候補 | [Publishing a Web Service through an Installer (Windows)](https://www.ni.com/docs/en-US/bundle/labview/page/publishing-a-web-service-through-an-installer-windows.html) | 未許可の上書きや配置先外の書込みを拒否。復元失敗は対象を明記する
BLD-005 依存物収集 | 資料候補 | [Dependencies](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/activex/project-item/target-item/dependencies.html) | 固定版の欠落や解決不能な競合では依存経路を示し、自動で別版に変えない
BLD-006 バージョン指定 | 再調査 | — | 個別の根拠資料を要確認
BLD-007 CLIビルド | 資料候補 | [Predefined Command Line Operations](https://www.ni.com/docs/en-US/bundle/labview/page/predefined-command-line-operations.html) | 成功0、ビルド失敗1、引数不正2を返す。失敗時は診断を標準エラーへ出す
BLD-008 コンテナ実行 | 再調査 | — | 個別の根拠資料を要確認
BLD-009 ビルドログ | 再調査 | — | 個別の根拠資料を要確認

## RT

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
RT-001 ターゲット列挙 | 資料候補 | [Real-Time Target](https://www.ni.com/docs/en-US/bundle/labview-real-time-module/page/real-time-target.html) | 期限内に応答しない接続先は未確認として別記し、実機探索はしない
RT-002 遠隔配置 | 再調査 | — | 個別の根拠資料を要確認
RT-003 優先度指定 | 資料候補 | [Setting the Priority of a Timed Structure (Real-Time, Windows)](https://www.ni.com/docs/en-US/bundle/labview/page/setting-the-priority-of-a-timed-structure-real-time-windows.html) | 実行中の処理を割り込ませない。OS上の時刻や実行順を保証しない
RT-004 周期タスク | 資料候補 | [Timed Loop](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/timed-loop.html) | 周期0を拒否。実行中に過ぎた予定は数えて飛ばし、完了と同時刻の予定は実行可
RT-005 期限監視 | 再調査 | — | 個別の根拠資料を要確認
RT-006 遠隔ログ | 再調査 | — | 個別の根拠資料を要確認
RT-007 ウォッチドッグ | 資料候補 | [DAQmx Watchdog Properties](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/resource/objmgr/daqmx-rc/daqmx-watchdog-p.html) | 間隔0は拒否。発報後は明示解除まで再起動しない。実機の保護機能を代替しない
RT-008 起動時実行 | 資料候補 | [Developing Startup VIs to Initialize and Communicate with HTTP Method VIs (Real-Time, Windows)](https://www.ni.com/docs/en-US/bundle/labview/page/developing-startup-vis-to-initialize-and-communicate-with-http-method-vis-real-time-windows.html) | 既定は無効。版不一致や権限失効時は起動せず、機器権限を付加しない

## FPGA

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
FPGA-001 ターゲット構成 | 資料候補 | [Specify a Remote FPGA Target in the FPGA Target Properties](https://www.ni.com/docs/en-US/bundle/labview-fpga-module/page/specify-remote-fpga-target-properties.html) | 未定義端子、幅不一致、出力先の重複を拒否。実機へ書き込まない
FPGA-002 クロック領域 | 再調査 | — | 個別の根拠資料を要確認
FPGA-003 固定小数点演算 | 資料候補 | [Fixed-Point Numbers](https://www.ni.com/docs/en-US/bundle/labview/page/fixed-point-numbers.html) | 表現不能な端数や範囲超過を診断し、暗黙で丸めたり折り返したりしない
FPGA-004 並列回路 | 再調査 | — | 個別の根拠資料を要確認
FPGA-005 FIFO転送 | 資料候補 | [Choosing between the FIFO Interface Options](https://www.ni.com/docs/en-US/bundle/labview-fpga-module/page/choosing-between-the-fifo-interface-options-fpga-module.html) | 深さ0を拒否。空の読出しは値なし。満杯で読出しがなければ入力を拒否し既存値を保持
FPGA-006 ホスト通信 | 再調査 | — | 個別の根拠資料を要確認
FPGA-007 合成 | 再調査 | — | 個別の根拠資料を要確認
FPGA-008 資源見積り | 再調査 | — | 個別の根拠資料を要確認
FPGA-009 シミュレーション | 資料候補 | [Changing Simulation Behavior](https://www.ni.com/docs/en-US/bundle/labview-fpga-module/page/changing-simulation-behavior-fpga-module.html) | 周期数0なら空。初期値不足や同時刻に矛盾する入力を拒否する

## ADD

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
ADD-001 拡張登録 | 資料候補 | [Version-Independent LabVIEW Add-ons](https://www.ni.com/docs/en-US/bundle/labview/page/version-independent-add-ons.html) | 同一ID・版の再登録と未定義の権限を拒否。登録時に拡張コードを起動しない
ADD-002 互換性判定 | 資料候補 | [Upgrade and Compatibility Issues](https://www.ni.com/docs/en-US/bundle/labview/page/compatibility.html) | 版情報欠落や範囲逆転は判定不能とし有効化しない
ADD-003 ユーザーライブラリ | 再調査 | — | 個別の根拠資料を要確認
ADD-004 設定式ノード | 資料候補 | [Express VIs](https://www.ni.com/docs/en-US/bundle/labview/page/express-vis.html) | 範囲外の設定や既存配線を失う変更は確定せず対象端子を返す
ADD-005 PID制御 | 資料候補 | [PID Control](https://www.ni.com/docs/en-US/bundle/labview/page/pid-control.html) | 初回の微分項は0。hが正でない場合や非有限値では出力せず状態を保持する
ADD-006 ファジー制御 | 資料候補 | [Fuzzy Logic](https://www.ni.com/docs/en-US/bundle/labview/page/fuzzy-logic.html) | 適合度が[0,1]外、非有限値、重み合計0の場合は診断し出力を確定しない
ADD-007 制御系シミュレーション | 再調査 | — | 個別の根拠資料を要確認
ADD-008 音響分析 | 資料候補 | [Sound VIs](https://www.ni.com/docs/en-US/bundle/labview/page/sound-vis.html) | 空列、非有限値、正でない周波数を拒否。無音は両値0
ADD-009 振動分析 | 資料候補 | [Vibration](https://www.ni.com/docs/en-US/bundle/labview-sound-and-vibration-toolkit/page/vibration.html) | 標本2個未満、非有限値、正でない周波数は拒否。一定値なら候補なし、同率なら低周波を優先
ADD-010 レポート生成 | 資料候補 | [Formatting Data for Report Generation](https://www.ni.com/docs/en-US/bundle/labview/page/formatting-data-for-report-generation.html) | 必須列欠落や出力権限不足なら既存ファイルを維持。欠測は明示する

## DEV

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
DEV-001 テンプレート | 再調査 | — | 個別の根拠資料を要確認
DEV-002 サンプル検索 | 資料候補 | [Preparing Example VIs to Appear in the NI Example Finder](https://www.ni.com/docs/en-US/bundle/labview/page/preparing-example-vis-to-appear-in-the-ni-example-finder.html) | 空の検索語は分野内の全件。閲覧権限のない項目を除外し、検索でサンプルを起動しない
DEV-003 文脈ヘルプ | 資料候補 | [Formatting Text in the Context Help Window](https://www.ni.com/docs/en-US/bundle/labview/page/formatting-text-in-the-context-help-window.html) | 翻訳未登録時は原言語を明記し、該当版の説明がなければ未登録と表示する
DEV-004 ショートカット | 資料候補 | [LabVIEW Keyboard Shortcuts](https://www.ni.com/docs/en-US/bundle/labview/page/keyboard-shortcuts.html) | 同じ範囲での重複割当は拒否し、文字入力中にグラフの削除操作を発火させない
DEV-005 パレット編集 | 資料候補 | [Customizing LabVIEW Palettes](https://www.ni.com/docs/en-US/bundle/labview/page/customizing-labview-palettes.html) | 存在しない移動先、グループ循環を拒否し、項目の削除でノード定義を消さない
DEV-006 お気に入り | 資料候補 | [Adding Palette Items to the Favorites Category](https://www.ni.com/docs/en-US/bundle/labview/page/adding-palette-items-to-the-favorites-category.html) | 同じIDの再追加は無変更。未解決IDは利用不可と表示し他の機能に置き換えない
DEV-007 参照元検索 | 資料候補 | [Callers](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/activex/vi/callers.html) | 動的で特定不能な参照は未解決として区別し、範囲外の場所を漏らさない
DEV-008 変更比較 | 資料候補 | [Comparing VIs](https://www.ni.com/docs/en-US/bundle/labview/page/comparing-vis.html) | ID重複時は比較不能箇所を報告し、表示名だけで対応付けない
DEV-009 AI候補表示 | 再調査 | — | 個別の根拠資料を要確認
DEV-010 依存関係説明 | 資料候補 | [Dependencies](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/properties-and-methods/activex/project-item/target-item/dependencies.html) | 循環は訪問済みIDで探索を打ち切り、未解決の接続と区別して示す
DEV-011 機器候補表示 | 再調査 | — | 個別の根拠資料を要確認

## ONM

機能 | 状況 | NI資料 | 比較結果または次の確認点
---|---|---|---
ONM-001 永続ID | 独自要件 | — | ONM側の合格条件を基準とする
ONM-002 版付きJSON | 独自要件 | — | ONM側の合格条件を基準とする
ONM-003 UTF8保存 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-004 JSONスキーマ | 独自要件 | — | ONM側の合格条件を基準とする
ONM-005 配置と処理の分離 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-006 移行テスト | 独自要件 | — | ONM側の合格条件を基準とする
ONM-007 不明項目保持 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-008 Git差分 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-009 型付きIR | 独自要件 | — | ONM側の合格条件を基準とする
ONM-010 Python出力 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-011 Python入力 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-012 Rust出力 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-013 Rust入力 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-014 未対応構文保持 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-015 MCPサーバー | 独自要件 | — | ONM側の合格条件を基準とする
ONM-016 MCPクライアント | 独自要件 | — | ONM側の合格条件を基準とする
ONM-017 読取権限 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-018 編集権限 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-019 実行権限 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-020 機器権限 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-021 模擬機器 | 独自要件 | — | ONM側の合格条件を基準とする
ONM-022 SDKアダプタ | 独自要件 | — | ONM側の合格条件を基準とする
