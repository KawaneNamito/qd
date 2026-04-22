# `qd init` モジュール設計

## 目的

`README.ja.md` の仕様に合わせて、`qd init` で以下を対話式に設定する。

- 利用する provider の選択
- API key の入力
- API key を使った利用可能モデル一覧の取得
- モデル一覧からの選択
- 一覧にない場合の custom model 入力
- 翻訳先言語の選択
- 既存設定ファイルがある場合の上書き確認

参照元の `/home/namito/development/qql` は `InitUi` と `ModelCatalog` を trait 化しており、対話 UI と外部 API 呼び出しをテスト可能に分離している。この構造を `qd` でも採用する。一方で `qd` は辞書 CLI であり、README 上は単一 provider を選ぶ仕様なので、`qql` の複数 provider 同時実行モデルは初期設計では採用しない。

## 想定ディレクトリ構造

```text
src/
├── main.rs        # バイナリエントリポイント
├── lib.rs         # ライブラリモジュール公開
├── cli.rs         # clap による CLI 定義
├── app.rs         # コマンド分岐とアプリケーションフロー
├── config.rs      # 設定ファイルのパス解決、読み書き、検証
├── init.rs        # qd init の対話フロー
├── provider.rs    # Provider trait と ProviderFactory
├── openai.rs      # OpenAI API 実装
├── claude.rs      # Claude API 実装
├── gemini.rs      # Gemini API 実装
└── prompt.rs      # 単語・イディオム・文章向けプロンプト生成
tests/
└── app.rs         # init と CLI フローの統合テスト
docs/
└── qd-init-module-design.md
```

## 設定ファイル設計

設定ファイルは XDG Base Directory に従い、`$XDG_CONFIG_HOME/qd/config.json`、未設定時は `~/.config/qd/config.json` に保存する。

```json
{
  "provider": "openai",
  "api_key": "sk-...",
  "model": "gpt-4o-mini",
  "target_language": "Japanese"
}
```

`config.rs` の主要型:

```rust
pub enum ProviderKind {
    Openai,
    Claude,
    Gemini,
}

pub struct Config {
    pub provider: ProviderKind,
    pub api_key: String,
    pub model: String,
    pub target_language: String,
}

pub struct AppPaths {
    pub config_path: PathBuf,
}
```

`Config::load_from_path` は存在しない場合に `Run \`qd init\` to create it.` を含むエラーを返す。`Config::write_to_path` は親ディレクトリを作成し、pretty JSON と末尾改行を保存する。`validate` では `api_key`、`model`、`target_language` の空文字を拒否する。

## `init.rs` の責務

`qql/src/init.rs` と同じく、対話 UI とモデル取得を trait で分離する。

```rust
pub enum ModelSelection {
    Preset(String),
    Custom,
}

pub enum LanguageSelection {
    Preset(String),
    Custom,
}

pub trait InitUi {
    fn confirm_overwrite(&mut self, path: &Path) -> Result<bool>;
    fn select_provider(&mut self, available: &[ProviderKind]) -> Result<ProviderKind>;
    fn input_api_key(&mut self, provider: ProviderKind) -> Result<String>;
    fn select_model(
        &mut self,
        provider: ProviderKind,
        available: &[String],
    ) -> Result<ModelSelection>;
    fn input_custom_model(&mut self, provider: ProviderKind) -> Result<String>;
    fn select_target_language(&mut self, available: &[String]) -> Result<LanguageSelection>;
    fn input_custom_target_language(&mut self) -> Result<String>;
}

pub trait ModelCatalog {
    fn list_models(&self, provider: ProviderKind, api_key: &str) -> Result<Vec<String>>;
}
```

`DialoguerInitUi` は `dialoguer::Select` と `dialoguer::Input` を使う。API key は通常入力ではなく `Password` の利用も検討する。表示上は隠したほうが安全だが、貼り付け確認のしやすさを優先する場合は `Input<String>` にする。

翻訳先言語は固定 enum ではなく `String` として保存する。LLM への指示では `"Japanese"`、`"English"`、`"Korean"` のような自然言語名をそのまま使うため、将来の言語追加や `"Brazilian Portuguese"` のような地域差にも対応しやすい。

## `qd init` のフロー

```text
run_init(config_path, ui, catalog)
  ├─ config_path が存在する
  │   └─ confirm_overwrite が false なら "init aborted"
  ├─ select_provider(OpenAI, Claude, Gemini)
  ├─ input_api_key(provider)
  │   └─ trim 後に空ならエラー
  ├─ catalog.list_models(provider, api_key)
  │   ├─ 成功かつ非空: 取得結果を表示
  │   └─ 失敗または空: ProviderKind::init_models() にフォールバック
  ├─ select_model(provider, models + "Custom model")
  ├─ Custom の場合 input_custom_model(provider)
  │   └─ trim 後に空ならエラー
  ├─ select_target_language(default languages + "Custom language")
  ├─ Custom の場合 input_custom_target_language()
  │   └─ trim 後に空ならエラー
  ├─ Config { provider, api_key, model, target_language } を生成
  └─ Config::write_to_path(config_path, config)
```

モデル一覧取得の失敗は初期化自体を失敗させない。README の通り、内蔵候補一覧にフォールバックする。失敗理由は必要なら `stderr` に警告として出すが、テスト容易性を優先する場合は `ModelCatalog` 側ではなく `run_init` の戻り値やログ注入で扱う。

翻訳先言語の初期候補は `Japanese` をデフォルトにし、`English`、`Korean`、`Simplified Chinese`、`Traditional Chinese`、`Spanish`、`French`、`German` を含める。候補外の言語や表記を使いたい場合は `Custom language` を選んで自由入力する。

## Provider とモデル一覧

`ProviderKind` に以下のメソッドを置く。

```rust
impl ProviderKind {
    pub fn all() -> &'static [ProviderKind];
    pub fn as_str(self) -> &'static str;
    pub fn display_name(self) -> &'static str;
    pub fn default_model(self) -> &'static str;
    pub fn init_models(self) -> &'static [&'static str];
}
```

翻訳先言語の候補は provider に依存しないため、`init.rs` か `config.rs` に以下のような関数として置く。

```rust
pub fn default_target_languages() -> &'static [&'static str] {
    &[
        "Japanese",
        "English",
        "Korean",
        "Simplified Chinese",
        "Traditional Chinese",
        "Spanish",
        "French",
        "German",
    ]
}
```

`RealModelCatalog` は `qql` と同じ API を使う。

- OpenAI: `GET https://api.openai.com/v1/models`
- Claude: `GET https://api.anthropic.com/v1/models`
- Gemini: `GET https://generativelanguage.googleapis.com/v1beta/models?key=...`

OpenAI はテキスト生成に向かない image/audio/realtime/search 系モデルを除外する。Gemini は `supportedGenerationMethods` に `generateContent` を含むモデルだけを候補にする。

## CLI とアプリケーション接続

`cli.rs`:

```rust
#[derive(Parser)]
#[command(name = "qd", args_conflicts_with_subcommands = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
    pub query: Vec<String>,
}

#[derive(Subcommand, Clone, PartialEq, Eq)]
pub enum Command {
    Init,
}
```

`app.rs` は `Command::Init` の場合だけ `run_init` を呼ぶ。それ以外は `Config::load_from_path` で設定を読み、`prompt.rs` で辞書用プロンプトを組み立て、選択済み provider に問い合わせる。

`prompt.rs` は `Config::target_language` を受け取り、文章入力時の翻訳先だけでなく、単語・イディオム入力時の意味、用例、類語の説明言語にも使う。例えば `target_language = "Japanese"` の場合、英単語の説明や文章の翻訳は日本語で返すよう provider に指示する。

```text
main.rs
  └─ Cli::parse()
      └─ app::run(cli, paths, deps)
          ├─ init: init::run_init(...)
          └─ query: config -> prompt -> provider -> stdout
```

## 依存クレート候補

`qql` と同じ軽量構成を基本にする。

```toml
anyhow = "1"
clap = { version = "4.5", features = ["derive"] }
dialoguer = "0.11"
dirs = "6"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
ureq = { version = "2.12", features = ["json"] }
```

非同期ランタイムは初期段階では不要。provider は 1 つだけ使うため、`tokio` や並列実行設計は後回しにする。

## テスト方針

`qql/tests/app.rs` の mock 方針を踏襲する。

- `MockInitUi` で provider、API key、model selection、custom model、overwrite confirmation を固定する。
- `MockInitUi` で target language selection と custom target language も固定する。
- `MockModelCatalog` でモデル取得成功、失敗、空配列を再現する。
- `tempfile` で設定ファイルの読み書きを実ファイルとして検証する。

主要テストケース:

- `init_creates_config_for_selected_provider`
- `init_overwrites_existing_config_when_confirmed`
- `init_aborts_when_overwrite_is_rejected`
- `init_accepts_custom_model_selection`
- `init_persists_selected_target_language`
- `init_accepts_custom_target_language`
- `init_falls_back_to_static_models_when_fetch_fails`
- `init_rejects_empty_api_key`
- `init_rejects_empty_custom_model`
- `init_rejects_empty_custom_target_language`
- `missing_config_suggests_running_init`

## 実装順序

1. `Cargo.toml` に依存クレートを追加する。
2. `config.rs` と `ProviderKind` を実装し、`target_language` を含む設定の読み書きテストを追加する。
3. `init.rs` に `InitUi`、`ModelCatalog`、`run_init` を実装する。
4. `cli.rs` と `app.rs` を追加し、`qd init` を接続する。
5. `RealModelCatalog` の provider 別モデル取得を追加する。
6. `prompt.rs` と provider 実装を接続し、`target_language` を反映した通常の `qd <query>` フローを作る。
