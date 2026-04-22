use anyhow::{Result, anyhow};
use dialoguer::{Input, theme::ColorfulTheme};

use crate::cli::{Cli, Command};
use crate::config::{AppPaths, Config};
use crate::init::{InitUi, ModelCatalog, run_init};
use crate::prompt::build_prompt;
use crate::provider::ProviderFactory;
use crate::renderer::AnswerRenderer;

pub struct AppDeps<'a> {
    pub init_ui: &'a mut dyn InitUi,
    pub model_catalog: &'a dyn ModelCatalog,
    pub factory: &'a dyn ProviderFactory,
    pub renderer: &'a dyn AnswerRenderer,
    pub interactive: &'a mut dyn InteractiveSession,
}

pub trait InteractiveSession {
    fn read_query(&mut self) -> Result<Option<String>>;
    fn write_answer(&mut self, answer: &str) -> Result<()>;
}

pub struct DialoguerInteractiveSession;

impl Default for DialoguerInteractiveSession {
    fn default() -> Self {
        Self
    }
}

impl InteractiveSession for DialoguerInteractiveSession {
    fn read_query(&mut self) -> Result<Option<String>> {
        let query = Input::<String>::with_theme(&ColorfulTheme::default())
            .with_prompt("qd")
            .allow_empty(true)
            .interact_text()?;
        Ok(Some(query))
    }

    fn write_answer(&mut self, answer: &str) -> Result<()> {
        println!("{answer}");
        Ok(())
    }
}

pub fn run(cli: Cli, paths: &AppPaths, deps: AppDeps<'_>) -> Result<String> {
    if cli.command == Some(Command::Init) {
        return run_init(&paths.config_path, deps.init_ui, deps.model_catalog);
    }

    let config = Config::load_from_path(&paths.config_path)?;
    if cli.query.is_empty() {
        run_interactive(&config, deps.factory, deps.renderer, deps.interactive)
    } else {
        ask_once(&config, deps.factory, deps.renderer, &cli.query.join(" "))
    }
}

fn run_interactive(
    config: &Config,
    factory: &dyn ProviderFactory,
    renderer: &dyn AnswerRenderer,
    interactive: &mut dyn InteractiveSession,
) -> Result<String> {
    let mut answered = false;
    while let Some(query) = interactive.read_query()? {
        let query = query.trim();
        if query.is_empty() || query == "exit" || query == "quit" || query == ":q" {
            break;
        }
        let answer = ask_once(config, factory, renderer, query)?;
        if !answer.is_empty() {
            interactive.write_answer(&answer)?;
        }
        answered = true;
    }

    if !answered {
        return Err(anyhow!("query is required"));
    }

    Ok(String::new())
}

fn ask_once(
    config: &Config,
    factory: &dyn ProviderFactory,
    renderer: &dyn AnswerRenderer,
    query: &str,
) -> Result<String> {
    let query = query.trim();
    if query.is_empty() {
        return Err(anyhow!("query is required"));
    }

    let provider_config = config.resolved_provider_config()?;
    let provider = factory.build(config.provider, &provider_config)?;
    let prompt = build_prompt(query, &config.target_language);
    let answer = provider.ask(&prompt)?;
    renderer.render(&answer)
}
