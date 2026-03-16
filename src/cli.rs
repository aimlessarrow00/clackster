use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    Ps,
    Start { name: String },
    Stop { name: String },
}

#[derive(Parser, Debug)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
    #[arg(short, long, default_value = "docker-compose.yml")]
    pub file: String,
}
