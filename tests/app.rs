use std::collections::HashMap;
use std::fs;
use std::sync::Arc;
use std::sync::Mutex;

use anyhow::{Result, anyhow};
use qd::app::{AppDeps, InteractiveSession, run};
use qd::cli::{Cli, Command};
use qd::config::{AppPaths, Config, ProviderKind, ResolvedProviderConfig};
use qd::init::{InitUi, LanguageSelection, ModelCatalog, ModelSelection};
use qd::provider::{Provider, ProviderFactory};
use qd::renderer::AnswerRenderer;
use tempfile::tempdir;

struct MockInitUi {
    overwrite_confirmation: Option<bool>,
    provider: ProviderKind,
    api_keys: HashMap<ProviderKind, String>,
    models: HashMap<ProviderKind, ModelSelection>,
    custom_models: HashMap<ProviderKind, String>,
    language: LanguageSelection,
    custom_language: Option<String>,
    offered_models: HashMap<ProviderKind, Vec<String>>,
    offered_languages: Vec<String>,
}

#[derive(Default)]
struct MockFactory {
    responses: HashMap<ProviderKind, String>,
    build_log: Mutex<Vec<(ProviderKind, ResolvedProviderConfig)>>,
    prompts: Arc<Mutex<Vec<String>>>,
}

impl MockFactory {
    fn with_answer(mut self, provider: ProviderKind, answer: &str) -> Self {
        self.responses.insert(provider, answer.to_owned());
        self
    }

    fn build_log(&self) -> Vec<(ProviderKind, ResolvedProviderConfig)> {
        self.build_log.lock().unwrap().clone()
    }

    fn prompts(&self) -> Vec<String> {
        self.prompts.lock().unwrap().clone()
    }
}

struct MockProvider {
    answer: String,
    prompts: Arc<Mutex<Vec<String>>>,
}

impl Provider for MockProvider {
    fn ask(&self, prompt: &str) -> Result<String> {
        self.prompts.lock().unwrap().push(prompt.to_owned());
        Ok(self.answer.clone())
    }
}

impl ProviderFactory for MockFactory {
    fn build(
        &self,
        provider: ProviderKind,
        config: &ResolvedProviderConfig,
    ) -> Result<Arc<dyn Provider>> {
        self.build_log
            .lock()
            .unwrap()
            .push((provider, config.clone()));
        let answer = self
            .responses
            .get(&provider)
            .cloned()
            .ok_or_else(|| anyhow!("missing mock provider answer"))?;
        Ok(Arc::new(MockProvider {
            answer,
            prompts: Arc::clone(&self.prompts),
        }))
    }
}

#[derive(Default)]
struct MockRenderer {
    inputs: Mutex<Vec<String>>,
}

impl MockRenderer {
    fn inputs(&self) -> Vec<String> {
        self.inputs.lock().unwrap().clone()
    }
}

impl AnswerRenderer for MockRenderer {
    fn render(&self, markdown: &str) -> Result<String> {
        self.inputs.lock().unwrap().push(markdown.to_owned());
        Ok(format!("[rendered]\n{markdown}"))
    }
}

struct NoopInteractiveSession;

impl InteractiveSession for NoopInteractiveSession {
    fn read_query(&mut self) -> Result<Option<String>> {
        unreachable!("interactive session should not be used in this test")
    }

    fn write_answer(&mut self, _answer: &str) -> Result<()> {
        unreachable!("interactive session should not be used in this test")
    }
}

struct StubInteractiveSession {
    queries: Vec<String>,
    answers: Vec<String>,
}

impl StubInteractiveSession {
    fn new(queries: &[&str]) -> Self {
        Self {
            queries: queries
                .iter()
                .rev()
                .map(|query| (*query).to_owned())
                .collect(),
            answers: Vec::new(),
        }
    }
}

impl InteractiveSession for StubInteractiveSession {
    fn read_query(&mut self) -> Result<Option<String>> {
        Ok(self.queries.pop())
    }

    fn write_answer(&mut self, answer: &str) -> Result<()> {
        self.answers.push(answer.to_owned());
        Ok(())
    }
}

impl MockInitUi {
    fn new(provider: ProviderKind) -> Self {
        Self {
            overwrite_confirmation: None,
            provider,
            api_keys: HashMap::new(),
            models: HashMap::new(),
            custom_models: HashMap::new(),
            language: LanguageSelection::Preset("Japanese".to_owned()),
            custom_language: None,
            offered_models: HashMap::new(),
            offered_languages: Vec::new(),
        }
    }

    fn with_overwrite_confirmation(mut self, confirmed: bool) -> Self {
        self.overwrite_confirmation = Some(confirmed);
        self
    }

    fn with_api_key(mut self, provider: ProviderKind, api_key: &str) -> Self {
        self.api_keys.insert(provider, api_key.to_owned());
        self
    }

    fn with_model(mut self, provider: ProviderKind, model: ModelSelection) -> Self {
        self.models.insert(provider, model);
        self
    }

    fn with_custom_model(mut self, provider: ProviderKind, model: &str) -> Self {
        self.custom_models.insert(provider, model.to_owned());
        self
    }

    fn with_language(mut self, language: LanguageSelection) -> Self {
        self.language = language;
        self
    }

    fn with_custom_language(mut self, language: &str) -> Self {
        self.custom_language = Some(language.to_owned());
        self
    }

    fn offered_models(&self, provider: ProviderKind) -> Option<&Vec<String>> {
        self.offered_models.get(&provider)
    }
}

impl InitUi for MockInitUi {
    fn confirm_overwrite(&mut self, _path: &std::path::Path) -> Result<bool> {
        Ok(self.overwrite_confirmation.unwrap_or(false))
    }

    fn select_provider(&mut self, _available: &[ProviderKind]) -> Result<ProviderKind> {
        Ok(self.provider)
    }

    fn input_api_key(&mut self, provider: ProviderKind) -> Result<String> {
        self.api_keys
            .get(&provider)
            .cloned()
            .ok_or_else(|| anyhow!("missing mock api key"))
    }

    fn select_model(
        &mut self,
        provider: ProviderKind,
        available: &[String],
    ) -> Result<ModelSelection> {
        self.offered_models.insert(provider, available.to_vec());
        self.models
            .get(&provider)
            .cloned()
            .ok_or_else(|| anyhow!("missing mock model"))
    }

    fn input_custom_model(&mut self, provider: ProviderKind) -> Result<String> {
        self.custom_models
            .get(&provider)
            .cloned()
            .ok_or_else(|| anyhow!("missing mock custom model"))
    }

    fn select_target_language(&mut self, available: &[String]) -> Result<LanguageSelection> {
        self.offered_languages = available.to_vec();
        Ok(self.language.clone())
    }

    fn input_custom_target_language(&mut self) -> Result<String> {
        self.custom_language
            .clone()
            .ok_or_else(|| anyhow!("missing mock custom language"))
    }
}

#[derive(Default)]
struct MockModelCatalog {
    models: HashMap<ProviderKind, Result<Vec<String>, String>>,
    calls: Mutex<Vec<(ProviderKind, String)>>,
}

impl MockModelCatalog {
    fn with_models(mut self, provider: ProviderKind, models: &[&str]) -> Self {
        self.models.insert(
            provider,
            Ok(models.iter().map(|model| (*model).to_owned()).collect()),
        );
        self
    }

    fn with_error(mut self, provider: ProviderKind, error: &str) -> Self {
        self.models.insert(provider, Err(error.to_owned()));
        self
    }

    fn calls(&self) -> Vec<(ProviderKind, String)> {
        self.calls.lock().unwrap().clone()
    }
}

impl ModelCatalog for MockModelCatalog {
    fn list_models(&self, provider: ProviderKind, api_key: &str) -> Result<Vec<String>> {
        self.calls
            .lock()
            .unwrap()
            .push((provider, api_key.to_owned()));
        match self.models.get(&provider) {
            Some(Ok(models)) => Ok(models.clone()),
            Some(Err(error)) => Err(anyhow!(error.clone())),
            None => Err(anyhow!("missing mock catalog entry")),
        }
    }
}

fn run_init_with(
    dir: &std::path::Path,
    init_ui: &mut dyn InitUi,
    model_catalog: &dyn ModelCatalog,
) -> Result<String> {
    let factory = MockFactory::default();
    let renderer = MockRenderer::default();
    let mut interactive = NoopInteractiveSession;
    let paths = AppPaths::from_base_dir(dir);
    run(
        Cli {
            command: Some(Command::Init),
            query: Vec::new(),
        },
        &paths,
        AppDeps {
            init_ui,
            model_catalog,
            factory: &factory,
            renderer: &renderer,
            interactive: &mut interactive,
        },
    )
}

fn read_config(dir: &std::path::Path) -> Config {
    serde_json::from_str(&fs::read_to_string(dir.join("config.json")).unwrap()).unwrap()
}

fn write_config(dir: &std::path::Path, config: &Config) {
    Config::write_to_path(&dir.join("config.json"), config).unwrap();
}

fn config(provider: ProviderKind, target_language: &str) -> Config {
    Config {
        provider,
        api_key: "test-key".to_owned(),
        model: "test-model".to_owned(),
        target_language: target_language.to_owned(),
    }
}

fn run_query_with(
    dir: &std::path::Path,
    query: &[&str],
    factory: &dyn ProviderFactory,
    renderer: &dyn AnswerRenderer,
    interactive: &mut dyn InteractiveSession,
) -> Result<String> {
    let mut init_ui = MockInitUi::new(ProviderKind::Openai);
    let model_catalog = MockModelCatalog::default();
    let paths = AppPaths::from_base_dir(dir);
    run(
        Cli {
            command: None,
            query: query.iter().map(|part| (*part).to_owned()).collect(),
        },
        &paths,
        AppDeps {
            init_ui: &mut init_ui,
            model_catalog: &model_catalog,
            factory,
            renderer,
            interactive,
        },
    )
}

#[test]
fn init_creates_config_for_selected_provider_with_target_language() {
    let dir = tempdir().unwrap();
    let model_catalog =
        MockModelCatalog::default().with_models(ProviderKind::Claude, &["claude-test-model"]);
    let mut init_ui = MockInitUi::new(ProviderKind::Claude)
        .with_api_key(ProviderKind::Claude, "sk-ant-test")
        .with_model(
            ProviderKind::Claude,
            ModelSelection::Preset("claude-test-model".to_owned()),
        )
        .with_language(LanguageSelection::Preset("Japanese".to_owned()));

    let message = run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap();

    assert!(message.contains("Created config file"));
    let config = read_config(dir.path());
    assert_eq!(config.provider, ProviderKind::Claude);
    assert_eq!(config.api_key, "sk-ant-test");
    assert_eq!(config.model, "claude-test-model");
    assert_eq!(config.target_language, "Japanese");
    assert_eq!(
        init_ui.offered_models(ProviderKind::Claude),
        Some(&vec!["claude-test-model".to_owned()])
    );
    assert!(init_ui.offered_languages.contains(&"Japanese".to_owned()));
    assert_eq!(
        model_catalog.calls(),
        vec![(ProviderKind::Claude, "sk-ant-test".to_owned())]
    );
}

#[test]
fn init_overwrites_existing_config_when_confirmed() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("config.json"),
        r#"{"provider":"openai","api_key":"old","model":"old","target_language":"English"}"#,
    )
    .unwrap();
    let model_catalog =
        MockModelCatalog::default().with_models(ProviderKind::Openai, &["gpt-test"]);
    let mut init_ui = MockInitUi::new(ProviderKind::Openai)
        .with_overwrite_confirmation(true)
        .with_api_key(ProviderKind::Openai, "sk-new")
        .with_model(
            ProviderKind::Openai,
            ModelSelection::Preset("gpt-test".to_owned()),
        )
        .with_language(LanguageSelection::Preset("Korean".to_owned()));

    run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap();

    let config = read_config(dir.path());
    assert_eq!(config.api_key, "sk-new");
    assert_eq!(config.model, "gpt-test");
    assert_eq!(config.target_language, "Korean");
}

#[test]
fn init_aborts_when_overwrite_is_rejected() {
    let dir = tempdir().unwrap();
    let original =
        r#"{"provider":"openai","api_key":"old","model":"old","target_language":"English"}"#;
    fs::write(dir.path().join("config.json"), original).unwrap();
    let model_catalog = MockModelCatalog::default();
    let mut init_ui = MockInitUi::new(ProviderKind::Openai).with_overwrite_confirmation(false);

    let error = run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap_err();

    assert_eq!(error.to_string(), "init aborted");
    assert_eq!(
        fs::read_to_string(dir.path().join("config.json")).unwrap(),
        original
    );
}

#[test]
fn init_accepts_custom_model_and_custom_target_language() {
    let dir = tempdir().unwrap();
    let model_catalog =
        MockModelCatalog::default().with_models(ProviderKind::Openai, &["gpt-test"]);
    let mut init_ui = MockInitUi::new(ProviderKind::Openai)
        .with_api_key(ProviderKind::Openai, "sk-test")
        .with_model(ProviderKind::Openai, ModelSelection::Custom)
        .with_custom_model(ProviderKind::Openai, "gpt-custom")
        .with_language(LanguageSelection::Custom)
        .with_custom_language("Brazilian Portuguese");

    run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap();

    let config = read_config(dir.path());
    assert_eq!(config.model, "gpt-custom");
    assert_eq!(config.target_language, "Brazilian Portuguese");
}

#[test]
fn init_falls_back_to_static_models_when_fetch_fails() {
    let dir = tempdir().unwrap();
    let model_catalog =
        MockModelCatalog::default().with_error(ProviderKind::Gemini, "unauthorized");
    let fallback_model = ProviderKind::Gemini.init_models()[0].to_owned();
    let mut init_ui = MockInitUi::new(ProviderKind::Gemini)
        .with_api_key(ProviderKind::Gemini, "AIza-test")
        .with_model(
            ProviderKind::Gemini,
            ModelSelection::Preset(fallback_model.clone()),
        )
        .with_language(LanguageSelection::Preset("English".to_owned()));

    run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap();

    assert_eq!(
        init_ui.offered_models(ProviderKind::Gemini),
        Some(
            &ProviderKind::Gemini
                .init_models()
                .iter()
                .map(|model| (*model).to_owned())
                .collect::<Vec<_>>()
        )
    );
    assert_eq!(read_config(dir.path()).model, fallback_model);
}

#[test]
fn init_rejects_empty_api_key() {
    let dir = tempdir().unwrap();
    let model_catalog = MockModelCatalog::default();
    let mut init_ui =
        MockInitUi::new(ProviderKind::Openai).with_api_key(ProviderKind::Openai, "  ");

    let error = run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap_err();

    assert!(error.to_string().contains("api_key is empty"));
}

#[test]
fn init_rejects_empty_custom_target_language() {
    let dir = tempdir().unwrap();
    let model_catalog =
        MockModelCatalog::default().with_models(ProviderKind::Openai, &["gpt-test"]);
    let mut init_ui = MockInitUi::new(ProviderKind::Openai)
        .with_api_key(ProviderKind::Openai, "sk-test")
        .with_model(
            ProviderKind::Openai,
            ModelSelection::Preset("gpt-test".to_owned()),
        )
        .with_language(LanguageSelection::Custom)
        .with_custom_language(" ");

    let error = run_init_with(dir.path(), &mut init_ui, &model_catalog).unwrap_err();

    assert!(error.to_string().contains("target_language is empty"));
}

#[test]
fn query_uses_configured_provider_and_dictionary_prompt() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), &config(ProviderKind::Claude, "Japanese"));
    let factory = MockFactory::default().with_answer(ProviderKind::Claude, "辞書結果");
    let renderer = MockRenderer::default();
    let mut interactive = NoopInteractiveSession;

    let output = run_query_with(
        dir.path(),
        &["take", "off"],
        &factory,
        &renderer,
        &mut interactive,
    )
    .unwrap();

    assert_eq!(output, "[rendered]\n辞書結果");
    assert_eq!(renderer.inputs(), vec!["辞書結果"]);
    assert_eq!(
        factory.build_log(),
        vec![(
            ProviderKind::Claude,
            ResolvedProviderConfig {
                api_key: "test-key".to_owned(),
                model: "test-model".to_owned(),
            }
        )]
    );
    let prompts = factory.prompts();
    assert_eq!(prompts.len(), 1);
    assert!(prompts[0].contains("take off"));
    assert!(prompts[0].contains("Japanese"));
    assert!(prompts[0].contains("meaning"));
    assert!(prompts[0].contains("examples"));
    assert!(prompts[0].contains("synonyms"));
}

#[test]
fn sentence_query_prompt_requests_translation_and_syntax() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), &config(ProviderKind::Gemini, "Korean"));
    let factory = MockFactory::default().with_answer(ProviderKind::Gemini, "번역 결과");
    let renderer = MockRenderer::default();
    let mut interactive = NoopInteractiveSession;

    let output = run_query_with(
        dir.path(),
        &["I", "am", "going", "to", "school."],
        &factory,
        &renderer,
        &mut interactive,
    )
    .unwrap();

    assert_eq!(output, "[rendered]\n번역 결과");
    assert_eq!(renderer.inputs(), vec!["번역 결과"]);
    let prompts = factory.prompts();
    assert_eq!(prompts.len(), 1);
    assert!(prompts[0].contains("I am going to school."));
    assert!(prompts[0].contains("Korean"));
    assert!(prompts[0].contains("source sentence"));
    assert!(prompts[0].contains("not the translated sentence"));
    let translation = prompts[0].find("translation into Korean").unwrap();
    let vocabulary = prompts[0]
        .find("vocabulary and idioms from the source sentence")
        .unwrap();
    let syntax = prompts[0].find("source sentence syntax analysis").unwrap();
    assert!(translation < vocabulary);
    assert!(vocabulary < syntax);
}

#[test]
fn interactive_mode_reads_queries_until_empty_input() {
    let dir = tempdir().unwrap();
    write_config(dir.path(), &config(ProviderKind::Openai, "English"));
    let factory = MockFactory::default().with_answer(ProviderKind::Openai, "answer");
    let renderer = MockRenderer::default();
    let mut interactive = StubInteractiveSession::new(&["hello", "I like Rust.", ""]);

    let output = run_query_with(dir.path(), &[], &factory, &renderer, &mut interactive).unwrap();

    assert_eq!(output, "");
    assert_eq!(
        interactive.answers,
        vec!["[rendered]\nanswer", "[rendered]\nanswer"]
    );
    assert_eq!(renderer.inputs(), vec!["answer", "answer"]);
    let prompts = factory.prompts();
    assert_eq!(prompts.len(), 2);
    assert!(prompts[0].contains("hello"));
    assert!(prompts[1].contains("I like Rust."));
}

#[test]
fn missing_config_suggests_running_init() {
    let dir = tempdir().unwrap();
    let factory = MockFactory::default();
    let renderer = MockRenderer::default();
    let mut interactive = NoopInteractiveSession;

    let error = run_query_with(
        dir.path(),
        &["hello"],
        &factory,
        &renderer,
        &mut interactive,
    )
    .unwrap_err();

    assert!(error.to_string().contains("Run `qd init` to create it."));
}
