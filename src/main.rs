//! pekpinne: draw on your screen while you are sharing it.

#[cfg(not(target_os = "linux"))]
compile_error!("Pekpinne runs on Linux with Wayland only. See README.markdown.");

mod assets;
mod config;
mod history;
mod install;
mod ipc;
mod overlay;
mod shape;
mod text_edit;
mod theme;

use clap::{Parser, Subcommand};
use gpui::App;
use gpui_platform::application;

/// Draw on your screen while you are sharing it.
///
/// Without a command, opens a small toolbox on top of the desktop, or brings
/// the running one into drawing mode. Draw arrows, shapes, freehand lines and
/// text over any application, then let the mouse through again while the
/// drawings stay. Press ? in the overlay for the shortcuts.
///
/// The commands control the running instance. Bind `pekpinne toggle` to a
/// key in your desktop's keyboard settings to start and stop drawing from
/// anywhere.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<CliCommand>,
}

#[derive(Subcommand)]
enum CliCommand {
    /// Switch between drawing and letting the mouse through. Starts the app
    /// if it is not running
    Toggle,
    /// Start drawing
    Draw,
    /// Let the mouse through to the applications underneath
    Pass,
    /// Remove every figure
    Clear,
    /// Close the running instance
    Quit,
    /// Copy this file to ~/.local/bin and add Pekpinne to the app launcher
    Install,
    /// Remove what `install` added. Your settings are kept
    Uninstall,
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(CliCommand::Install) => Some(install::install()),
        Some(CliCommand::Uninstall) => Some(install::uninstall()),
        _ => None,
    };
    if let Some(result) = result {
        match result {
            Ok(lines) => lines.iter().for_each(|line| println!("{line}")),
            Err(error) => {
                eprintln!("pekpinne: {error}");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(command) = cli.command {
        let command = match command {
            CliCommand::Install | CliCommand::Uninstall => unreachable!("handled above"),
            CliCommand::Toggle => ipc::Command::Toggle,
            CliCommand::Draw => ipc::Command::Draw,
            CliCommand::Pass => ipc::Command::Pass,
            CliCommand::Clear => ipc::Command::Clear,
            CliCommand::Quit => ipc::Command::Quit,
        };
        if ipc::send(command).is_ok() {
            return;
        }
        // `toggle` starts the app when it is not running, so that one key
        // binding is enough.
        if command != ipc::Command::Toggle {
            eprintln!("pekpinne is not running. Start it with `pekpinne`.");
            std::process::exit(1);
        }
    } else if ipc::send(ipc::Command::Draw).is_ok() {
        // Launching it again while it runs just brings it into drawing mode.
        return;
    }
    let commands = match ipc::listen() {
        Ok(commands) => commands,
        Err(error) => {
            eprintln!("pekpinne: commands such as `toggle` will not work: {error}");
            async_channel::unbounded().1
        }
    };

    application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            cx.on_app_quit(|_| async { ipc::cleanup() }).detach();
            overlay::open(commands, cx);
        });
}
