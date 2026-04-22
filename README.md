# qd: quick dictionary

`qd` is an LLM-powered interactive CLI dictionary and translation helper.

Start it once, then look up words, idioms, and sentences from the same terminal session:

- Words and idioms: meaning, pronunciation, examples, synonyms, and usage notes
- Sentences: translation, vocabulary/idioms, and source-sentence syntax analysis

OpenAI, Claude, and Gemini are supported.

Answers are requested as Markdown. If `glow` is installed, `qd` renders answers through non-pager `glow` before printing to standard output. If `glow` is not found, `qd` falls back to plain text output.

## Installation

```sh
cargo build --release
```

Run the generated binary:

```sh
./target/release/qd init
./target/release/qd
```

During development:

```sh
cargo run -- init
cargo run
```

## Configuration

Create the config interactively:

```sh
qd init
```

`qd init` asks for:

- Provider: OpenAI, Claude, or Gemini
- API key
- Model, fetched at runtime using the API key
- Custom model, if the model is not listed
- Target language for translations and explanations
- Overwrite confirmation if a config file already exists

Model fetching falls back to a built-in list when the provider API request fails.

## Config File Location

`qd` follows the XDG Base Directory convention.

If `$XDG_CONFIG_HOME` is set:

```sh
$XDG_CONFIG_HOME/qd/config.json
```

Otherwise:

```sh
~/.config/qd/config.json
```

Example:

```json
{
  "provider": "openai",
  "api_key": "sk-...",
  "model": "gpt-4o-mini",
  "target_language": "Japanese"
}
```

Do not commit this file. It contains your API key.

## Interactive Usage

The main workflow is interactive mode:

```sh
qd
```

Enter a word, idiom, or sentence at the `qd` prompt. Each answer is rendered immediately, then the prompt returns for the next lookup.

```text
qd · underlying
qd · take off
qd · Waits for the associated thread to finish.
```

Exit interactive mode with an empty input, `exit`, `quit`, or `:q`.

## One-Off Usage

For quick shell commands, pass the lookup text as arguments.

Look up a word or idiom:

```sh
qd underlying
qd "take off"
```

Translate and analyze a sentence:

```sh
qd "Waits for the associated thread to finish."
```

## Output Shape

For words and idioms, `qd` asks the model for:

- Meaning
- Pronunciation, when useful
- Examples
- Synonyms
- Short usage notes

For sentences, `qd` asks for output in this order:

1. Translation into the configured target language
2. Vocabulary and idioms from the source sentence
3. Syntax analysis of the source sentence

The syntax analysis targets the original sentence, not the translated sentence.

## Supported Providers

| Provider | Config value |
|---|---|
| OpenAI | `openai` |
| Claude | `claude` |
| Gemini | `gemini` |

## Development

```sh
cargo run -- init
cargo run
cargo run -- underlying
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```
