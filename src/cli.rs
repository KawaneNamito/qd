use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "qd", args_conflicts_with_subcommands = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    pub query: Vec<String>,
}

#[derive(Debug, Clone, Subcommand, PartialEq, Eq)]
pub enum Command {
    Init,
}
