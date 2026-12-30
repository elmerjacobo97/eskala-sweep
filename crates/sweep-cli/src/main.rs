//! Entry point: parse the arguments and hand over to the command.

mod cli;
mod commands;
mod confirm;
mod picker;
mod render;
mod skill;
mod tui;

use anyhow::{Context, Result, bail};
use clap::{CommandFactory, Parser};
use cli::{Cli, Command, UiArgs};
use commands::*;
use std::io::IsTerminal;

/// Runs before any command that reads the ignore list or the history.
fn adopt_cmac_data() -> Result<()> {
    let adopted = sweep_infra_macos::adopt_cmac_data(&home()?).context("cannot copy your cmac settings to sweep")?;
    for folder in adopted {
        eprintln!("cmac is now sweep: copied your data to {}", folder.display());
    }
    Ok(())
}

fn main() -> Result<()> {
    let command = Cli::parse().command;
    if !matches!(command, Some(Command::Completion { .. } | Command::Skill { .. })) {
        adopt_cmac_data()?;
    }
    let Some(command) = command else {
        if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
            return tui::run_ui(UiArgs::default());
        }
        Cli::command().print_help()?;
        println!();
        return Ok(());
    };
    let interactive = command.apply_args().is_some_and(|a| a.interactive);
    if interactive && !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        bail!("-i needs a terminal");
    }
    match command {
        Command::Ui(args) => tui::run_ui(args)?,
        Command::Scan(args) => run_scan(args)?,
        Command::Stats(args) => run_stats(args)?,
        Command::Status(args) => run_status(args)?,
        Command::Prune(args) => run_prune(args)?,
        Command::Clean(args) => run_clean(args)?,
        Command::Apps(args) => run_apps(args)?,
        Command::Tools(args) => run_tools(args)?,
        Command::Uninstall(args) => run_uninstall(args)?,
        Command::Dupes(args) => run_dupes(args)?,
        Command::Large(args) => run_large(args)?,
        Command::Agents(args) => run_agents(args)?,
        Command::Ignore { action } => run_ignore(action)?,
        Command::Doctor(args) => run_doctor(args)?,
        Command::Installer(args) => run_installer(args)?,
        Command::History(args) => run_history(args)?,
        Command::Undo(args) => run_undo(args)?,
        Command::Skill { action } => run_skill(action)?,
        Command::Completion { shell } => run_completion(shell)?,
    }
    Ok(())
}
