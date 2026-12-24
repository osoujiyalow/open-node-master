//! Localize presentation only. Feature IDs and JSON operation names stay stable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ja,
    En,
}

// A requirement can cover several operations (e.g. STR-002). Use the JSON
// name, not the feature ID, to distinguish the executable operations.
const CATALOG: &[(&str, &str, &str, &str, &str)] = &[
    (
        "NUM-001",
        "constant",
        "定数（数値定数・真偽値・文字列・配列）",
        "Constant",
        "∅ → T",
    ),
    (
        "TIM-002",
        "periodic",
        "周期実行",
        "Periodic loop",
        "Array → Array (µs)",
    ),
    (
        "TIM-010",
        "timing_tap",
        "時間モニター",
        "Timing monitor",
        "Periodic → Array",
    ),
    (
        "TYP-006",
        "fixed_point",
        "固定小数点（原値・分数ビット数）",
        "Fixed-point number (raw integer, fraction bits)",
        "iw | uw → Fixed<w,f> | UFixed<w,f>",
    ),
    (
        "TYP-009",
        "to_bytes",
        "u8 配列をバイト列に変換",
        "Convert u8 tensor to raw bytes",
        "Tensor<u8,1> → Bytes",
    ),
    (
        "TYP-009",
        "from_bytes",
        "バイト列を u8 配列に変換",
        "Convert raw bytes to u8 tensor",
        "Bytes → Tensor<u8,1>",
    ),
    (
        "TYP-010",
        "path",
        "パス（POSIX・Windowsの絶対・相対判定）",
        "Path (absolute or relative, POSIX or Windows)",
        "String → Path",
    ),
    (
        "TYP-011",
        "timestamp",
        "時刻を生成（1970年・1904年基準）",
        "Build UTC timestamp (1970 or 1904 epoch)",
        "seconds: i64, nanos: u32 → Timestamp",
    ),
    (
        "TYP-011",
        "split_timestamp",
        "時刻を秒とナノ秒に分解（1970年・1904年基準）",
        "Split UTC timestamp (1970 or 1904 epoch)",
        "Timestamp → seconds: i64 + nanos: u32",
    ),
    (
        "TYP-013",
        "bit_set",
        "ビット集合（最下位が位置0）",
        "Bit set (position 0 is the least significant bit)",
        "Tensor<u32,1> → BitSet<w>",
    ),
    ("TYP-022", "cast", "数値変換", "Numeric cast", "T → U"),
    (
        "SYN-013",
        "pipeline",
        "生産者・消費者",
        "Producer–Consumer",
        "Array → Array",
    ),
    (
        "SYN-009",
        "stream_tap",
        "同期モニター",
        "Stream monitor",
        "Pipeline → Array",
    ),
    ("DAQ-017", "acquire", "模擬収録", "Virtual DAQ", "∅ → Array"),
    ("NUM-002", "add", "加算", "Add", "T, U → common"),
    ("NUM-003", "subtract", "減算", "Subtract", "T, U → common"),
    ("NUM-004", "multiply", "乗算", "Multiply", "T, U → common"),
    ("NUM-005", "divide", "除算", "Divide", "f64, f64 → f64"),
    (
        "NUM-006",
        "div_rem",
        "商と余り（ゼロ方向・床方式）",
        "Quotient and remainder (toward zero or floor)",
        "integer, integer → T + remainder: T",
    ),
    (
        "NUM-007",
        "negate",
        "符号反転",
        "Negate",
        "signed integer | float → T",
    ),
    ("NUM-008", "absolute", "絶対値", "Absolute value", "T → T"),
    ("NUM-009", "reciprocal", "逆数", "Reciprocal", "f64 → f64"),
    ("NUM-010", "power", "累乗", "Power", "f64, f64 → f64"),
    ("NUM-011", "sqrt", "平方根", "Square root", "f64 → f64"),
    (
        "NUM-012",
        "log",
        "対数（底省略時は自然対数）",
        "Logarithm (natural by default)",
        "f64, [base: f64] → f64",
    ),
    ("NUM-013", "exp", "指数関数", "Exponential", "f64 → f64"),
    (
        "NUM-014",
        "sin",
        "正弦（ラジアン）",
        "Sine (radians)",
        "f64 → f64",
    ),
    (
        "NUM-015",
        "cos",
        "余弦（ラジアン）",
        "Cosine (radians)",
        "f64 → f64",
    ),
    (
        "NUM-016",
        "tan",
        "正接（ラジアン）",
        "Tangent (radians)",
        "f64 → f64",
    ),
    (
        "NUM-017",
        "inverse_trig",
        "逆三角関数（ラジアン）",
        "Inverse trigonometric function (asin, acos, atan)",
        "f64 → f64 (rad)",
    ),
    (
        "NUM-018",
        "round_even",
        "丸め（中間値は偶数側）",
        "Round to nearest, ties to even",
        "f64 → f64",
    ),
    (
        "NUM-019",
        "ceil",
        "切り上げ（正の無限大方向）",
        "Ceiling (toward positive infinity)",
        "f64 → f64",
    ),
    (
        "NUM-020",
        "floor",
        "切り捨て（負の無限大方向）",
        "Floor (toward negative infinity)",
        "f64 → f64",
    ),
    (
        "NUM-021",
        "random_uniform",
        "一様乱数（シミュレーション専用・暗号用途不可）",
        "Uniform random number (simulation only, non-cryptographic)",
        "u64 | RngState → f64 [0,1) + state: RngState",
    ),
    (
        "NUM-021",
        "rng_state",
        "乱数の状態を復元",
        "Restore simulation RNG state",
        "splitmix64 v1 → RngState",
    ),
    (
        "NUM-022",
        "make_complex",
        "複素数合成（実部・虚部）",
        "Make complex number (real, imaginary)",
        "f32 | f64, f32 | f64 → Complex<F>",
    ),
    (
        "NUM-023",
        "split_complex",
        "実虚部分離",
        "Split complex number",
        "Complex<F> → F + imaginary: F",
    ),
    ("LOG-001", "equal", "一致", "Equal", "T, U → bool"),
    ("LOG-002", "not_equal", "不一致", "Not equal", "T, U → bool"),
    (
        "LOG-003",
        "greater",
        "より大きい",
        "Greater than",
        "T, U → bool",
    ),
    ("LOG-004", "less", "より小さい", "Less than", "T, U → bool"),
    (
        "LOG-005",
        "greater_equal",
        "以上",
        "Greater than or equal",
        "T, U → bool",
    ),
    (
        "LOG-006",
        "less_equal",
        "以下",
        "Less than or equal",
        "T, U → bool",
    ),
    (
        "LOG-007",
        "in_range",
        "範囲判定（両端の包含を指定）",
        "In range (configurable endpoints)",
        "x, lower, upper → bool",
    ),
    (
        "LOG-008",
        "clamp",
        "範囲制限",
        "Clamp",
        "x, lower, upper → common",
    ),
    (
        "LOG-009",
        "select",
        "条件選択",
        "Select",
        "bool, T, U → common",
    ),
    (
        "LOG-010",
        "bool_and",
        "論理積",
        "Boolean AND",
        "bool, bool → bool",
    ),
    ("LOG-010", "bit_and", "ビット積", "Bitwise AND", "I, I → I"),
    (
        "LOG-011",
        "bool_or",
        "論理和",
        "Boolean OR",
        "bool, bool → bool",
    ),
    (
        "LOG-012",
        "bool_xor",
        "排他的論理和",
        "Boolean XOR",
        "bool, bool → bool",
    ),
    (
        "LOG-012",
        "bit_xor",
        "ビット排他的論理和",
        "Bitwise XOR",
        "I, I → I",
    ),
    ("LOG-013", "bool_not", "否定", "Boolean NOT", "bool → bool"),
    ("LOG-013", "bit_not", "ビット反転", "Bitwise NOT", "I → I"),
    (
        "LOG-014",
        "bit_shift",
        "ビットシフト（ゼロ埋め）",
        "Logical bit shift",
        "U, u64 → U",
    ),
    (
        "LOG-015",
        "bit_rotate",
        "ビット回転",
        "Rotate bits",
        "U, u64 → U",
    ),
    (
        "LOG-016",
        "bit_extract",
        "ビット抽出（最下位が位置0）",
        "Extract bits (least significant bit at 0)",
        "U, u64, u64 → U",
    ),
    (
        "STR-001",
        "concat",
        "文字列連結",
        "Concatenate strings",
        "String, String → String",
    ),
    (
        "STR-002",
        "length",
        "長さ取得（文字数・Unicodeスカラー）",
        "Length (Unicode scalars)",
        "String → f64",
    ),
    (
        "STR-002",
        "byte_length",
        "長さ取得（UTF-8バイト数）",
        "Byte length (UTF-8)",
        "String → f64",
    ),
    (
        "STR-012",
        "utf8_encode",
        "UTF-8に符号化",
        "Encode UTF-8",
        "String → [u8]",
    ),
    (
        "STR-012",
        "utf8_decode",
        "UTF-8を復号",
        "Decode UTF-8",
        "[u8] → String",
    ),
    (
        "STR-003",
        "text_slice",
        "部分文字列（Unicodeスカラー）",
        "Text slice (Unicode scalars)",
        "String, u64, u64 → String",
    ),
    (
        "STR-003",
        "byte_slice",
        "バイト列の切り出し",
        "Byte slice",
        "[u8], u64, u64 → [u8]",
    ),
    (
        "STR-002",
        "scalar_count",
        "文字数（Unicodeスカラー・u64）",
        "Unicode scalar count (u64)",
        "String → u64",
    ),
    (
        "STR-002",
        "utf8_size",
        "UTF-8バイト数（u64）",
        "UTF-8 byte count (u64)",
        "String → u64",
    ),
    (
        "TYP-015",
        "bool_tensor",
        "真偽値配列定数",
        "Boolean tensor constant",
        "→ Tensor<bool,N>",
    ),
    (
        "TYP-016",
        "make_set",
        "集合を作成（整数・真偽値）",
        "Make set (integers or booleans)",
        "Tensor<T,1> → Set<T>",
    ),
    (
        "TYP-016",
        "set_count",
        "集合の要素数",
        "Set element count",
        "Set<T> → u64",
    ),
    (
        "TYP-016",
        "set_contains",
        "集合の所属判定",
        "Set contains element",
        "Set<T>, T → bool",
    ),
    (
        "LOG-017",
        "bool_all",
        "全要素判定",
        "All elements true",
        "Tensor<bool,N> → bool",
    ),
    (
        "ARR-020",
        "tensor_mask",
        "抽出条件指定（マスク）",
        "Filter tensor by mask",
        "Tensor<T,1>, Tensor<bool,1> → Tensor<T,1> + indices: Tensor<u64,1>",
    ),
    (
        "ARR-001",
        "tensor_fill",
        "配列初期化",
        "Fill tensor",
        "T → Tensor<T,N>",
    ),
    (
        "ARR-006",
        "tensor_replace",
        "配列要素置換",
        "Replace tensor element",
        "Tensor<T,N>, T → Tensor<T,N>",
    ),
    (
        "ARR-014",
        "tensor_reverse",
        "配列の反転（軸指定）",
        "Reverse tensor along an axis",
        "Tensor<T,N> → Tensor<T,N>",
    ),
    (
        "ARR-005",
        "tensor_slice",
        "部分配列取得",
        "Slice tensor",
        "Tensor<T,N> → Tensor<T,N>",
    ),
    (
        "ARR-007",
        "tensor_insert",
        "配列への挿入（位置指定）",
        "Insert into 1D tensor",
        "Tensor<T,1>, Tensor<T,1> → Tensor<T,1>",
    ),
    (
        "ARR-013",
        "tensor_concat",
        "配列の連結（軸指定）",
        "Concatenate tensors along an axis",
        "Tensor<T,N>, Tensor<T,N> → Tensor<T,N>",
    ),
    (
        "ARR-011",
        "tensor_sort",
        "配列の並べ替え（安定ソート）",
        "Stable sort",
        "Tensor<T,1> → Tensor<T,1>",
    ),
    (
        "ARR-015",
        "tensor_rotate",
        "配列の回転（循環移動）",
        "Rotate tensor",
        "Tensor<T,1> → Tensor<T,1>",
    ),
    (
        "ARR-016",
        "tensor_unique",
        "重複除去（初出順）",
        "Remove duplicates in first-seen order",
        "Tensor<T,1> → Tensor<T,1>",
    ),
    (
        "ARR-008",
        "tensor_delete",
        "配列から削除",
        "Delete from tensor",
        "Tensor<T,1> → Tensor<T,1> + removed: Tensor<T,1>",
    ),
    (
        "ARR-017",
        "tensor_split",
        "行列分離（行または列）",
        "Split off a row or column",
        "Tensor<T,2> → Tensor<T,2> + removed: Tensor<T,1>",
    ),
    (
        "ARR-018",
        "tensor_stride",
        "間引き（開始位置と間隔）",
        "Take every nth element",
        "Tensor<T,1>, i64, u64 → Tensor<T,1>",
    ),
    (
        "ARR-018",
        "tensor_channels",
        "チャネル分離（順番に振り分け）",
        "Split interleaved channels",
        "Tensor<T,1> → ch0 … ch(k−1): Tensor<T,1>",
    ),
    (
        "ARR-019",
        "tensor_extrema",
        "最大最小（最大値・最小値と先頭の添字）",
        "Maximum, minimum and first positions",
        "Tensor<T,1> → T + max_index: u64, min: T, min_index: u64",
    ),
    (
        "ARR-012",
        "tensor_find",
        "配列内検索（格納値の完全一致・許容差なし）",
        "Find in tensor (exact stored value, no tolerance)",
        "Tensor<T,1>, T, i64 → Option<u64>",
    ),
    (
        "STR-005",
        "text_find",
        "文字列検索（リテラル・Unicodeスカラー位置）",
        "Find literal text (Unicode scalar position)",
        "String, String, u64 → Option<u64>",
    ),
    (
        "STR-006",
        "text_replace",
        "文字列の置換（重ならない一致を全置換）",
        "Replace all non-overlapping matches",
        "String, String, String → String + count: u64",
    ),
    (
        "STR-008",
        "text_case",
        "大小変換（Unicode）",
        "Change Unicode case",
        "String → String",
    ),
    (
        "STR-009",
        "text_trim",
        "空白除去（先頭・末尾・両端）",
        "Trim Unicode whitespace",
        "String → String",
    ),
    (
        "TYP-015",
        "reshape",
        "多次元配列の構築（配列の次元変更・ARR-010）",
        "Reshape vector or tensor",
        "Vector<T> | Tensor<T,N> → Tensor<T,M>",
    ),
    (
        "ARR-002",
        "tensor_shape",
        "各軸の長さ",
        "Tensor shape",
        "Tensor<T,N> → Vector<u64>",
    ),
    (
        "ARR-002",
        "tensor_count",
        "総要素数",
        "Tensor element count",
        "Tensor<T,N> → u64",
    ),
    (
        "ARR-009",
        "transpose",
        "配列の転置",
        "Transpose",
        "Tensor<T,2> → Tensor<T,2>",
    ),
    (
        "ARR-003",
        "nd_index",
        "多次元配列要素取得（軸別添字）",
        "Index multidimensional array",
        "Tensor<T,N> → T | Tensor<T,M>",
    ),
    (
        "ARR-004",
        "tensor_stack",
        "配列構築（先頭に軸を追加）",
        "Stack scalars or tensors along a new first axis",
        "T… → Tensor<T,1> | Tensor<T,N>… → Tensor<T,N+1>",
    ),
    (
        "ARR-004",
        "tensor_stack_padded",
        "補完付き配列構築（有効マスク付き）",
        "Stack tensors with padding and validity mask",
        "T, Tensor<T,N>… → Tensor<T,N+1> + valid: Tensor<bool,N+1>",
    ),
    (
        "ARR-004",
        "array",
        "配列構築",
        "Build array",
        "f64… → [f64]",
    ),
    (
        "ARR-002",
        "size",
        "配列サイズ取得",
        "Array size",
        "[f64] → f64",
    ),
    (
        "ARR-003",
        "index",
        "配列要素取得（添字）",
        "Index array",
        "[f64], f64 → f64",
    ),
    (
        "ARR-007",
        "append",
        "配列への挿入（末尾追加）",
        "Append to array",
        "[f64], f64 → [f64]",
    ),
    (
        "NUM-002",
        "sum",
        "配列の合計（総和）",
        "Array sum",
        "[f64] → f64",
    ),
    (
        "SUB-002",
        "param",
        "入出力宣言（引数）",
        "Subgraph parameter",
        "∅ → T",
    ),
    (
        "SUB-002",
        "port",
        "追加出力端子",
        "Output port",
        "Call | tensor_delete | tensor_split | tensor_extrema | tensor_channels | text_replace | tensor_mask | div_rem | random_uniform | split_complex | tensor_stack_padded | split_timestamp → T",
    ),
    (
        "SUB-001",
        "call",
        "サブグラフ定義の呼出",
        "Call subgraph",
        "T… → U",
    ),
    (
        "CTL-001",
        "for_loop",
        "回数指定ループ",
        "For loop",
        "f64, S, T… → S",
    ),
    (
        "CTL-002",
        "while_loop",
        "条件ループ",
        "While loop",
        "S, T… → S",
    ),
    (
        "CTL-007",
        "iterations",
        "完了した反復回数",
        "Completed iterations",
        "for_loop<S> → f64",
    ),
    (
        "CTL-008",
        "array_trip_count",
        "複数配列の反復回数",
        "Array trip count",
        "[f64], [f64], … → f64",
    ),
    ("CTL-005", "sequence", "順次領域", "Sequence", "T → U"),
    (
        "CTL-009",
        "collect",
        "条件付き結果収集（数値・真偽値）",
        "Collect accepted samples (numeric or Boolean)",
        "for_loop<S> → [f64] | Vector<T> | Tensor<bool,1>",
    ),
    (
        "CTL-009",
        "history",
        "結果自動収集（反復履歴）",
        "Iteration history",
        "for_loop<f64> → [f64]",
    ),
    (
        "UI-006",
        "enum_select",
        "列挙選択",
        "Enum selection",
        "∅ → Enum",
    ),
    ("CTL-004", "enum_case", "列挙分岐", "Enum case", "Enum → T"),
    ("CTL-003", "case", "条件分岐", "Case", "String → T"),
    (
        "CTL-003",
        "branch",
        "真偽分岐",
        "Boolean branch",
        "Bool, … → T",
    ),
    (
        "CTL-003",
        "text_branch",
        "文字列分岐",
        "Text branch",
        "Text, … → T",
    ),
    (
        "DBG-009",
        "display",
        "値の監視（表示）",
        "Display value",
        "T → T",
    ),
];

impl Lang {
    fn localized(self, ja: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Ja => ja,
            Self::En => en,
        }
    }

    pub fn message(self, code: &str) -> &'static str {
        let (ja, en) = match code {
            "SDK" => (
                "拡張パッケージの構成が無効です。",
                "Invalid extension package.",
            ),
            "PERMISSION" => (
                "要求された権限を許可できません。",
                "Unsupported permission.",
            ),
            "TABLE_DELIMITER" => (
                "区切り文字に引用符や改行は使えません。",
                "A delimiter cannot be a quote or line break.",
            ),
            "TABLE_QUOTE" => (
                "セルの引用符を確認してください。",
                "Invalid quoting in a table cell.",
            ),
            "TABLE_COLUMNS" => ("列数が一致しません。", "Column counts do not match."),
            "TABLE_EOL" => (
                "行末には LF または CRLF を使ってください。",
                "Use LF or CRLF to end records.",
            ),
            "TABLE_ROWS" => ("表の行数が一致しません。", "Table row counts do not match."),
            "TABLE_COLUMN" => ("列番号が範囲外です。", "Column index out of range."),
            "STEP_ZERO" => (
                "間引きの間隔には1以上の整数を指定してください。",
                "The stride must be a positive integer.",
            ),
            "CHANNEL_COUNT" => (
                "チャネル数は先頭に0を付けず、1～1024の整数で指定してください。",
                "Use a channel count from 1 to 1024 without leading zeros.",
            ),
            "PATH_INVALID" => (
                "パスには空文字列や NUL 文字を使用できません。",
                "A path must be nonempty and must not contain NUL.",
            ),
            "ARRAY_LENGTH_MISMATCH" => (
                "配列の長さが一致しません。長さを揃えるか、最短の配列に合わせる設定を有効にしてください。",
                "Array lengths differ. Use equal lengths or enable the shortest array option.",
            ),
            "SET_INVALID" => (
                "集合は重複のない昇順で保存し、整数には正規の十進表記を使用してください。",
                "Store unique set members in ascending order using canonical decimal integers.",
            ),
            "BIT_WIDTH" => (
                "ビット幅は1〜1,000,000で指定し、ビット列の長さと一致させてください。",
                "Use a bit width from 1 to 1,000,000 matching the bit string length.",
            ),
            "BIT_RANGE" => (
                "ビット位置、シフト量または抽出範囲が無効です。ビット幅を確認してください。",
                "Invalid bit position, shift amount or extraction range. Check the bit width.",
            ),
            "INVALID_BOUNDS" => (
                "下限と上限を確認してください。下限は上限以下にしてください。",
                "Check the bounds. The lower bound must not exceed the upper bound.",
            ),
            "MASK_LENGTH" => (
                "配列とマスクの長さが一致しません。",
                "The tensor and mask lengths must match.",
            ),
            "EMPTY_NEEDLE" => (
                "空の検索語は使用できません。",
                "The search text must not be empty.",
            ),
            "EMPTY_EXTREMA" => (
                "空の配列には最大値と最小値がありません。",
                "An empty array has no maximum or minimum.",
            ),
            "NO_SAMPLES" => ("平均を求める標本がありません。", "No samples to average."),
            "DISPLAY_DIGITS" => (
                "小数桁数は 0〜15 で指定してください。",
                "Choose between 0 and 15 decimal places.",
            ),
            "RNG_STATE" => (
                "乱数の方式と版は splitmix64 版1、状態は余分な先頭ゼロのない u64 の十進文字列で指定してください。",
                "Use splitmix64 version 1 and a decimal u64 state string without extra leading zeros.",
            ),
            "UNSUPPORTED_TYPE" => (
                "拡張精度の複素数は未対応です。成分には f32 または f64 を指定してください。",
                "Extended-precision complex numbers are unsupported. Use f32 or f64 components.",
            ),
            "FIXED_BITS" => (
                "分数ビット数は0以上で、原値の整数型のビット幅より小さくしてください。",
                "Fraction bits must be nonnegative and less than the raw integer width.",
            ),
            "DOMAIN" => (
                "入力値が関数の定義域外です。",
                "The input is outside the function's domain.",
            ),
            "NUM_RANGE" => (
                "数値の書式または型の範囲を確認してください。",
                "Invalid numeric literal or arithmetic overflow.",
            ),
            "INEXACT" => (
                "正確に変換できません。丸め方式を指定してください。",
                "Inexact conversion. Specify a rounding mode.",
            ),
            "PROMOTION" => (
                "共通の数値型がありません。明示変換してください。",
                "No lossless common type. Convert explicitly.",
            ),
            "PRECISION" => (
                "整数を f64 で正確に表せないため変換を中止しました。",
                "Conversion stopped because the integer cannot be represented exactly as f64.",
            ),
            "BRIDGE" => (
                "計測データのレコードと項目を確認してください。",
                "Check the measurement record and field.",
            ),
            "DAQ" => (
                "模擬計測の設定または状態が不正です。",
                "Invalid virtual acquisition configuration or state.",
            ),
            "ENV_PATH" => ("環境のパスが無効です。", "Invalid environment path."),
            "ENV_VERSION" => (
                "Python の版が指定範囲外です。",
                "Python version outside the requested range.",
            ),
            "UNKNOWN_ENV" => ("未登録の環境です。", "Unknown environment."),
            "STATE_STEPS" => (
                "状態操作を1〜256件指定してください。",
                "Provide 1 to 256 state operations.",
            ),
            "STATE_OPERATION" => ("未定義の状態操作です。", "Unknown state operation."),
            "EVENT_MISSING" => ("イベント発行元が未登録です。", "Unknown event source."),
            "EVENT_RECURSION" => (
                "イベント通知の再帰を検出しました。",
                "Recursive event notification.",
            ),
            "EVENT_DUPLICATE" => (
                "イベント発行元または購読が重複しています。",
                "Duplicate event source or subscription.",
            ),
            "EVENT_EMPTY" => (
                "発行元・受信先の ID や待機対象の購読一覧を空にできません。",
                "Event source IDs, target IDs and wait subscription lists must be nonempty.",
            ),
            "DIAGNOSTIC_EMPTY" => (
                "診断の分類または識別子が空です。",
                "A diagnostic category or identifier is empty.",
            ),
            "READ_TIMEOUT" => (
                "応答待ちがタイムアウトしました。再接続して機器の状態を確認してください。",
                "Reply timed out. Reconnect and check the device state.",
            ),
            "ENUM_EMPTY" => (
                "型IDと元の名前を指定してください。",
                "Specify a type ID and original name.",
            ),
            "ENUM_DUPLICATE" => ("列挙項目IDが重複しています。", "Duplicate enum item ID."),
            "ENUM_UNKNOWN" => ("未登録の列挙項目IDです。", "Unresolved enum item ID."),
            "ENUM_TYPE" => (
                "同じ型IDの列挙選択を直接接続してください。",
                "Connect an enum selection of the same type directly.",
            ),
            "ENUM_MISSING" => ("列挙分岐が不足しています。", "Missing enum case."),
            "STATE_MISSING" => (
                "この範囲に有効な状態がありません。",
                "No active state in this scope.",
            ),
            "STATE_NESTED" => (
                "状態の更新中に別の状態操作を呼び出せません。",
                "Nested state access during an update is not allowed.",
            ),
            "FFT_EMPTY" => (
                "周波数変換する標本がありません。",
                "No samples to transform.",
            ),
            "WAVE_CONFIG" => (
                "時刻のナノ秒は0～999,999,999で指定してください。波形の場合は標本間隔も確認してください。",
                "Timestamp nanoseconds must be in 0–999,999,999. For waveforms, also check the sample interval.",
            ),
            "TIME_CONFIG" => (
                "待機方式・周期・開始時刻・反復回数を確認してください。",
                "Check the wait mode, period, start offset and iteration count.",
            ),
            "TIME_RANGE" => (
                "時間の範囲、順序、時計の一致を確認してください。",
                "Check time bounds, ordering and clock identity.",
            ),
            "TIME_SOURCE" => (
                "時間モニターを周期実行ノードに直接接続してください。",
                "Connect the timing monitor directly to a periodic loop.",
            ),
            "SYNC_CONFIG" => (
                "容量・周期・処理時間・期限・表示間隔を確認してください。",
                "Check capacity, period, service time, timeout and display interval.",
            ),
            "SYNC_SOURCE" => (
                "同期モニターを生産者・消費者ノードに直接接続してください。",
                "Connect the stream monitor directly to a producer–consumer node.",
            ),
            "TIMEOUT" => ("処理が制限時間を超えました。", "Execution timed out."),
            "SYNTAX" => ("構文を確認してください。", "Check the source syntax."),
            "UNSUPPORTED" => (
                "この構文または演算は変換できません。",
                "Unsupported syntax or operation.",
            ),
            "SOURCE_TYPE" => (
                "型または名前を解決できません。",
                "Unresolved name or incompatible type.",
            ),
            "INTEGER_RANGE" => (
                "整数の範囲と精度を保証できません。",
                "Integer range or precision cannot be guaranteed.",
            ),
            "DENIED" => ("この操作は許可されていません。", "Operation denied."),
            "EXPIRED" => ("許可の期限が切れました。", "Grant expired."),
            "CANCELLED" => ("取り消しました。", "Cancelled."),
            "CONFLICT" => (
                "版が異なります。再取得してください。",
                "Revision conflict. Inspect again.",
            ),
            "PATCH" => ("変更内容が不正です。", "Invalid change set."),
            "SAVE" => (
                "新規ファイルに保存できません。",
                "Could not save a new file.",
            ),
            "EMPTY_ID" => ("ノードIDが空です。", "The node ID is empty."),
            "DUPLICATE_ID" => ("ノードIDが重複しています。", "Duplicate node ID."),
            "UNKNOWN_NODE" => ("参照先のノードがありません。", "Referenced node not found."),
            "CYCLE" => ("依存関係が循環しています。", "Dependency cycle detected."),
            "ARITY" => (
                "入力の数が合いません。必須端子の接続を確認してください。",
                "Incorrect number of inputs. Check the required port connections.",
            ),
            "TYPE" => ("データ型が一致しません。", "Data type mismatch."),
            "NON_FINITE" => ("数値が有限ではありません。", "Non-finite number."),
            "DIV_ZERO" => ("ゼロで除算できません。", "Division by zero."),
            "SHAPE" => (
                "配列の次元数、各軸の長さ、要素数を確認してください。",
                "Check the array rank, axis lengths and element count.",
            ),
            "INDEX" => (
                "添字または切り出す範囲が無効です。",
                "Invalid index or slice range.",
            ),
            "COUNT" => ("反復回数の指定が無効です。", "Invalid iteration count."),
            "ITERATION_LIMIT" => (
                "終了条件が成立する前に反復上限に達しました。",
                "Iteration limit reached before the stop condition was met.",
            ),
            "AMBIGUOUS_IMPLEMENTATION" => (
                "入力型に同じ優先度で一致する定義が複数あります。",
                "Multiple implementations match the input types at the same priority.",
            ),
            "NO_IMPLEMENTATION" => (
                "入力型に一致する定義がありません。",
                "No implementation matches the input types.",
            ),
            "UNKNOWN_GRAPH" => (
                "指定したIDと版のサブグラフがありません。",
                "Subgraph ID or version not found.",
            ),
            "DUPLICATE_GRAPH" => (
                "サブグラフのIDと版の組が重複しています。",
                "Duplicate subgraph ID and version.",
            ),
            "RECURSION" => (
                "サブグラフの再帰呼出には対応していません。",
                "Recursive subgraph calls are unsupported.",
            ),
            "PARAM" => (
                "サブグラフの引数宣言が無効です。",
                "Invalid subgraph parameter declaration.",
            ),
            "OUTPUT" => (
                "サブグラフの出力または追加出力端子の接続が無効です。",
                "Invalid subgraph output or output port connection.",
            ),
            "STOP" => (
                "終了条件には真偽値を返すノードを指定してください。",
                "The stop condition requires a Boolean node.",
            ),
            "COLLECT" => (
                "条件付き収集には回数指定ループを直接接続し、本体の公開出力から真偽値の採用条件を指定してください。主出力または指定した公開出力から数値か真偽値を収集できます。",
                "Connect a For loop directly. Choose a public Boolean output for acceptance. Collect numeric or Boolean values from the main output or a named public output.",
            ),
            "ITERATIONS" => (
                "完了した反復回数を取得するには、回数指定ループを直接接続してください。",
                "Connect a For loop directly to read its completed iteration count.",
            ),
            "HISTORY" => (
                "履歴には数値状態の回数指定ループを直接接続してください。",
                "Connect history directly to a for loop with numeric state.",
            ),
            "DEPTH" => (
                "サブグラフの呼出の深さが上限を超えました。",
                "Subgraph call depth limit exceeded.",
            ),
            "LIMIT" => ("処理上限を超えました。", "Processing limit exceeded."),
            "WORKER" => (
                "実行スレッドでエラーが発生しました。",
                "Worker thread failed.",
            ),
            "EXISTS" => (
                "移行先には新しいファイル名を指定してください。",
                "Destination already exists. Choose a new name.",
            ),
            "MIGRATED" => ("形式 2 で新規保存しました。", "Saved a new v2 document."),
            "IO" => ("入出力に失敗しました。", "I/O error."),
            "UTF8" => ("入力が正しいUTF-8ではありません。", "Invalid UTF-8 input."),
            "JSON" => (
                "JSONの内容を読み取れません。",
                "Cannot decode JSON document.",
            ),
            "VERSION" => (
                "未対応の形式バージョンです。",
                "Unsupported format version.",
            ),
            "JOBS" => ("並列実行数の指定が無効です。", "Invalid worker count."),
            "REGION" => (
                "ビルド条件から領域を一つに決定できません。",
                "Build conditions must select exactly one valid region.",
            ),
            "ARGUMENT" => ("引数が無効です。", "Invalid argument."),
            "VALID" => ("検証に成功しました。", "Validation passed."),
            "ELAPSED" => ("経過時間", "Elapsed time"),
            _ => ("不明なエラーです。", "Unknown error."),
        };
        self.localized(ja, en)
    }

    /// Shareable explanation. Do not interpolate a node name, path, device
    /// reply or other caller-supplied context into this text.
    pub fn explain(self, diagnostic: &crate::Diagnostic) -> String {
        let code = diagnostic.code;
        let (ja, en) = match code {
            "IO" | "READ_TIMEOUT" => (
                "接続と入出力先を確認し、未確認の書き込みは再送しないでください。",
                "Check the connection and destination. Do not resend an unconfirmed write.",
            ),
            "TYPE" | "ARITY" | "PARAM" => (
                "入力端子の型と引数の数を確認してください。",
                "Check input types and argument count.",
            ),
            "STATE_MISSING" | "STATE_OPERATION" => (
                "インスタンスの有効期限と操作名を確認してください。",
                "Check the instance lifetime and operation name.",
            ),
            "UTF8" | "JSON" => (
                "入力形式と文字コードを確認してください。",
                "Check the data format and character encoding.",
            ),
            _ => (
                "診断コードを記録して、入力と設定を確認してください。",
                "Record the code and check the inputs and settings.",
            ),
        };
        format!("[{code}] {} {}", self.message(code), self.localized(ja, en))
    }

    pub fn search(self, query: &str) -> Vec<String> {
        let query = query.trim().to_ascii_lowercase();
        CATALOG
            .iter()
            .filter(|&&(id, op, ja, en, _)| {
                [id, op, ja, en]
                    .iter()
                    .any(|s| s.to_ascii_lowercase().contains(&query))
            })
            .map(|&(id, op, ja, en, signature)| {
                let first = self.localized(ja, en);
                let second = self.localized(en, ja);
                format!("{id}\t{op}\t{first} / {second}\t{signature}")
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_have_both_translations() {
        for code in [
            "PRECISION",
            "EMPTY_ID",
            "DUPLICATE_ID",
            "UNKNOWN_NODE",
            "CYCLE",
            "ARITY",
            "TYPE",
            "NON_FINITE",
            "DIV_ZERO",
            "RNG_STATE",
            "UNSUPPORTED_TYPE",
            "FIXED_BITS",
            "DOMAIN",
            "NUM_RANGE",
            "SHAPE",
            "INDEX",
            "COUNT",
            "ITERATION_LIMIT",
            "AMBIGUOUS_IMPLEMENTATION",
            "NO_IMPLEMENTATION",
            "UNKNOWN_GRAPH",
            "DUPLICATE_GRAPH",
            "RECURSION",
            "PARAM",
            "OUTPUT",
            "STOP",
            "COLLECT",
            "ITERATIONS",
            "HISTORY",
            "DEPTH",
            "LIMIT",
            "STATE_STEPS",
            "STATE_OPERATION",
            "EVENT_MISSING",
            "EVENT_RECURSION",
            "EVENT_DUPLICATE",
            "TABLE_DELIMITER",
            "TABLE_QUOTE",
            "TABLE_COLUMNS",
            "TABLE_EOL",
            "TABLE_ROWS",
            "TABLE_COLUMN",
            "STEP_ZERO",
            "CHANNEL_COUNT",
            "PATH_INVALID",
            "ARRAY_LENGTH_MISMATCH",
            "SET_INVALID",
            "BIT_WIDTH",
            "BIT_RANGE",
            "INVALID_BOUNDS",
            "MASK_LENGTH",
            "EMPTY_NEEDLE",
            "EMPTY_EXTREMA",
            "NO_SAMPLES",
            "DISPLAY_DIGITS",
            "EVENT_EMPTY",
            "DIAGNOSTIC_EMPTY",
            "READ_TIMEOUT",
            "ENUM_EMPTY",
            "ENUM_DUPLICATE",
            "ENUM_UNKNOWN",
            "ENUM_TYPE",
            "ENUM_MISSING",
            "STATE_MISSING",
            "STATE_NESTED",
            "FFT_EMPTY",
            "WAVE_CONFIG",
            "TIME_CONFIG",
            "TIME_RANGE",
            "TIME_SOURCE",
            "SYNC_CONFIG",
            "SYNC_SOURCE",
            "WORKER",
            "EXISTS",
            "MIGRATED",
            "IO",
            "UTF8",
            "JSON",
            "VERSION",
            "JOBS",
            "REGION",
            "ARGUMENT",
            "VALID",
            "ELAPSED",
        ] {
            for lang in [Lang::Ja, Lang::En] {
                assert_ne!(lang.message(code), lang.message(""), "{code}");
            }
            assert_ne!(Lang::Ja.message(code), Lang::En.message(code));
        }
    }

    #[test]
    fn search_uses_both_languages_and_stable_keys() {
        for lang in [Lang::Ja, Lang::En] {
            assert_eq!(lang.search("").len(), 118);
            assert!(lang.search("missing-operation").is_empty());
            for &(id, op, ja, en, signature) in CATALOG {
                for query in [id, op, ja, en] {
                    assert!(
                        lang.search(query).iter().any(|line| {
                            line.starts_with(&format!("{id}\t{op}\t"))
                                && line.contains(ja)
                                && line.contains(en)
                                && line.ends_with(signature)
                        }),
                        "{lang:?} {query} {op}"
                    );
                }
            }
        }
        // Substring search also matches "ADD" inside "padded".
        let matches = Lang::En.search(" ADD ");
        assert_eq!(matches, Lang::En.search("add"));
        assert_eq!(Lang::En.search(" 加算 "), matches[..1]);
        assert!(matches.iter().any(|s| s.contains("tensor_stack_padded")));
        assert_eq!(
            Lang::En.search("回数指定ループ"),
            Lang::En.search("For loop")
        );
        assert_eq!(Lang::Ja.search("条件ループ"), Lang::Ja.search("WHILE_LOOP"));
        assert_eq!(Lang::En.search("配列要素取得"), Lang::En.search("index"));
        assert_eq!(Lang::Ja.search("ARR-002").len(), 3);
        let mut constructors = Lang::En.search("bool_tensor");
        constructors.extend(Lang::En.search("ARR-010"));
        assert_eq!(Lang::En.search("TYP-015"), constructors);
        assert_eq!(Lang::Ja.search("NUM-002").len(), 2);
        assert_eq!(Lang::Ja.search("str-002").len(), 4);
        assert_eq!(Lang::Ja.search("TYP-009").len(), 2);
        assert_eq!(Lang::En.search("TYP-009"), Lang::En.search("raw bytes"));
        assert_eq!(Lang::Ja.search("TYP-016").len(), 3);
        assert_eq!(
            Lang::En.search("set_contains"),
            Lang::En.search("集合の所属判定")
        );
        let mut byte_counts = Lang::Ja.search("BYTE_LENGTH");
        byte_counts.extend(Lang::Ja.search("UTF8_SIZE"));
        assert_eq!(Lang::Ja.search("バイト数"), byte_counts);
        assert!(Lang::Ja.search("add")[0].contains("加算 / Add"));
        assert!(Lang::En.search("add")[0].contains("Add / 加算"));
    }
}

#[test]
fn explanation_retains_unknown_codes_but_no_raw_context() {
    for lang in [Lang::Ja, Lang::En] {
        for code in [
            "UNKNOWN_VENDOR_CODE",
            "TYPE",
            "IO",
            "UTF8",
            "STATE_OPERATION",
        ] {
            let message = lang.explain(&crate::Diagnostic::new(code, "private-value"));
            assert!(message.contains(code));
            assert!(!message.contains("private-value"));
            assert!(message.len() > lang.message(code).len() + code.len() + 3);
        }
    }
}
