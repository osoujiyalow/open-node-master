# 開発ロードマップ

| Phase | 目標 | 完了条件（概要） |
|---|---|---|
| 0 | Git、仕様、環境、CI | 文書・最小workspace、公開リポジトリ、クラウド構成、最初のテスト確認 |
| 1 | Core・IR | 型、ID、グラフ、検証、制御領域の小さなテスト済みモデル |
| 2 | Engine | 基本ノード、依存順序、エラー、計測、並列実行の基礎 |
| 2.5 | [サブグラフと制御領域](phase25.md) | 版指定呼出、複数出力、状態反復、順次実行、数値配列 |
| 3 | [GUI](phase3.md) | Dioxus候補の試作検証、ノード編集と配線 |
| 3.5 | [GUIの拡張](phase35.md) | 操作パネル、配列の波形表示、制御構造の枠内編集、右クリックメニュー |
| 4 | [Project](phase4.md) | .onm v2、移行、ツリー、外部ライブラリ、自動保存・復元 |
| 5 | [Debug](phase5.md) | 条件付き停止、ステップ実行、プローブ、実行経路・時間・メモリ指標 |
| 6 | [MCP](mcp.md) | Server/Client、権限管理、AI用共通API |
| 7 | [Converter](phase7.md) | Rust/Pythonの小さなサブセットから相互変換 |
| 7.5 | [変換の拡張](phase75.md) | 加算ループ、文字列分岐、配列、文字列、複数関数と複数戻り値の限定構文 |
| 8 | [SDK](phase8.md) | 拡張部品、Python・Rust 連携、版と権限、模擬機器アダプタ |
| 9 | [Hardware](phase9.md) | 模擬収録・単点アダプタ・通信。機種別ドライバーと実機安全検証は未実施 |
| 9.5 | [配線図での模擬収録](phase95.md) | 同期収録、波形更新、CSV、入力ドライバーのインターフェース |
| 10 | [Bridge](phase10.md) | CSV・TSV・ONM の相互変換、TDMS 波形アダプター、移行レポート |
| 10.5 | [実装点検](audit/phase105/README.md) | 正式要求454件と受入シナリオ11本の照合、再現試験 |
| 10.6 | [点検後の修正](phase106.md) | 同期収録の停止時刻、配列型の継承、内部線の複製、変換時の整数精度を回帰試験で確認 |
| 10.7 | [数値型と型変換](phase107.md) | 10種類の数値、型昇格・丸め・範囲診断、型付き測定値の保存と再読込 |
| 10.8 | [並列処理と同期](phase108.md) | 仮想時間の生産者・消費者、同期モニター、ネイティブ同期APIと模擬収録の分離 |
| 10.9 | [周期実行とジッター](phase109.md) | 相対待機と周期境界待機、単調時計、並列実測、期限超過と周期偏差の解析 |
| 11A（先行） | [状態管理とイベント処理](development-progress.md) | 状態保持サブグラフとイベント配送を実行環境へ接続し、受入条件を検証 |
| 11 | Cross-platform | 各OSでビルド・動作確認 |
| 11B | [診断と通信の回復](phase11b.md) | 読取再試行、逆順解放、原因追跡を検証 |
| 11C | [複数診断の統合](phase11c.md) | 独立演算と後始末の失敗を日英で表示し保存前後の順序を検証 |
| 11D | [列挙と整列](phase11d.md) | ID を維持した日英編集、分岐と配線、左揃えと履歴を検証 |
| 11E | [配線経路と注釈](phase11e.md) | 配線の中継点と注釈をグラフ別に保存し、再読込と再利用を検証 |
| 11F | [購読イベントの待機](phase11f.md) | 期限切れ、購読解除、取消、終了の一回通知と状態更新を検証 |
| 11G | [CSV 列の平均](phase11g.md) | UTF-8 表、数値化、単表と複数表の平均、表示桁と異常時の結果消去 |
| 11H | [波形と周波数変換](phase11h.md) | ナノ秒単位の時刻、欠測の表示、任意長の FFT と逆変換 |
| 11I | [模擬操作の権限検査](phase11i.md) | 実行・機器・外部接続の個別許可と失効時の停止を検証 |
| 11J | [MCP のノード移動と取消](mcp.md) | 版の競合、配置と配線の復元、保存・再読込と権限の分離 |
| 11K | [同期収録](phase11k.md) | 仮想出力と撮影画像の世代照合、欠番、期限切れ、停止と解放の記録 |
| 11L | [UTF-8 とバイト列](phase11l.md) | 文字とバイトの位置、厳密な変換、部分抽出、旧形式の互換性 |
| 11M | [補正としきい値](phase11m.md) | 混在する整数型での以上判定とサブグラフの未接続端子の診断 |
| 11N | [多次元配列](phase11n.md) | 配列の形状、軸ごとの選択、補正と比較、未接続時の読出し防止 |
| 11O | [行列操作](phase11o.md) | 各軸の長さと総要素数、転置、要素順を保つ形状変更 |
| 11P | [日本語のケース編集](phase11p.md) | 変換取消、クリック時の実行防止、改行の保持と出力型の検証 |
| 11Q | [配列編集](phase11q.md) | 初期化と確保上限、指定要素の置換、指定軸の反転 |
| 11R | [部分配列・挿入・連結](phase11r.md) | 末尾までの抽出、1次元への挿入、指定軸での連結 |
| 11S | [数値列の順序](phase11s.md) | 安定ソート、符号付き移動量の回転、初出順の重複除去 |
| 11T | [削除した要素の取出し](phase11t.md) | 範囲削除と行・列の分離、追加出力端子 |
| 11U | [最大値・最小値と位置](phase11u.md) | 同値の先頭位置、数値型の保持と空入力の診断 |
| 11V | [配列と文字列の検索](phase11v.md) | 格納値の完全一致と Unicode スカラー位置による検索 |
| 11W | [値の比較](phase11w.md) | 数値の大小関係、文字列・真偽値・検索結果の一致と不一致 |
| 11X | [範囲判定と条件選択](phase11x.md) | 開区間・閉区間、値の制限、両入力の評価と選択 |
| 11Y | [論理演算とビット演算](phase11y.md) | 真偽値の論理演算と整数のビット演算を区別します。 |
| 11Z | [シフト・回転・抽出](phase11z.md) | 符号なし整数のビットを移動、回転、抽出します。 |
| 11AA | [間引きとチャネル分離](phase11aa.md) | 末尾の標本を残したままチャネルを分離できます。 |
| 11AB | [文字列の編集](phase11ab.md) | 文字列の置換件数を取り出し、大小変換や空白除去を試せます。 |
| 11AC | [選択マスクと全要素判定](phase11ac.md) | 真偽値の配列で選んだ要素と元の位置を取り出せます。 |
| 11AD | [商と余り・単項演算](phase11ad.md) | 商の丸め方を変更し、余りや逆数を確認できます。 |
| 11AE | [実数関数](phase11ae.md) | 累乗・平方根・対数・指数・三角関数と逆三角関数を使えます。 |
| 11AF | [丸め・切り上げ・切り捨て](phase11af.md) | 中間値の偶数丸めと正負の方向への丸めを比較できます。 |
| 11AG | [乱数列の再現](phase11ag.md) | 乱数生成の状態を渡し、同じ系列を途中から再現できます。 |
| 11AH | [複素数の合成と分離](phase11ah.md) | 実部と虚部の精度を保って合成・分離します。 |
| 11AI | [配列の構築と補完](phase11ai.md) | 異なる形状を補い、元の要素と補完位置を区別できます。 |
| 11AJ | [固定小数点](phase11aj.md) | 整数の符号と幅を保ち、固定小数点の値を正確に表示します。 |
| 11AK | [ビット集合](phase11ak.md) | 指定した位置のビットを立て、幅と先頭のゼロを保ちます。 |
| 11AL | [パスの判定](phase11al.md) | ファイルを開かずに POSIX と Windows の絶対・相対パスを判定できます。 |
| 11AM | [時刻と基準年](phase11am.md) | 時刻を秒とナノ秒に分けて扱い、1904年と1970年の基準を変換できます。 |
| 11AM | [For・While の枠と端子](phase11am.md) | 本体の枠から前回値と反復番号を配線し、次回値と停止条件を接続する。 |
| 11AN | [バイト列の往復](phase11an.md) | ゼロや非 UTF-8 データを含むバイト列をそのまま配列に戻せます。 |
| 11AN | [親画面でのループ展開](phase11an.md) | 親配線を維持して本体を展開し、内部の処理を選んで編集画面を開く。 |
| 11AO | [集合](phase11ao.md) | 整数・真偽値の重複を除き、集合の要素数と指定した値の有無を確認できます。 |
| 11AO | [選択範囲のループ化](phase11ao.md) | 出力先を維持して For・While に変換し、一回で取り消せる。 |
| 11AP | [範囲選択](phase11ap.md) | 拡大縮小後も枠内のノードを選択し、ループ化できる。 |
| 11AQ | [固定入力の追加](phase11aq.md) | 展開した For・While に親から固定入力を追加し、既存の接続先を保つ。 |
| 11AR | [数値配列の積算ループ](phase11ar.md) | 単一の数値配列から長さ・要素取得・加算を配線した For を生成する。 |
| 11AS | [固定配列の参照](phase11as.md) | 要素取得専用の入力に限り全配列の複製を省き、添字診断と履歴を保つ。 |
| 11AT | [積算の反復上限](phase11at.md) | 指定した上限と配列長の小さい方を反復回数にする。 |
| 11AU | [反復履歴の表示](phase11au.md) | メインの数値 For の出力に履歴と表示器を接続し、既存の表示器を再利用する。 |
| 11AV | [複数配列の反復回数](phase11av.md) | 数値配列の長さが異なれば拒否し、明示した場合のみ最短の長さを使う。 |
| 11AW | [2配列の積和](phase11aw.md) | 二つの配列から編集可能な For と反復回数の配線を作る。 |
| 11AX | [For の早期終了](phase11ax.md) | 停止を要求した回を含めて終了し、完了回数を取得できる。 |
| 11AY | [条件付き収集](phase11ay.md) | 公開した真偽値で採否を決め、採用した回だけ数値を取り出す。 |
| 11AZ | [収集条件を選択](phase11az.md) | メインの For から値と条件を指定し、収集と表示の配線を作る。 |
| 11BA | [型付き数値の収集](phase11ba.md) | 整数と f32 の精度を保ち、空の結果にも型を付ける。 |
| 11BB | [真偽値の条件付き収集](phase11bb.md) | 偽の値も採用でき、空の結果にも真偽値型を保持する。 |
| 11BC | [文字列ケースの展開](phase11bc.md) | 参照中のケースを切り替えても実行する入力や保存内容は変わらない。 |
| 11BD | [順次領域の展開](phase11bd.md) | 各段と後始末を横に並べ、選んだ段の編集画面を直接開く。 |
| 11BE | [For の出力操作](phase11be.md) | 展開した枠から履歴や条件付きの出力を取り出す。 |
| 11BF | [ループの停止条件](phase11bf.md) | 展開した枠から停止条件の設定へ直接移動する。 |
| 11BG | [ループ内の数値定数](phase11bg.md) | 本体の定数を親画面で編集し、型と配線を維持する。 |
| 11BH | [展開枠を避ける配線](phase11bh.md) | 手動の経路と保存内容を保ち、展開中の自動データ配線を迂回する。 |
| 11BI | [列挙ケースを展開](phase11bi.md) | Inspect enum cases by item ID |
| 11BJ | [枠内の空き端子へ直接配線](phase11bj.md) | Wire parent outputs into open loop inputs |
| 11BK | [枠内の配列・文字列への配線](phase11bk.md) | Connect arrays and text to loop operands |
| 11BL | [枠の中でノードを配線](phase11bl.md) | Connect nodes inside an expanded loop |
| 11BM | [枠内で配線を解除](phase11bm.md) | Disconnect individual inputs inside a loop |
| 11BN | [展開した枠内にノードを追加](phase11bn.md) | Add nodes inside expanded loops |
| 11BO | [枠内の孤立ノードを削除](phase11bo.md) | Remove disconnected nodes inside loops |
| 11BP | [枠内で次回値と停止条件を指定](phase11bp.md) | Wire the next value and stop condition in place |
| 11BQ | [ビルド条件から領域を選ぶ](phase11bq.md) | Select one region from build conditions |
| 11BR | [条件で選んだプロジェクトの検証と実行](phase11br.md) | Check and run a project by condition |
| 11BS | [直前の確定値を取り出すフィードバック](phase11bs.md) | Read the previous committed value with Feedback |
| 11BT | [ループ内の真偽値定数と停止条件](phase11bt.md) | Edit Boolean constants inside expanded loops |
| 11BU | [ループ内の日本語と英語の文字列定数](phase11bu.md) | Edit multiline text inside loops |
| 11BV | [ループ内の数値配列定数](phase11bv.md) | Edit numeric array constants inside loops |
| 11BW | [展開したループ内をドラッグで配線](phase11bw.md) | Drag wires inside expanded loops |
| 11BX | [ドラッグ中に接続先を検査](phase11bx.md) | Check connections while dragging |
| 11BY | [クリックとキーボード配線でも接続理由を表示](phase11by.md) | Explain connection choices on hover and focus |
| 11BZ | [選んだ分岐だけを実行](phase11bz.md) | Execute only the selected branch |
| 11CA | [真偽と文字列の分岐表を編集](phase11ca.md) | Edit Boolean and text branch mappings |
| 11CB | [キーと参照先から分岐を検索](phase11cb.md) | Find branches by key or target ID |
| 11CC | [パレットから分岐を新規作成](phase11cc.md) | Create runnable branches from the palette |
| 11CD | [分岐の中身を親画面で切り替える](phase11cd.md) | Preview branch diagrams in place |
| 11CE | [ループ取消時に後始末を実行](phase11ce.md) | Run sequence cleanup on cancellation |
| 11CF | [ブラウザーでループを停止](phase11cf.md) | Stop browser loops with cleanup |
| 11CG | [サブグラフの依存関係](phase11cg.md) | Subgraph dependencies |
| 11CH | [動作と配置の差分を確認](phase11ch.md) | Compare graph and layout changes |
| 11CI | [編集中の配線図と旧版の比較](phase11ci.md) | Compare the current diagram with an older file |
| 11CJ | [3版の競合検出](phase11cj.md) | Three-way conflict detection |
| 11CK | [ブラウザーで3版の競合を確認](phase11ck.md) | Inspect three-way conflicts in the editor |
| 11CL | [計測時刻の地域別表示](phase11cl.md) | View timestamps in a time zone |
| 11CM | [サブグラフ内のループ定数を編集](phase11cm.md) | Edit loop constants inside subgraphs |
| 11CN | [サブグラフのループ内で直接配線](phase11cn.md) | Wire inside nested loops |
| 11CO | [操作パネルの数値スライダー](phase11co.md) | Front panel numeric sliders |
| 11CP | [回転ダイヤルで数値を調整](phase11cp.md) | Adjust values with a rotary dial |
| 11CQ | [操作パネルの出力ゲージ](phase11cq.md) | Front panel output gauges |
| 11CR | [数値出力の小数桁設定](phase11cr.md) | Display precision for numeric outputs |
| 11CS | [2次元配列を表で確認](phase11cs.md) | Inspect two-dimensional arrays as tables |
| 11CT | [測定順を保つ XY グラフ](phase11ct.md) | Plot XY pairs in acquisition order |
| 11CU | [模擬収録の履歴チャート](phase11cu.md) | Rolling charts for simulated acquisition |
| 11CV | [RGBA8 画像表示](phase11cv.md) | RGBA8 image viewer |
| 11CW | [波形の時刻軸と欠測表示](phase11cw.md) | Timed waveforms and gaps |
| 11CX | [出力の単位表示](phase11cx.md) | Output unit labels |
| 11CY | [プロジェクトの相対パス解決](phase11cy.md) | Project-relative paths |
| 11CZ | [入力範囲と補正通知](phase11cz.md) | Input bounds and correction notices |
| 11DA | [押しボタンと操作ロック](phase11da.md) | Momentary buttons and input locks |
| 11DB | [入出力タブ](phase11db.md) | Front panel tabs |
| 11DC | [サブグラフの一括開閉](phase11dc.md) | Collapsible subgraph tree |
| 11DD | [表示名と注釈の検索置換](phase11dd.md) | Find and replace labels and annotations |
| 11DE | [複数文書の検索と置換コピー](phase11de.md) | Multi-file search and replacement copies |
| 11DF | [別ウィンドウの出力モニター](phase11df.md) | Detached output monitor |
| 11DG | [出力ごとの余白と最小サイズ](phase11dg.md) | Output margins and minimum sizes |
| 11DH | [対象環境ごとの実行計画](phase11dh.md) | Target-specific execution plans |
| 11DI | [対象環境と実行計画の表示](phase11di.md) | Target plan viewer |
| 11DJ | [欠落したサブグラフの修復](phase11dj.md) | Repair missing subgraphs |
| 11DK | [複数の欠落参照を一括修復](phase11dk.md) | Repair multiple missing references |
| 11DL | [入力型によるサブグラフ選択](phase11dl.md) | Select subgraphs by input type |
| 11DM | [配線型から呼び出し先を選択](phase11dm.md) | Bind calls from wired input types |
| 11DN | [呼び出し先と変換のプレビュー](phase11dn.md) | Preview call targets and casts |
| 11DO | [非再入呼び出しの受付と取消](phase11do.md) | Queue and cancel non-reentrant calls |
| 11DP | [呼び出しごとに独立したサブグラフ実行](phase11dp.md) | Run isolated subgraph invocations |
| 11DQ | [固定版の動的呼び出し](phase11dq.md) | Invoke registered versions with a checked signature |
| 11DR | [サブグラフの端子ヘルプ](phase11dr.md) | Describe subgraph ports without execution |
| 11DS | [呼び出しノードの端子ヘルプ](phase11ds.md) | Open port help from a call node |
| 11DT | [呼び出し単位の協調停止](phase11dt.md) | Cancel a single subgraph invocation |
| 11DU | [深さを制限した自己再帰と相互再帰](phase11du.md) | Bound self and mutual recursion |
| 11DV | [CLIで階乗と再帰上限を試す](phase11dv.md) | Run bounded recursive calls from the CLI |
| 11DW | [画面から自己再帰を試す](phase11dw.md) | Try bounded recursion in the editor |
| 11DX | [端子IDで引数を接続](phase11dx.md) | Bind arguments by stable port ID |
| 11DY | [端子IDで呼び出し先を切り替える](phase11dy.md) | Reconnect call inputs by port ID |
| 11DZ | [位相を維持する周期実行](phase11dz.md) | Schedule periodic regions with a fixed phase |
| 11EA | [サブグラフの周期実行と実測CSV](phase11ea.md) | Measure periodic subgraph calls in CSV |
| 11EB | [実測CSVでジッターと超過を確認](phase11eb.md) | Inspect measured jitter and overruns |
| 11EC | [同期親と非同期起動元を区別した呼び出し履歴](phase11ec.md) | Track call parents and asynchronous origins |
| 11ED | [デバッグ実行から呼び出し履歴を収録](phase11ed.md) | Record call events during debugging |
| 11EE | [デバッグ画面で呼び出し履歴を確認](phase11ee.md) | Inspect call history in the debugger |
| 11EF | [デバッグ履歴をJSONで保存](phase11ef.md) | Save debugger events as JSON |
| 11EG | [ループ枠で未使用の固定入力を削除](phase11eg.md) | Remove an unused input on a loop frame |
| 11EH | [展開したループ内でノードを移動](phase11eh.md) | Move nodes inside expanded loops |
| 11EI | [ループ内の微調整と自動配置](phase11ei.md) | Nudge loop nodes and restore automatic layout |
| 11EJ | [展開したケースで全ページ検索](phase11ej.md) | Find cases across all pages |
| 11EK | [選択した日本語ケースを直接編集](phase11ek.md) | Focus the previewed case when editing |
| 11EL | [大量の文字列ケースをページごとに編集](phase11el.md) | Page through large text case editors |
| 11EM | [言語切替時にケースの下書きを維持](phase11em.md) | Keep case drafts across language changes |
| 11EN | [列挙項目と分岐の下書きを維持](phase11en.md) | Preserve enum item and case drafts |
| 11EO | [循環する配線と順序指定を特定](phase11eo.md) | Trace dependency cycles edge by edge |
| 11EP | [循環経路から接続先へ移動](phase11ep.md) | Navigate from cycle paths to their targets |
| 11EQ | [既存のForループに配列を要素ごとに渡す](phase11eq.md) | Feed array elements into an existing For loop |
| 11ER | [Forの2配列目と長さの扱い](phase11er.md) | Choose how a second For inlet handles unequal lengths |
| 11ES | [Forの全反復から値を収集](phase11es.md) | Collect values from every For iteration |
| 11ET | [配線ごとの通過数と再生時刻](phase11et.md) | Count wire transfers and compute replay times |
| 11EU | [実行中の配線通過を記録](phase11eu.md) | Record observed input transfers |
| 11EV | [記録した配線の通過を再生](phase11ev.md) | Replay recorded wire transfers |
| 11EW | [デバッグした配線をその場で再生](phase11ew.md) | Replay and export debugger wire transfers |
| 11EX | [入力端子ごとの通過回数](phase11ex.md) | Observed transfers per input |
| 11EY | [利用者・文書別のデバッグ設定検査](phase11ey.md) | Validate debug settings by user and document |
| 11EZ | [停止点とプローブの保存・復元](phase11ez.md) | Save and restore breakpoints and probes |
| 11FA | [プローブで過去の出力を確認](phase11fa.md) | Inspect earlier probe outputs |
| 11FB | [許容差を使った回帰比較](phase11fb.md) | Regression comparison with tolerances |
| 11FC | [ブラウザーで基準値と実測値を比較](phase11fc.md) | Compare reference and measured values offline |
| 11FD | [実行結果を回帰比較に取り込む](phase11fd.md) | Compare values from the latest run |
| 11FE | [実行ID別の計測・試験集計](phase11fe.md) | Summarize measurements and tests by run ID |
| 11FF | [ブラウザーで実行別レポートを表示](phase11ff.md) | Browse reports by run ID |
| 11FG | [直前の実行時間を確認・保存](phase11fg.md) | Inspect and save the latest run timings |
| 11FH | [Forの枠に配線して反復結果を収集](phase11fh.md) | Collect loop values by wiring to the For border |
| 11FI | [For・Whileの枠内で停止点とプローブを設定](phase11fi.md) | Debug inside expanded For and While loops |
| 11FJ | [ループ内の配線に通過回数を表示](phase11fj.md) | Show transfer counts inside expanded loops |
| 11FK | [ループ内の右クリックでデバッグ](phase11fk.md) | Debug loop nodes from the context menu |
| 11FL | [抜ける呼び出しを履歴から選択](phase11fl.md) | Step out of a selected call |
| 11FM | [配線画面の右クリックパレット](phase11fm.md) | Find functions and structures on the diagram |
| 11FN | [操作パネルで制御器と表示器を追加](phase11fn.md) | Add controls and indicators on the front panel |
| 11FO | [操作パネルと配線図の端子を相互に移動](phase11fo.md) | Navigate between front panel items and diagram terminals |
| 11FP | [通常のデータ配線を直角に表示](phase11fp.md) | Use right angles for automatic data wires |
| 11FQ | [型を配線の色・太さと端子の形で表示](phase11fq.md) | Distinguish data types by wire color, weight and terminal shape |
| 11FR | [自動配線の分岐点と交差を区別](phase11fr.md) | Distinguish wire junctions from crossings |
| 11FS | [循環経路を配線図で確認](phase11fs.md) | Highlight detected cycles on the diagram |
| 11FT | [見つからない接続元を入力端子に表示](phase11ft.md) | Mark missing sources at the affected inputs |
| 11FU | [重なる縦配線を接続元ごとに分離](phase11fu.md) | Separate overlapping vertical wire runs |
| 11FV | [配線の右クリックでプローブと停止点を設定](phase11fv.md) | Set probes and breakpoints directly on wires |
| 11FW | [算術演算の型エラーを入力ごとに表示](phase11fw.md) | Identify incompatible arithmetic inputs during validation |
| 11FX | [配線図と操作パネルを並べて表示](phase11fx.md) | View the diagram and front panel side by side |
| 11FY | [並べて表示したまま端子と部品を往復](phase11fy.md) | Locate terminals and controls without leaving the paired view |
| 11FZ | [空の文書から加算・分岐・型エラー修正を確認](phase11fz.md) | Verify addition, fan-out and type repair from a blank document |
| 11GA | [Forで囲むときに反復回数を直接指定](phase11ga.md) | Enter an iteration count when wrapping a For loop |
| 11GB | [サブグラフから元の呼び出し位置に戻る](phase11gb.md) | Return from a subgraph to its exact call site |
| 11GC | [サブグラフの端子名と必須入力を配線図で確認](phase11gc.md) | Inspect subgraph port names and required inputs on the diagram |
| 11GD | [展開ループの回数・反復番号・停止条件](phase11gd.md) | Find count, iteration and stop on expanded loops |
| 11GE | [反復間の値と配列要素の表示](phase11ge.md) | See state transfers and indexed array elements |
| 11GF | [操作パネルの自由配置と保存](phase11gf.md) | Place and save front panel controls on a grid |
| 11GG | [操作パネル部品のドラッグとキー移動](phase11gg.md) | Move front panel controls by drag or keyboard |
| 11GH | [操作パネルの作業位置を復元](phase11gh.md) | Restore front panel work areas |
| 11GI | [For作成と同時に反復履歴を表示](phase11gi.md) | Add iteration history while wrapping a For loop |
| 11GJ | [ループから展開位置に戻る](phase11gj.md) | Return to an expanded loop without losing your place |
| 11GK | [ケース検索と配線済みの文字列分岐](phase11gk.md) | Find a wired text branch by searching for Case Structure |
| 11GL | [登録したケースキーを操作パネルで選択](phase11gl.md) | Choose registered case keys on the front panel |
| 11GM | [空白からサブグラフ作成とデバッグを検証](phase11gm.md) | Verify extraction and debugging from a blank diagram |
| 11GN | [ケース編集後に元の表示へ戻る](phase11gn.md) | Restore the selected case after editing |
| 11GO | [展開した枠の入出力を直角配線に統一](phase11go.md) | Route expanded frame terminals at right angles |
| 11GP | [展開枠を横切る直角配線を迂回](phase11gp.md) | Route orthogonal wires around expanded structures |
| 11GQ | [ループと分岐の枠内に直角配線と分岐点を表示](phase11gq.md) | Show orthogonal connections and junctions inside loops and branches |
| 11GR | [手動配置したループ内ノードを避けて配線](phase11gr.md) | Route around repositioned loop nodes |
| 11GS | [実行・停止・一時停止を上部にまとめる](phase11gs.md) | Group Run, Stop and Pause above the shared workspace |
| 11GT | [通常実行の一時停止と続行](phase11gt.md) | Pause and resume an ordinary run at a checkpoint |
| 11GU | [順次領域の同じ手順と表示位置に戻る](phase11gu.md) | Return to the same sequence step and viewport |
| 11GV | [展開中のループに部品を直接ドロップ](phase11gv.md) | Drop palette nodes directly inside expanded loops |
| 11GW | [順次領域の各手順に内部配線を表示](phase11gw.md) | Inspect wiring inside a sequence step |
| 11GX | [枠内の配線にもデータ型を表示](phase11gx.md) | Identify data types inside expanded structures |
| 11GY | [選んだ分岐と表示位置に戻る](phase11gy.md) | Return to the exact branch preview and viewport |
| 11GZ | [分岐の枠内で定数を直接編集](phase11gz.md) | Edit constants inside a branch preview |
| 11HA | [ブラウザー試験の生成先を共通化](phase11ha.md) | Share the offline editor path across browser tests |
| 11HB | [順次領域の手順と後始末で定数を編集](phase11hb.md) | Edit constants in sequence steps and cleanup |
| 11HC | [展開した枠内の循環経路を表示](phase11hc.md) | Highlight cycle paths inside expanded structures |
| 11HD | [展開枠で演算の型エラーを表示](phase11hd.md) | Show arithmetic input errors inside expanded structures |
| 11HE | [枠内で不明な接続元を表示](phase11he.md) | Identify missing sources inside expanded structures |
| 11HF | [ループ内で不明な接続元を解除](phase11hf.md) | Disconnect unresolved inputs in expanded loops |
| 11HG | [分岐と順次領域の中で停止点とプローブを使う](phase11hg.md) | Debug branches and sequence steps from the parent |
| 11HH | [枠内の配線で通過回数を確認](phase11hh.md) | Track data transfers in expanded structures |
| 11HI | [枠内の配線を右クリックしてデバッグ](phase11hi.md) | Debug a wire inside an expanded structure |
| 11HJ | [日本語ケースの実行先を履歴で照合](phase11hj.md) | Verify Japanese case targets against execution history |
| 11HK | [別プロセスで日本語入力後の応答を監視](phase11hk.md) | Watch Japanese input responsiveness from a separate process |
| 11HL | [日本語IMEの手動確認画面](phase11hl.md) | Guide manual Japanese IME checks |
| 11HM | [日本語入力の不一致の理由を表示](phase11hm.md) | Explain mismatches in the manual IME check |
| 11HN | [パレットから For・While の範囲を描く](phase11hn.md) | Draw For and While loops from the palette |
| 11HO | [分岐・手順・後始末の枠内で配線を直す](phase11ho.md) | Rewire branches, steps and cleanup in place |
| 11HP | [分岐・手順・後始末の枠内でノードを追加・削除](phase11hp.md) | Add and remove nodes inside branches and steps |
| 11HQ | [分岐・手順・後始末の枠内配置を調整](phase11hq.md) | Move nodes inside branches and steps |
| 11HR | [分岐・手順・後始末へパレットから配置](phase11hr.md) | Drop palette nodes into branches and steps |
| 11HS | [枠内を右クリックしてノードを配置](phase11hs.md) | Open the palette inside an expanded region |
| 11HT | [サブグラフの入力端子に期待型を表示](phase11ht.md) | Show expected types on subgraph input pins |
| 11HU | [分岐と手順の出力を枠内で変更](phase11hu.md) | Choose the result of a branch or step in place |
| 11HV | [順次領域の枠で既存の処理を囲む](phase11hv.md) | Draw a sequence around existing operations |
| 11HW | [順次領域の枠から手順と後始末を追加する](phase11hw.md) | Append steps and cleanup in the sequence overview |
| 11HX | [配線済みの処理をケース分岐で囲む](phase11hx.md) | Draw a case structure around existing operations |
| 11HY | [展開したケースから日本語キーの編集行を開く](phase11hy.md) | Edit the displayed case key from its frame |
| 11HZ | [移行UIの受入シナリオを一括点検](phase11hz.md) | Run the migration UI workflow checks |
| 11IA | [四則演算の端子名と除算の誤配線表示](phase11ia.md) | Show arithmetic input roles and highlight invalid division wires |
| 12 | Release | 安定版、ドキュメント、配布 |

順序・条件は開発に応じてレビューする。MCP、変換、クロスプラットフォームは後付けにならないよう初期設計で考慮する。

[Phase 2の実装範囲](phase2.md) は基本10演算、型・依存検査、明示順序、並列実行、計測、日英CLI。Phase 3 でブラウザー版を統合した。Dioxus の実機評価は残っている。
