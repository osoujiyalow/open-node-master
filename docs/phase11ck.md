# 11CK　3版の競合を確認 / Inspect three-way conflicts

## 日本語

プロジェクトの「旧版と比較」で「3 版の競合を確認」を有効にします。共通の基準版と外部版を指定してください。比較画面を開いた時点の未保存の内容を含むプロジェクトが手元版です。

編集・参照・配置の競合を別々に表示します。参照候補は該当文書の subgraphs 配列での番号（0 始まり）です。ファイルの再選択やモード変更で進行中の比較を中断し、入力内容を自動統合しません。文書の読込エラーには対象の版を表示します。各文書 8 MiB までです。

## English

Choose Compare in the project tree and enable Check for three-way conflicts. Supply the common base and external files. The local version includes unsaved edits at dialog open.

Review edit, reference and layout conflicts separately. Candidate indices refer to the source document's zero-based subgraphs array. Reselecting a file or switching modes cancels pending comparisons. No changes are merged. Decode errors identify the revision. The limit is 8 MiB per document.

[判定規則 / Conflict rules](phase11cj.md)

`python3 editor/test_conflicts.py`
