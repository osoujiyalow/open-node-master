# Open Node Master（ONM・仮称）

[製品の目的](docs/PRODUCT.md) · [設計指針](docs/DESIGN.md) · [安全と権限](docs/SECURITY.md)

LabVIEWユーザーが移行しやすく、ノード・テキストコード・AIを相互に利用できる独立した開発環境を目指す。研究・計測・機器制御にも一般的な開発にも利用できるよう、Rustを中心に設計する。

## ブラウザー版を試す

Rust と Python 3.10 以降が使える環境で、リポジトリのルートから実行します。

```sh
rustup target add wasm32-wasip1
python3 editor/build.py
```

最後に表示された HTML ファイルをデスクトップブラウザーで開きます。初期例 **bilingual** で「実行」を押すと「測定開始」の計算結果が **42** になります。[最初の操作](docs/phase3.md)・[日英と移行UIの受入条件](docs/requirements/scenarios.md)・[実装と試験の記録](docs/development-progress.md)を参照してください。

<details>
<summary>各フェーズの機能と使い方</summary>

**[四則演算の端子名と除算の誤配線表示](docs/phase11ia.md)**

**[移行UIの受入シナリオを一括点検](docs/phase11hz.md)**

**[展開したケースから日本語キーの編集行を開く](docs/phase11hy.md)**

**[配線済みの処理をケース分岐で囲む](docs/phase11hx.md)**

**[順次領域の枠から手順と後始末を追加する](docs/phase11hw.md)**

**[順次領域の枠で既存の処理を囲む](docs/phase11hv.md)**

**[分岐と手順の出力を枠内で変更](docs/phase11hu.md)**

**[サブグラフの入力端子に期待型を表示](docs/phase11ht.md)**

**[枠内を右クリックしてノードを配置](docs/phase11hs.md)**

**[分岐・手順・後始末へパレットから配置](docs/phase11hr.md)**

**[分岐・手順・後始末の枠内配置を調整](docs/phase11hq.md)**

**[分岐・手順・後始末の枠内でノードを追加・削除](docs/phase11hp.md)**

**[分岐・手順・後始末の枠内で配線を直す](docs/phase11ho.md)**

**[パレットから For・While の範囲を描く](docs/phase11hn.md)**

**[日本語入力の不一致の理由を表示](docs/phase11hm.md)**

**[日本語IMEの手動確認画面](docs/phase11hl.md)**

**[別プロセスで日本語入力後の応答を監視](docs/phase11hk.md)**

**[日本語ケースの実行先を履歴で照合](docs/phase11hj.md)**

**[枠内の配線を右クリックしてデバッグ](docs/phase11hi.md)**

**[枠内の配線で通過回数を確認](docs/phase11hh.md)**

**[分岐と順次領域の中で停止点とプローブを使う](docs/phase11hg.md)**

**[ループ内で不明な接続元を解除](docs/phase11hf.md)**

**[枠内で不明な接続元を表示](docs/phase11he.md)**

**[展開枠で演算の型エラーを表示](docs/phase11hd.md)**

**[展開した枠内の循環経路を表示](docs/phase11hc.md)**

**[順次領域の手順と後始末で定数を編集](docs/phase11hb.md)**

**[ブラウザー試験の生成先を共通化](docs/phase11ha.md)**

**[分岐の枠内で定数を直接編集](docs/phase11gz.md)**

**[選んだ分岐と表示位置に戻る](docs/phase11gy.md)**

**[枠内の配線にもデータ型を表示](docs/phase11gx.md)**

**[順次領域の各手順に内部配線を表示](docs/phase11gw.md)**

**[展開中のループに部品を直接ドロップ](docs/phase11gv.md)**

**[順次領域の同じ手順と表示位置に戻る](docs/phase11gu.md)**

**[通常実行の一時停止と続行](docs/phase11gt.md)**

**[実行・停止・一時停止を上部にまとめる](docs/phase11gs.md)**

**[手動配置したループ内ノードを避けて配線](docs/phase11gr.md)**

**[ループと分岐の枠内に直角配線と分岐点を表示](docs/phase11gq.md)**

**[展開枠を横切る直角配線を迂回](docs/phase11gp.md)**

**[展開した枠の入出力を直角配線に統一](docs/phase11go.md)**

**[ケース編集後に元の表示へ戻る](docs/phase11gn.md)**

**[空白からサブグラフ作成とデバッグを検証](docs/phase11gm.md)**

**[登録したケースキーを操作パネルで選択](docs/phase11gl.md)**

**[ケース検索と配線済みの文字列分岐](docs/phase11gk.md)**

**[ループから展開位置に戻る](docs/phase11gj.md)**

**[For作成と同時に反復履歴を表示](docs/phase11gi.md)**

**[操作パネルの作業位置を復元](docs/phase11gh.md)**

**[操作パネル部品のドラッグとキー移動](docs/phase11gg.md)**

**[操作パネルの自由配置と保存](docs/phase11gf.md)**

**[反復間の値と配列要素の表示](docs/phase11ge.md)**

**[展開ループの回数・反復番号・停止条件](docs/phase11gd.md)**

**[サブグラフの端子名と必須入力を配線図で確認](docs/phase11gc.md)**

**[サブグラフから元の呼び出し位置に戻る](docs/phase11gb.md)**

**[Forで囲むときに反復回数を直接指定](docs/phase11ga.md)**

**[空の文書から加算・分岐・型エラー修正を確認](docs/phase11fz.md)**

**[並べて表示したまま端子と部品を往復](docs/phase11fy.md)**

**[配線図と操作パネルを並べて表示](docs/phase11fx.md)**

**[算術演算の型エラーを入力ごとに表示](docs/phase11fw.md)**

**[配線の右クリックでプローブと停止点を設定](docs/phase11fv.md)**

**[重なる縦配線を接続元ごとに分離](docs/phase11fu.md)**

**[見つからない接続元を入力端子に表示](docs/phase11ft.md)**

**[循環経路を配線図で確認](docs/phase11fs.md)**

**[自動配線の分岐点と交差を区別](docs/phase11fr.md)**

**[型を配線の色・太さと端子の形で表示](docs/phase11fq.md)**

**[通常のデータ配線を直角に表示](docs/phase11fp.md)**

**[操作パネルと配線図の端子を相互に移動](docs/phase11fo.md)**

**[操作パネルで制御器と表示器を追加](docs/phase11fn.md)**

**[配線画面の右クリックパレット](docs/phase11fm.md)**

**[抜ける呼び出しを履歴から選択](docs/phase11fl.md)**

**[ループ内の右クリックでデバッグ](docs/phase11fk.md)**

**[ループ内の配線に通過回数を表示](docs/phase11fj.md)**

**[For・Whileの枠内で停止点とプローブを設定](docs/phase11fi.md)**

**[Forの枠に配線して反復結果を収集](docs/phase11fh.md)**

**[直前の実行時間を確認・保存](docs/phase11fg.md)**

**[ブラウザーで実行別レポートを表示](docs/phase11ff.md)**

**[実行ID別の計測・試験集計](docs/phase11fe.md)**

**[実行結果を回帰比較に取り込む](docs/phase11fd.md)**

**[ブラウザーで基準値と実測値を比較](docs/phase11fc.md)**

**[許容差を使った回帰比較](docs/phase11fb.md)**

**[プローブで過去の出力を確認](docs/phase11fa.md)**

**[停止点とプローブの保存・復元](docs/phase11ez.md)**

**[利用者・文書別のデバッグ設定検査](docs/phase11ey.md)**

**[入力端子ごとの通過回数](docs/phase11ex.md)**

**[デバッグした配線をその場で再生](docs/phase11ew.md)**

**[記録した配線の通過を再生](docs/phase11ev.md)**

**[実行中の配線通過を記録](docs/phase11eu.md)**

**[配線ごとの通過数と再生時刻](docs/phase11et.md)**

**[Forの全反復から値を収集](docs/phase11es.md)**

**[Forの2配列目と長さの扱い](docs/phase11er.md)**

**[既存のForループに配列を要素ごとに渡す](docs/phase11eq.md)**

**[循環経路から接続先へ移動](docs/phase11ep.md)**

**[循環する配線と順序指定を特定](docs/phase11eo.md)**

**[列挙項目と分岐の下書きを維持](docs/phase11en.md)**

**[言語切替時にケースの下書きを維持](docs/phase11em.md)**

**[大量の文字列ケースをページごとに編集](docs/phase11el.md)**

**[選択した日本語ケースを直接編集](docs/phase11ek.md)**

**[展開したケースで全ページ検索](docs/phase11ej.md)**

**[ループ内の微調整と自動配置](docs/phase11ei.md)**

**[展開したループ内でノードを移動](docs/phase11eh.md)**

**[ループ枠で未使用の固定入力を削除](docs/phase11eg.md)**

**[デバッグ履歴をJSONで保存](docs/phase11ef.md)**

**[デバッグ画面で呼び出し履歴を確認](docs/phase11ee.md)**

**[デバッグ実行から呼び出し履歴を収録](docs/phase11ed.md)**

**[同期親と非同期起動元を区別した呼び出し履歴](docs/phase11ec.md)**

**[実測CSVでジッターと超過を確認](docs/phase11eb.md)**

**[サブグラフの周期実行と実測CSV](docs/phase11ea.md)**

**[位相を維持する周期実行](docs/phase11dz.md)**

**[端子IDで呼び出し先を切り替える](docs/phase11dy.md)**

**[端子IDで引数を接続](docs/phase11dx.md)**

**[画面から自己再帰を試す](docs/phase11dw.md)**

**[CLIで階乗と再帰上限を試す](docs/phase11dv.md)**

**[深さを制限した自己再帰と相互再帰](docs/phase11du.md)**

**[呼び出し単位の協調停止](docs/phase11dt.md)**

**[呼び出しノードの端子ヘルプ](docs/phase11ds.md)**

**[サブグラフの端子ヘルプ](docs/phase11dr.md)**

**[固定版の動的呼び出し](docs/phase11dq.md)**

**[呼び出しごとに独立したサブグラフ実行](docs/phase11dp.md)**

**[非再入呼び出しの受付と取消](docs/phase11do.md)**

**[呼び出し先と変換のプレビュー](docs/phase11dn.md)**

**[配線型から呼び出し先を選択](docs/phase11dm.md)**

**[入力型によるサブグラフ選択](docs/phase11dl.md)**

**[複数の欠落参照を一括修復](docs/phase11dk.md)**

**[欠落したサブグラフの修復](docs/phase11dj.md)**

**[対象環境と実行計画の表示](docs/phase11di.md)**

**[対象環境ごとの実行計画](docs/phase11dh.md)**

**[出力ごとの余白と最小サイズ](docs/phase11dg.md)**

**[別ウィンドウの出力モニター](docs/phase11df.md)**

**[複数文書の検索と置換コピー](docs/phase11de.md)**

**[表示名と注釈の検索置換](docs/phase11dd.md)**

**[サブグラフの一括開閉](docs/phase11dc.md)**

**[入出力タブ](docs/phase11db.md)**

**[押しボタンと操作ロック](docs/phase11da.md)**

**[入力範囲と補正通知](docs/phase11cz.md)**

**[プロジェクトの相対パス解決](docs/phase11cy.md)**

**[出力の単位表示](docs/phase11cx.md)**

**[波形の時刻軸と欠測表示](docs/phase11cw.md)**

**[RGBA8 画像表示](docs/phase11cv.md)**

**[模擬収録の履歴チャート](docs/phase11cu.md)**

**[測定順を保つ XY グラフ](docs/phase11ct.md)**

**[2次元配列を表で確認](docs/phase11cs.md)**

**[数値出力の小数桁設定](docs/phase11cr.md)**

**[操作パネルの出力ゲージ](docs/phase11cq.md)**

**[回転ダイヤルで数値を調整](docs/phase11cp.md)**

**[操作パネルの数値スライダー](docs/phase11co.md)**

**[サブグラフのループ内で直接配線](docs/phase11cn.md)**

**[サブグラフ内のループ定数を編集](docs/phase11cm.md)**

**[計測時刻の地域別表示](docs/phase11cl.md)**

**[ブラウザーで3版の競合を確認](docs/phase11ck.md)**

**[3版の競合検出](docs/phase11cj.md)**

**[編集中の配線図と旧版の比較](docs/phase11ci.md)**

**[動作と配置の差分を確認](docs/phase11ch.md)**

**[サブグラフの依存関係](docs/phase11cg.md)**

**[ブラウザーでループを停止](docs/phase11cf.md)**

**[ループ取消時に後始末を実行](docs/phase11ce.md)**

**[分岐の中身を親画面で切り替える](docs/phase11cd.md)**

**[パレットから分岐を新規作成](docs/phase11cc.md)**

**[キーと参照先から分岐を検索](docs/phase11cb.md)**

**[真偽と文字列の分岐表を編集](docs/phase11ca.md)**

**[選んだ分岐だけを実行](docs/phase11bz.md)**

**[クリックとキーボード配線でも接続理由を表示](docs/phase11by.md)**

**[ドラッグ中に接続先を検査](docs/phase11bx.md)**

**[展開したループ内をドラッグで配線](docs/phase11bw.md)**

**[ループ内の数値配列定数](docs/phase11bv.md)**

**[ループ内の日本語と英語の文字列定数](docs/phase11bu.md)**

**[ループ内の真偽値定数と停止条件](docs/phase11bt.md)**

**[直前の確定値を取り出すフィードバック](docs/phase11bs.md)**

**[条件で選んだプロジェクトの検証と実行](docs/phase11br.md)**

**[ビルド条件から領域を選ぶ](docs/phase11bq.md)**

**[枠内で次回値と停止条件を指定](docs/phase11bp.md)**

**[枠内の孤立ノードを削除](docs/phase11bo.md)**

**[展開した枠内にノードを追加](docs/phase11bn.md)**

**[枠内で配線を解除](docs/phase11bm.md)**

**[枠の中でノードを配線](docs/phase11bl.md)**

**[枠内の配列・文字列への配線](docs/phase11bk.md)**

**[枠内の空き端子へ直接配線](docs/phase11bj.md)**

**[列挙ケースを展開](docs/phase11bi.md)**

**[展開した枠を避ける配線](docs/phase11bh.md)**　自動配線を一時的に枠の外へ回します。

**[枠内の定数を直接編集](docs/phase11bg.md)**　親画面の配線を見ながら数値を調整できます。

**[枠から停止条件を開く](docs/phase11bf.md)**　While の停止判定や For の早期終了設定へ直接移動できます。

**[For の枠から出力を追加](docs/phase11be.md)**　枠の右側から全履歴や条件付きの出力を作れます。

**[順次領域を横に展開](docs/phase11bd.md)**　親画面から任意の段や後始末を直接開けます。

**[親画面で文字列ケースを確認](docs/phase11bc.md)**　配線を表示したままキーと値を切り替えて確認できます。

**[真偽値の条件付き収集](docs/phase11bb.md)**　採用条件と収集する値を別々に選べます。

**[整数と f32 の条件付き収集](docs/phase11ba.md)**　全件を除外しても型を維持します。

**[For の右クリックから条件付き収集](docs/phase11az.md)**　取り出す数値と採用条件を選んで表示できます。

**[For の条件付き収集](docs/phase11ay.md)**　条件を満たした回だけ数値を配列に取り出せます。

**[For の早期終了](docs/phase11ax.md)**　停止条件を指定し、完了回数と履歴を確認できます。

**[2配列から積和ループを作る](docs/phase11aw.md)**　配列を二つ選び、長さの扱いを選択できます。

**[複数の配列を For で扱う](docs/phase11av.md)**　長さの違いを検出し、指定時だけ短い方に合わせます。

**[For の反復履歴を表示](docs/phase11au.md)**　最終値の配線を残したまま各回の値を確認できます。

**[配列の先頭から指定した件数だけ積算](docs/phase11at.md)**　反復回数の上限を指定できます。

**[For での配列参照](docs/phase11as.md)**　要素を取り出すためだけに使う固定配列を反復ごとに複製する処理を省きました。

**[数値配列を For で積算](docs/phase11ar.md)**　右クリックで編集可能なループを作成できます。

**[ループの固定入力を追加](docs/phase11aq.md)**　外の値を枠に配線し、各反復で同じ値を使えます。

**[Shift＋ドラッグで範囲選択](docs/phase11ap.md)**　処理をまとめて選び、右クリックでループに変換できます。

**[既存の処理を For・While で囲む](docs/phase11ao.md)**　例題 wrap_loop で、加算と停止判定をループにまとめられます。

**[フェーズ11AO　集合](docs/phase11ao.md)**　整数・真偽値の重複を除き、集合の要素数と指定した値の有無を確認できます。

**[親画面でループを展開](docs/phase11an.md)**　For・While の ＋ で内部の処理と親の配線を一緒に確認できます。

**[フェーズ11AN　バイト列の往復](docs/phase11an.md)**　ゼロや非 UTF-8 データを含むバイト列をそのまま配列に戻せます。

**[ループ枠の配線](docs/phase11am.md)**　前回値・反復番号・次回値・停止条件を枠の端子に配線できます。

**[フェーズ11AM　時刻と基準年](docs/phase11am.md)**　時刻を秒とナノ秒に分けて扱い、1904年と1970年の基準を変換できます。

**[フェーズ11AL　パスの判定](docs/phase11al.md)**　ファイルを開かずに POSIX と Windows の絶対・相対パスを判定できます。

**[フェーズ11AK　ビット集合](docs/phase11ak.md)**　指定した位置のビットを立て、幅と先頭のゼロを保ちます。

**[フェーズ11AJ　固定小数点](docs/phase11aj.md)**　整数の符号と幅を保ち、固定小数点の値を正確に表示します。

**[フェーズ11AI　配列の構築と補完](docs/phase11ai.md)**　異なる形状を補い、元の要素と補完位置を区別できます。

**[フェーズ11AH　複素数の合成と分離](docs/phase11ah.md)**　実部と虚部の精度を保って合成・分離します。

**[フェーズ11AG　乱数列の再現](docs/phase11ag.md)**　乱数生成の状態を渡し、同じ系列を途中から再現できます。

**[フェーズ11AF　丸め・切り上げ・切り捨て](docs/phase11af.md)**　中間値の偶数丸めと正負の方向への丸めを比較できます。

**[フェーズ11AE　実数関数](docs/phase11ae.md)**　累乗・平方根・対数・指数・三角関数と逆三角関数を使えます。

**[フェーズ11AD　商と余り・単項演算](docs/phase11ad.md)**　商の丸め方を変更し、余りや逆数を確認できます。

**[フェーズ11AC　選択マスクと全要素判定](docs/phase11ac.md)**　真偽値の配列で選んだ要素と元の位置を取り出せます。

**[フェーズ11AB　文字列の編集](docs/phase11ab.md)**　文字列の置換件数を取り出し、大小変換や空白除去を試せます。

**[フェーズ11AA　間引きとチャネル分離](docs/phase11aa.md)**　末尾の標本を残したままチャネルを分離できます。

**[フェーズ11Z　シフト・回転・抽出](docs/phase11z.md)**　符号なし整数のビットを移動、回転、抽出します。

**[フェーズ11Y　論理演算とビット演算](docs/phase11y.md)**　真偽値の論理演算と整数のビット演算を区別します。

**[フェーズ11X　範囲判定と条件選択](docs/phase11x.md)**　区間の端点を指定し、値の制限や結果の選択を試せます。

**[フェーズ11W　値の比較](docs/phase11w.md)**　数値の大小や文字列・真偽値・検索結果の一致を確認できます。

**[フェーズ11V　配列と文字列の検索](docs/phase11v.md)**　先頭位置での一致と未検出を区別できます。

**[フェーズ11U　最大値・最小値と位置](docs/phase11u.md)**　数値列の最大・最小と、それぞれが初めて現れる位置を取得できます。

**[フェーズ11T　削除した要素の取出し](docs/phase11t.md)**　配列から取り出した要素と残りの配列を両方取得できます。

**[フェーズ11S　数値列の順序](docs/phase11s.md)**　安定ソート、循環移動、重複除去を試せます。

**[フェーズ11R　部分配列・挿入・連結](docs/phase11r.md)**　軸ごとに範囲を指定し、配列を切り出せます。

**[フェーズ11Q　配列編集](docs/phase11q.md)**　初期化、1要素の置換と指定軸の反転を試せます。

**[フェーズ11P　日本語ケース編集](docs/phase11p.md)**　変換取消時の選択範囲を復元し、変換中の誤実行を防ぎます。

**[フェーズ11O　行列操作](docs/phase11o.md)**　行と列の長さを取得し、形状変更と転置の違いを試せます。

**[フェーズ11N　多次元配列](docs/phase11n.md)**　行列をサブグラフに渡し、指定した位置の値を補正できます。

**[フェーズ11M　補正としきい値の判定](docs/phase11m.md)**　以上判定とサブグラフの必須端子の確認を試せます。

**[フェーズ11L　UTF-8 とバイト列](docs/phase11l.md)**　文字とバイトを指定して切り出し、不正な UTF-8 の位置を確認できます。

**[フェーズ11K　同期収録](docs/phase11k.md)**　出力と画像の対応、期限切れ、再トリガを模擬計測で試せます。

**[フェーズ11H　波形と周波数変換](docs/phase11h.md)**　標本を時間軸に表示し、FFT と逆変換の誤差を確認できます。

**[フェーズ11G　CSV 列の平均](docs/phase11g.md)**　単表の列平均と複数表の行別平均を日英画面と CLI で計算できます。

**[フェーズ11F　購読イベントの待機](docs/phase11f.md)**　状態保持サブグラフの更新と期限切れを Rust で試せます。

**[フェーズ11E　配線経路と注釈](docs/phase11e.md)**　グラフごとに中継点と注釈を保存できます。

**[フェーズ11D　列挙選択と列挙分岐](docs/phase11d.md)**　項目 ID を保持して日本語名を変更。複数ノードの左揃えにも対応。

**[フェーズ11C　複数エラーの表示](docs/phase11c.md)**　通常処理と後始末で発生したエラーを呼出経路付きで確認。

**[フェーズ11A　状態保持サブグラフ](docs/phase11a.md)**　状態の版と変更イベントを確認する積算例、IME入力の保護。

**[フェーズ10.9　周期実行とジッター](docs/phase109.md)**　待機方式の比較、並列ループの実測、CSVのグラフ表示。

**[フェーズ10.8　並列処理と同期](docs/phase108.md)**　生産者・消費者と同期モニターの配線例、表示と記録を分離した模擬収録。

**[フェーズ10.7　数値型と型変換](docs/phase107.md)**　整数8種類、単精度・倍精度、型変換、計測データの精度保持。

**[フェーズ10.6　点検後の修正](docs/phase106.md)**　同期収録、配列のサブグラフ入力、内部配線の複製、整数の精度を修正。

**[フェーズ10.5　実装点検](docs/audit/phase105/README.md)**　454件の要求別判定と修正候補、再現手順。

**[フェーズ10 計測データの移行](docs/phase10.md)**　Bridge で CSV・TSV を配線図に変換し、移行候補を確認できます。

**[フェーズ9.5の同期収録](docs/phase95.md)**　synchronized を実行すると、模擬波形を確認して CSV を保存できます。

**[フェーズ9の模擬計測](docs/phase9.md)**　DAQ 画面でトリガや期限を試し、収録結果を配線図に挿入できます。

**[フェーズ8の拡張部品と SDK](docs/phase8.md)**　自作サブグラフを部品化し、入出力を確認して別のプロジェクトに挿入できます。

**[フェーズ7.5の変換例](docs/phase75.md)**　日英の「変換」画面で加算ループ、日本語の文字列分岐、配列、複数の戻り値など14種類を試せます。

**[フェーズ7のコード変換](docs/phase7.md)**　「変換」で Python・Rust の小さな計算関数をサブグラフとして取り込み、対応する配線図からコードを書き出せます。

**[フェーズ6のMCP連携](docs/mcp.md)**　日英の設定画面とローカルサーバーを追加しました。保存済みのプロジェクトを指定し、読取、編集、実行を個別に許可します。

**[フェーズ5のデバッグ手順](docs/phase5.md)**　日英の配線図で停止点を設定し、サブグラフへのステップイン、配線の値と実行時間の確認ができます。デバッグには WebAssembly JSPI 対応ブラウザーを使います。実機制御は未実装です。

</details>

[フェーズ2.5の実行方法と4例](docs/phase25.md) ・ [温度判定のサブグラフ](examples/phase25/inspection.onm)

## 確定した方針

- 初版から日本語と英語の両方に対応する。画面・検索・診断を日英で提供し、言語を切り替えてもUTF-8のプロジェクトデータとIDを維持する。
- Rust主体。必要な部分のみ他言語・外部SDKを利用する。
- Windows、macOS、Linux、iOS/iPadOS、Androidを目標とし、Webも検討する。
- GUI候補はDioxus。試作で操作性・描画速度・移植性を検証し、必要ならwgpuを検討する。
- GUI、CLI、MCP Server/Client、実行エンジン、共通IRを分離する。
- データフロー・自動並列実行・明示的な実行順序を扱う。
- `.onm`（UTF-8 JSON）、永続ID、JSON Schema、バージョン管理、GUI配置と処理の分離。
- テキストコードとの相互変換。Rust・Pythonを優先し、C/C++/C#等を段階追加。
- AIベンダーに依存しないMCP Server/Client。AI必須ではない。機器操作・実行は権限を分離する。
- GitHub Public、Codespaces、Codex Cloud等のAI、GitHub Actionsによる開発基盤。
- 本体は MIT OR Apache-2.0。公式配布は無償を方針とし、商用利用・別ブランドでの再配布は各ライセンスの条件に従い許可する。名称とロゴ等は別規定。
- 独自の実装・UI・設計とする。既存製品のコードや画像を複製しない。

## 開発

```sh
cargo test --workspace --locked
cargo run --locked -p onm-cli -- --jobs 4 --trace run examples/bilingual.onm
```

[実行例とファイル仕様](docs/phase2.md)

[Architecture](docs/architecture.md) / [保存形式](docs/file-format.md) / [言語変換](docs/conversion.md) / [MCP](docs/mcp.md) / [ロードマップ](docs/roadmap.md) / [開発環境](docs/development.md)
