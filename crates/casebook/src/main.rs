use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use casebook::CasebookError;
use casebook::VideosFile;
use casebook::listing::Status;
use casebook::listing::YtDlp;
use clap::Parser;
use clap::Subcommand;

#[derive(Parser)]
#[command(
    name = "casebook",
    version,
    about = "Track YouTube Shorts against casebook tests"
)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    List {
        handle: String,
        #[arg(long, default_value_t = 30)]
        limit: usize,
    },
}

fn main() -> ExitCode {
    let Args { command } = Args::parse();
    let result = (|| -> Result<(), CasebookError> {
        match command {
            Commands::List { handle, limit } => {
                let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
                let text = std::fs::read_to_string(manifest_dir.join("videos.toml"))?;
                let videos = VideosFile::try_from(text.as_str())?;
                let tests_dir = manifest_dir.join("../rule-engine/tests/casebook");
                for short in YtDlp::list(&handle, limit)? {
                    let status = videos.status_for(&short, &tests_dir)?;
                    let label = if short.title.is_empty() {
                        short.url.as_str()
                    } else {
                        short.title.as_str()
                    };
                    let reason_note = match &status {
                        Status::Discarded {
                            reason: Some(reason),
                        } => format!(" ({reason})"),
                        _ => String::new(),
                    };
                    println!("{status:<13}  {}  {}{}", short.url, label, reason_note);
                }
                Ok(())
            }
        }
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("casebook: {error}");
            let mut cause = error.source();
            while let Some(next) = cause {
                eprintln!("  caused by: {next}");
                cause = next.source();
            }
            ExitCode::FAILURE
        }
    }
}
