# qd : quick dictionary

`qd`はLLMを利用したCLIの辞書ツールです。

従来のCLI辞書ツールでは単語のみを調べることが中心でしたが、`qd`では単語・イディオムと文章の両方を扱えます。

- 単語・イディオム: 意味、発音、用例、類語、使い方
- 文章: 翻訳、語彙・イディオム、元の文章の構文解析

内部ではLLMのAPIキーを利用します。OpenAI、Claude、Geminiに対応しています。

回答はMarkdownとして生成されます。`glow` がインストールされている場合は、pagerなしの `glow` で標準出力向けに整形して表示します。`glow` が見つからない場合は通常のテキストとして表示します。

## インストール

```sh
cargo build --release
```

生成されたバイナリで初期設定を実行します。

```sh
./target/release/qd init
```

開発中は以下のように実行できます。

```sh
cargo run -- init
cargo run -- underlying
cargo run -- "Waits for the associated thread to finish."
```

## 使い方

### 初期設定

`qd init` では以下を対話式に設定します。

- 利用する provider の選択
- API key の貼り付け
- 利用可能モデル一覧からの選択
- 一覧にない場合の custom model 入力
- 翻訳先言語の選択
- 既存設定ファイルがある場合の上書き確認

モデル一覧は入力した API key を使って実行時に取得します。取得に失敗した場合は、内蔵の候補一覧にフォールバックします。

## 設定ファイルの場所

`qd` は XDG Base Directory の形式に従って設定ファイルを作成します。

`$XDG_CONFIG_HOME` が設定されている場合:

```sh
$XDG_CONFIG_HOME/qd/config.json
```

`$XDG_CONFIG_HOME` が設定されていない場合:

```sh
~/.config/qd/config.json
```

設定例:

```json
{
  "provider": "openai",
  "api_key": "sk-...",
  "model": "gpt-4o-mini",
  "target_language": "Japanese"
}
```

このファイルにはAPIキーが含まれるため、Gitにコミットしないでください。

### 通常実行

単語やイディオムを調べます。

```sh
qd underlying
qd "take off"
```

文章を翻訳し、語彙・イディオムと構文を確認します。

```sh
qd "Waits for the associated thread to finish."
```

文章入力時の出力順は以下です。

1. 翻訳
2. 語彙・イディオム
3. 元の文章の構文解析

構文解析の対象は翻訳後の文章ではなく、入力した元の文章です。

### 対話モード

引数なしで起動すると対話モードが開きます。

```sh
qd
```

対話モードでは語句または文章を入力するたびに回答が表示されます。空入力、`exit`、`quit`、`:q` で終了できます。

## 対応Provider

| Provider | 設定値 |
|---|---|
| OpenAI | `openai` |
| Claude | `claude` |
| Gemini | `gemini` |

## 開発

```sh
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```
