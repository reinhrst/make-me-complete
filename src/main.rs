use clap::{Parser, Subcommand};
use std::process;
use zsh_tab_completer::*;

mod cli;
use cli::{
    complete::{CompleteArgs, handle_complete},
    navigate::{NavigateArgs, handle_navigate},
    undo::{UndoArgs, handle_undo},
};

#[derive(Parser)]
#[command(name = "zsh-tab-completer")]
#[command(about = "Intelligent tab completion for ZSH")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate completion suggestions
    Complete(CompleteArgs),
    /// Navigate through completion options
    Navigate(NavigateArgs),
    /// Undo last completion action
    Undo(UndoArgs),
}

fn main() {
    let cli = Cli::parse();

    let result: Result<(), Box<dyn std::error::Error>> = match cli.command {
        Commands::Complete(args) => {
            handle_complete(args).map_err(|e| e.into())
        }
        Commands::Navigate(args) => {
            handle_navigate(args).map_err(|e| e.into())
        }
        Commands::Undo(args) => {
            handle_undo(args).map_err(|e| e.into())
        }
    };

    if let Err(error) = result {
        eprintln!("Error: {}", error);
        process::exit(1);
    }
}

