//! Executable entrypoint for the PlokPlok screensaver runtime and Windows `.scr` contract.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use plokplok_core::app_identity;
use plokplok_screensaver::{
    CliAction, CliRunOptions, DismissalConfig, LinuxIdleBackend, LinuxSnippetTarget,
    ScreensaverOptions, generate_autostart_desktop_entry, generate_desktop_entry,
    generate_hypridle_snippet, generate_swayidle_command, generate_xscreensaver_entry, help_text,
    launch_configuration_ui, parse_cli_args_with_program, resolve_run_config, run_embedded_preview,
    run_screensaver,
};

fn main() -> ExitCode {
    let mut raw_args = std::env::args();
    let program_name = raw_args.next();
    let args: Vec<String> = raw_args.collect();

    let action = match parse_cli_args_with_program(program_name.as_deref(), &args) {
        Ok(action) => action,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };

    match action {
        CliAction::ShowHelp => {
            println!("{}", help_text());
            ExitCode::SUCCESS
        }
        CliAction::ShowVersion => {
            println!("{}", app_identity());
            ExitCode::SUCCESS
        }
        CliAction::PrintLinuxSnippet {
            target,
            timeout_secs,
        } => {
            let saver_exec = "plokplok-screensaver";
            let snippet = match target {
                LinuxSnippetTarget::Desktop => generate_desktop_entry("plokplok"),
                LinuxSnippetTarget::Autostart => generate_autostart_desktop_entry(
                    saver_exec,
                    timeout_secs,
                    LinuxIdleBackend::Swayidle,
                ),
                LinuxSnippetTarget::XScreensaver => generate_xscreensaver_entry(saver_exec),
                LinuxSnippetTarget::Swayidle => {
                    format!("{}\n", generate_swayidle_command(saver_exec, timeout_secs))
                }
                LinuxSnippetTarget::Hypridle => generate_hypridle_snippet(saver_exec, timeout_secs),
            };
            print!("{snippet}");
            ExitCode::SUCCESS
        }
        CliAction::Configure { parent_hwnd } => match launch_configuration_ui(parent_hwnd) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        CliAction::EmbedPreview { parent_hwnd } => {
            let config = resolve_run_config(&CliRunOptions::default());
            match run_embedded_preview(parent_hwnd, config) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        CliAction::Run(cli_opts) => {
            let config = resolve_run_config(&cli_opts);
            let options = ScreensaverOptions {
                config,
                mode: cli_opts.mode,
                dismissal: DismissalConfig::default(),
                max_duration: None,
            };

            match run_screensaver(options) {
                Ok(_) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}
