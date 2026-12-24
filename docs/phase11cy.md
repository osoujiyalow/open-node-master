# 11CY　プロジェクトの相対パス解決 / Project-relative paths (IDE-005)

基準ディレクトリを絶対パスで与え、そこから相対パスを解決します。作業ディレクトリ、ファイルの有無、表示言語に依存しません。CLI は UTF-8 のパスを受け、結果を JSON 文字列で返します。

Supply an absolute base directory and a relative path. The result is independent of the working directory, file existence and language. The CLI takes UTF-8 paths and prints a JSON string.

### Linux / macOS

```sh
onm-cli resolve-path /p/src ../lib/a
# "/p/lib/a"
```

### Windows PowerShell

```powershell
onm-cli resolve-path 'C:\p\src' '..\lib\a'
# "C:\\p\\lib\\a"
```

SDK は `onm_sdk::project_path::resolve_relative` で OS 固有の区切りに従い、両方のパスの . と .. を整理します。空の相対位置は基準自体です。親へはルートまで移動できます。絶対位置や Windows のドライブ相対指定は拒否します。

The SDK normalizes both paths using native components. An empty relative path selects the normalized base. Parents stop at the filesystem root. Rooted or prefixed second arguments, including Windows drive-relative forms on Windows, are rejected.

**注意**　基準の外にも移動できます。存在、シンボリックリンク、アクセス権は調べません。既存の作業範囲・権限検査は変更していません。

**Scope**　Paths can leave the base. No existence, symlink or permission checks occur. Existing workspace restrictions are unchanged.

```sh
cargo test --locked -p onm-sdk project_path
cargo test --locked -p onm-cli --test resolve_path
```
