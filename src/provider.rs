use std::sync::Arc;

use anyhow::Result;

use crate::claude::ClaudeProvider;
use crate::config::{ProviderKind, ResolvedProviderConfig};
use crate::gemini::GeminiProvider;
use crate::openai::OpenAiProvider;

pub trait Provider: Send + Sync {
    fn ask(&self, prompt: &str) -> Result<String>;
}

pub trait ProviderFactory {
    fn build(
        &self,
        provider: ProviderKind,
        config: &ResolvedProviderConfig,
    ) -> Result<Arc<dyn Provider>>;
}

pub struct RealProviderFactory;

impl ProviderFactory for RealProviderFactory {
    fn build(
        &self,
        provider: ProviderKind,
        config: &ResolvedProviderConfig,
    ) -> Result<Arc<dyn Provider>> {
        let provider: Arc<dyn Provider> = match provider {
            ProviderKind::Openai => Arc::new(OpenAiProvider::new(config.clone())),
            ProviderKind::Claude => Arc::new(ClaudeProvider::new(config.clone())),
            ProviderKind::Gemini => Arc::new(GeminiProvider::new(config.clone())),
        };
        Ok(provider)
    }
}
