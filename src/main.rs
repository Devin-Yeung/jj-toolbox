use clap::{Parser, Subcommand};
use jj_toolbox::jj::revset::Revset;
use jj_toolbox::tools::rg_range::{self, SearchOutcome};
use std::process::ExitCode;

/// Personal jj tools behind one entry point.
#[derive(Parser)]
#[command(
    name = "jj-toolbox",
    bin_name = "jj toolbox",
    infer_subcommands = true,
    subcommand_required = true,
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    tool: Tool,
}

#[derive(Subcommand)]
enum Tool {
    /// Search added lines in the net diff for REVSET
    RgRange {
        /// Revisions ending at @, e.g. main..@
        revset: Revset,
        /// Arguments passed to rg, pattern included
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        rg_args: Vec<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.tool {
        Tool::RgRange { revset, rg_args } => rg_range::run(&revset, &rg_args),
    };
    match result {
        Ok(SearchOutcome::Matched) => ExitCode::SUCCESS,
        Ok(SearchOutcome::NoMatch) => ExitCode::from(1),
        Err(message) => {
            eprintln!("jj toolbox: {message:#}");
            ExitCode::from(2)
        }
    }
}
