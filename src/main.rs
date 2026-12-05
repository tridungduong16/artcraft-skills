mod openai;

use clap::{Parser, Subcommand};
use std::{env, ffi::OsString, io, path::PathBuf, process::Command, process::ExitCode};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Run the installed LightCraft CLI with its native arguments.
    #[command(disable_help_flag = true)]
    Lightcraft {
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        arguments: Vec<OsString>,
    },
    /// Get a structured editing proposal from one or two image previews.
    Suggest(openai::Suggest),
    /// Generate one reference image from a preview and a written brief.
    Reference(openai::Reference),
}

fn main() -> ExitCode {
    let action = Cli::parse().command;
    let result = match action {
        Some(Action::Lightcraft { arguments }) => lightcraft(&arguments),
        Some(Action::Suggest(args)) => openai::suggest(args).map(|()| ExitCode::SUCCESS),
        Some(Action::Reference(args)) => openai::reference(args).map(|()| ExitCode::SUCCESS),
        None => {
            use clap::CommandFactory;
            Cli::command().print_help().map_err(Into::into).map(|()| {
                println!();
                ExitCode::SUCCESS
            })
        }
    };

    result.unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::FAILURE
    })
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn lightcraft(arguments: &[OsString]) -> Result<ExitCode> {
    let executable = env::var_os("LIGHTCRAFT_CLI");
    let run = |program: &std::ffi::OsStr| {
        Command::new(program)
            .args(arguments)
            .env_remove("OPENAI_API_KEY")
            .status()
    };

    let status = if let Some(executable) = executable {
        run(&executable)
    } else {
        match run("lightcraft-cli".as_ref()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let local = env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".local/bin/lightcraft-cli"))
                    .filter(|path| path.is_file());
                match local {
                    Some(path) => run(path.as_os_str()),
                    None => {
                        return Err(
                            "LightCraft CLI not found. Add it to PATH or set LIGHTCRAFT_CLI."
                                .into(),
                        );
                    }
                }
            }
            result => result,
        }
    }?;

    let code = status.code().and_then(|code| u8::try_from(code).ok());
    Ok(code.map_or(ExitCode::FAILURE, ExitCode::from))
}
