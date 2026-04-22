use std::io::{ErrorKind, Write};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, anyhow};

pub trait AnswerRenderer {
    fn render(&self, markdown: &str) -> Result<String>;
}

pub struct GlowRenderer;

impl Default for GlowRenderer {
    fn default() -> Self {
        Self
    }
}

impl AnswerRenderer for GlowRenderer {
    fn render(&self, markdown: &str) -> Result<String> {
        render_with_glow(markdown)
    }
}

fn render_with_glow(markdown: &str) -> Result<String> {
    let mut child = match Command::new("glow")
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(markdown.to_owned()),
        Err(error) => return Err(error).context("failed to start glow"),
    };

    {
        let stdin = child.stdin.as_mut().context("failed to open glow stdin")?;
        stdin
            .write_all(markdown.as_bytes())
            .context("failed to write answer to glow")?;
    }

    let status = child.wait().context("failed to wait for glow")?;
    if !status.success() {
        return Err(anyhow!("glow failed with status {status}"));
    }

    Ok(String::new())
}
