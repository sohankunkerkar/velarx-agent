// SPDX-License-Identifier: Apache-2.0
//! `velarx-agent run POLICY -- COMMAND...`, `velarx-agent verify RECEIPT`, and
//! `held`, `keep ID[/PART]` and `discard ID[/PART]` for what waits for the user.
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use velarx_agent::{broker, files, push, receipt, run, Res};

#[derive(Parser)]
#[command(
    name = "velarx-agent",
    about = "Run an AI agent in a velarx sandbox, with its secrets and its network rules outside",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a command in a sandbox and write a signed receipt
    Run {
        /// The store of velarx (its --root)
        #[arg(long)]
        root: Option<PathBuf>,
        /// The state of velarx (its --runroot)
        #[arg(long)]
        runroot: Option<PathBuf>,
        /// What the sandbox may do (a TOML file)
        policy: PathBuf,
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Check the signature of a receipt and print what it says
    Verify { receipt: PathBuf },
    /// List the files and the pushes that wait for you, or those of one run (ID) with
    /// the names of all files
    Held { id: Option<String> },
    /// Take the files and send the pushes of a run (ID), or only the files
    /// (ID/files) or one push (ID/N)
    Keep { id: String },
    /// Forget what a run left (ID), or only the files (ID/files) or one push (ID/N)
    Discard { id: String },
    /// The process that holds the secrets (`run` starts it)
    #[command(hide = true)]
    Serve { socket: PathBuf },
}

/// Do with what `name` names, the files first: a push may be of what is in them.
fn each(name: &str, files: fn(&str) -> Res<bool>, pushes: fn(&str) -> Res<()>) -> Res<i32> {
    let (id, part) = match name.split_once('/') {
        Some((id, part)) => (id, Some(part)),
        None => (name, None),
    };
    let had = matches!(part, None | Some("files")) && files(id)?;
    if part == Some("files") && !had {
        return Err(format!("no files of the run {id} wait"));
    }
    if part != Some("files") && (!had || push::waits(id)?) {
        pushes(name)?;
    }
    Ok(0)
}

fn main() {
    let command = Cli::parse().command;
    if matches!(
        command,
        Command::Held { .. } | Command::Keep { .. } | Command::Discard { .. }
    ) {
        if let Err(e) = run::recover() {
            eprintln!("velarx-agent: {e}");
        }
    }
    let done = match command {
        Command::Run {
            root,
            runroot,
            policy,
            command,
        } => run::run(&run::Options {
            policy,
            command,
            root,
            runroot,
        }),
        Command::Verify { receipt } => receipt::verify(&receipt).map(|text| {
            println!("{text}");
            0
        }),
        Command::Held { id } => files::list(id.as_deref()).and_then(|files| {
            let all = files + &push::list(id.as_deref())?;
            print!("{all}");
            match id {
                Some(id) if all.is_empty() => Err(format!("nothing of {id} waits")),
                _ => Ok(0),
            }
        }),
        Command::Keep { id } => push::told_before(&id).and_then(|told| {
            print!("{told}");
            each(&id, files::keep, push::keep)
        }),
        Command::Discard { id } => each(&id, files::discard, push::discard),
        Command::Serve { socket } => broker::serve(&socket).map(|()| 0),
    };
    match done {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("velarx-agent: {e}");
            std::process::exit(125)
        }
    }
}
