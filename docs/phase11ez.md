# 11EZ　停止点とプローブの保存・復元 / Save and restore breakpoints and probes

1. デバッグ実行を終了し、ツリーで「デバッグ設定」を開きます。
2. 自分の利用者IDと、その文書専用の文書IDを入力し「この ID を使用」を選びます。最初の登録では現在の停止点とプローブを引き継ぎます。登録後にIDを切り替えると、確認後に現在の設定とデバッグ履歴を消去します。先に必要な設定を書き出してください。
3. 「設定を書き出す」で [debug.json](phase11ey.md) を保存します。条件式も含みます。測定結果や観測した値は書き出しません。
4. 復元時は同じ文書を開いて同じIDを指定し、「設定を読み込む」でファイルを選びます。現在の設定を置き換え、見つからないノードや版は除いて件数を表示します。ファイル破損、条件式の誤り、ID不一致の場合は元の設定を保ちます。

IDは自分で管理します。文書名からの推測や自動読込はしません。ファイルは平文です。IDによる認証やアクセス制御はありません。条件式に非公開の文字列が含まれる場合は取り扱いに注意してください。設定の上限は1 MiBです。

After debugging, choose Debug settings in the tree. Enter a user ID and an ID unique to this document, then select Use these IDs. The first profile adopts existing settings. Export before switching IDs, which clears debugger history and settings after confirmation. Export settings downloads [debug.json](phase11ey.md) with conditions and no captured values.

Reopen the intended document, bind the same IDs and import the file to replace current settings. Missing nodes or versions are skipped and counted. Invalid conditions, damaged files and mismatched IDs leave existing settings intact. IDs are manual labels. There is no automatic loading, authentication or access control. Store the plain text file privately if conditions contain sensitive literals. Limit 1 MiB.
