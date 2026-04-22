use std::path::Path;

use anyhow::{Context, Result, anyhow};
use dialoguer::{Input, Password, Select, theme::ColorfulTheme};
use serde::Deserialize;

use crate::config::{Config, ProviderKind, default_target_languages};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelSelection {
    Preset(String),
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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

pub struct DialoguerInitUi;

impl DialoguerInitUi {
    fn theme() -> ColorfulTheme {
        ColorfulTheme::default()
    }
}

impl Default for DialoguerInitUi {
    fn default() -> Self {
        Self
    }
}

impl InitUi for DialoguerInitUi {
    fn confirm_overwrite(&mut self, path: &Path) -> Result<bool> {
        Ok(dialoguer::Confirm::with_theme(&Self::theme())
            .with_prompt(format!(
                "Config file already exists at {}. Overwrite?",
                path.display()
            ))
            .default(false)
            .interact()?)
    }

    fn select_provider(&mut self, available: &[ProviderKind]) -> Result<ProviderKind> {
        let items = available
            .iter()
            .map(|provider| format!("{} ({})", provider.display_name(), provider.as_str()))
            .collect::<Vec<_>>();
        let selected = Select::with_theme(&Self::theme())
            .with_prompt("Select provider")
            .items(&items)
            .default(0)
            .interact()?;

        Ok(available[selected])
    }

    fn input_api_key(&mut self, provider: ProviderKind) -> Result<String> {
        Ok(Password::with_theme(&Self::theme())
            .with_prompt(format!("Paste API key for {}", provider.display_name()))
            .interact()?)
    }

    fn select_model(
        &mut self,
        provider: ProviderKind,
        available: &[String],
    ) -> Result<ModelSelection> {
        let mut items = available.to_vec();
        items.push("Custom model".to_owned());

        let selected = Select::with_theme(&Self::theme())
            .with_prompt(format!("Select model for {}", provider.display_name()))
            .items(&items)
            .default(0)
            .interact()?;

        if selected == available.len() {
            Ok(ModelSelection::Custom)
        } else {
            Ok(ModelSelection::Preset(available[selected].clone()))
        }
    }

    fn input_custom_model(&mut self, provider: ProviderKind) -> Result<String> {
        Ok(Input::<String>::with_theme(&Self::theme())
            .with_prompt(format!(
                "Enter custom model id for {}",
                provider.display_name()
            ))
            .interact_text()?)
    }

    fn select_target_language(&mut self, available: &[String]) -> Result<LanguageSelection> {
        let mut items = available.to_vec();
        items.push("Custom language".to_owned());

        let selected = Select::with_theme(&Self::theme())
            .with_prompt("Select target language")
            .items(&items)
            .default(0)
            .interact()?;

        if selected == available.len() {
            Ok(LanguageSelection::Custom)
        } else {
            Ok(LanguageSelection::Preset(available[selected].clone()))
        }
    }

    fn input_custom_target_language(&mut self) -> Result<String> {
        Ok(Input::<String>::with_theme(&Self::theme())
            .with_prompt("Enter custom target language")
            .interact_text()?)
    }
}

pub struct RealModelCatalog;

impl ModelCatalog for RealModelCatalog {
    fn list_models(&self, provider: ProviderKind, api_key: &str) -> Result<Vec<String>> {
        match provider {
            ProviderKind::Openai => list_openai_models(api_key),
            ProviderKind::Claude => list_claude_models(api_key),
            ProviderKind::Gemini => list_gemini_models(api_key),
        }
    }
}

pub fn run_init(path: &Path, ui: &mut dyn InitUi, catalog: &dyn ModelCatalog) -> Result<String> {
    if path.exists() && !ui.confirm_overwrite(path)? {
        return Err(anyhow!("init aborted"));
    }

    let config = build_config(ui, catalog)?;
    Config::write_to_path(path, &config)?;
    Ok(format!("Created config file: {}", path.display()))
}

fn build_config(ui: &mut dyn InitUi, catalog: &dyn ModelCatalog) -> Result<Config> {
    let provider = ui.select_provider(ProviderKind::all())?;
    let api_key = ui.input_api_key(provider)?.trim().to_owned();
    if api_key.is_empty() {
        return Err(anyhow!("provider `{}` api_key is empty", provider.as_str()));
    }

    let available_models = resolve_available_models(catalog, provider, &api_key);
    let model = match ui.select_model(provider, &available_models)? {
        ModelSelection::Preset(model) => model,
        ModelSelection::Custom => {
            let model = ui.input_custom_model(provider)?.trim().to_owned();
            if model.is_empty() {
                return Err(anyhow!("provider `{}` model is empty", provider.as_str()));
            }
            model
        }
    };

    let languages = default_target_languages()
        .iter()
        .map(|language| (*language).to_owned())
        .collect::<Vec<_>>();
    let target_language = match ui.select_target_language(&languages)? {
        LanguageSelection::Preset(language) => language,
        LanguageSelection::Custom => {
            let language = ui.input_custom_target_language()?.trim().to_owned();
            if language.is_empty() {
                return Err(anyhow!("target_language is empty"));
            }
            language
        }
    };

    Ok(Config {
        provider,
        api_key,
        model,
        target_language,
    })
}

fn resolve_available_models(
    catalog: &dyn ModelCatalog,
    provider: ProviderKind,
    api_key: &str,
) -> Vec<String> {
    match catalog.list_models(provider, api_key) {
        Ok(models) if !models.is_empty() => models,
        _ => provider
            .init_models()
            .iter()
            .map(|model| (*model).to_owned())
            .collect(),
    }
}

fn list_openai_models(api_key: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Response {
        data: Vec<Model>,
    }

    #[derive(Deserialize)]
    struct Model {
        id: String,
    }

    let response: Response = ureq::get("https://api.openai.com/v1/models")
        .set("Authorization", &format!("Bearer {api_key}"))
        .call()
        .map_err(openai_http_error)?
        .into_json()
        .context("failed to decode OpenAI models response")?;

    let mut models = response
        .data
        .into_iter()
        .map(|model| model.id)
        .filter(|id| is_supported_openai_model(id))
        .collect::<Vec<_>>();
    models.sort();
    models.dedup();
    Ok(models)
}

fn list_claude_models(api_key: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Response {
        data: Vec<Model>,
    }

    #[derive(Deserialize)]
    struct Model {
        id: String,
    }

    let response: Response = ureq::get("https://api.anthropic.com/v1/models")
        .set("x-api-key", api_key)
        .set("anthropic-version", "2023-06-01")
        .call()
        .map_err(claude_http_error)?
        .into_json()
        .context("failed to decode Claude models response")?;

    let mut models = response
        .data
        .into_iter()
        .map(|model| model.id)
        .collect::<Vec<_>>();
    models.sort();
    models.dedup();
    Ok(models)
}

fn list_gemini_models(api_key: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Response {
        models: Vec<Model>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Model {
        name: String,
        supported_generation_methods: Option<Vec<String>>,
    }

    let response: Response = ureq::get("https://generativelanguage.googleapis.com/v1beta/models")
        .query("key", api_key)
        .call()
        .map_err(gemini_http_error)?
        .into_json()
        .context("failed to decode Gemini models response")?;

    let mut models = response
        .models
        .into_iter()
        .filter(|model| {
            model
                .supported_generation_methods
                .as_ref()
                .is_some_and(|methods| methods.iter().any(|method| method == "generateContent"))
        })
        .filter_map(|model| {
            model
                .name
                .strip_prefix("models/")
                .map(|name| name.to_owned())
        })
        .collect::<Vec<_>>();
    models.sort();
    models.dedup();
    Ok(models)
}

fn is_supported_openai_model(id: &str) -> bool {
    let lower = id.to_ascii_lowercase();
    (lower.starts_with("gpt-") || lower.starts_with("chatgpt-"))
        && !lower.contains("image")
        && !lower.contains("audio")
        && !lower.contains("transcribe")
        && !lower.contains("tts")
        && !lower.contains("realtime")
        && !lower.contains("search")
}

fn openai_http_error(error: ureq::Error) -> anyhow::Error {
    match error {
        ureq::Error::Status(code, response) => anyhow!(
            "OpenAI model list request failed with status {}: {}",
            code,
            response
                .into_string()
                .unwrap_or_else(|_| "failed to read response body".to_owned())
        ),
        ureq::Error::Transport(error) => anyhow!("OpenAI model list transport error: {error}"),
    }
}

fn claude_http_error(error: ureq::Error) -> anyhow::Error {
    match error {
        ureq::Error::Status(code, response) => anyhow!(
            "Claude model list request failed with status {}: {}",
            code,
            response
                .into_string()
                .unwrap_or_else(|_| "failed to read response body".to_owned())
        ),
        ureq::Error::Transport(error) => anyhow!("Claude model list transport error: {error}"),
    }
}

fn gemini_http_error(error: ureq::Error) -> anyhow::Error {
    match error {
        ureq::Error::Status(code, response) => anyhow!(
            "Gemini model list request failed with status {}: {}",
            code,
            response
                .into_string()
                .unwrap_or_else(|_| "failed to read response body".to_owned())
        ),
        ureq::Error::Transport(error) => anyhow!("Gemini model list transport error: {error}"),
    }
}
