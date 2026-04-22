use anyhow::Result;
use clap::Parser;
use qd::app::{AppDeps, DialoguerInteractiveSession, run};
use qd::cli::Cli;
use qd::config::AppPaths;
use qd::init::{DialoguerInitUi, RealModelCatalog};
use qd::provider::RealProviderFactory;
use qd::renderer::GlowRenderer;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = AppPaths::discover()?;
    let mut init_ui = DialoguerInitUi;
    let model_catalog = RealModelCatalog;
    let factory = RealProviderFactory;
    let renderer = GlowRenderer;
    let mut interactive = DialoguerInteractiveSession;
    let output = run(
        cli,
        &paths,
        AppDeps {
            init_ui: &mut init_ui,
            model_catalog: &model_catalog,
            factory: &factory,
            renderer: &renderer,
            interactive: &mut interactive,
        },
    )?;
    if !output.is_empty() {
        println!("{output}");
    }
    Ok(())
}
