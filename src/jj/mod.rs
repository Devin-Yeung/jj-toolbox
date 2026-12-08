//! Helpers for driving the jj CLI from a tool.
//!
//! Tools shell out to `jj` rather than linking jj-lib. The CLI evaluates
//! revsets with the user's configuration and snapshots the working copy on
//! every call, so the results here match what a person sees at the terminal.
//! Only resolved commit ids cross back into our types.

pub mod diff;
mod error;
pub mod revision;
pub mod revset;

pub use error::Error;

use self::diff::AddedLines;
use self::revision::{Revision, RevisionSet};
use self::revset::Revset;
use std::process::Command;

/// Run `jj` with pager and colour disabled, returning raw stdout.
///
/// On failure the error is jj's stderr. Warnings on a successful run stay on
/// stderr and are dropped, because jj uses them for non-fatal notices.
pub fn output(args: &[&str]) -> Result<Vec<u8>, Error> {
    let output = Command::new("jj")
        .args(["--no-pager", "--color=never"])
        .args(args)
        .output()?;
    if !output.status.success() {
        return Err(Error::CommandFailed {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(output.stdout)
}

/// Like [`output`], decoded as UTF-8 with lossy replacement.
pub fn text(args: &[&str]) -> Result<String, Error> {
    Ok(String::from_utf8_lossy(&output(args)?).into_owned())
}

/// Every commit `revset` resolves to, in jj's order.
pub fn revisions(revset: &Revset) -> Result<RevisionSet, Error> {
    let revisions = log_ids(revset.as_str())?;
    RevisionSet::new(revisions).ok_or_else(|| Error::NoRevisions {
        revset: revset.to_string(),
    })
}

/// The one commit that `revset` ends at. A revset with several heads has no
/// single tip to read file contents from, so it is an error.
pub fn single_head(revset: &Revset) -> Result<Revision, Error> {
    let heads = log_ids(&format!("heads(({revset}))"))?;
    match heads.as_slice() {
        [only] => Ok(only.clone()),
        [] => Err(Error::NoRevisions {
            revset: revset.to_string(),
        }),
        many => Err(Error::MultipleHeads {
            revset: revset.to_string(),
            count: many.len(),
        }),
    }
}

fn log_ids(expr: &str) -> Result<Vec<Revision>, Error> {
    let ids = text(&[
        "log",
        "-r",
        expr,
        "--no-graph",
        "-T",
        "commit_id ++ \"\\n\"",
    ])?;
    ids.lines()
        .map(|line| {
            Revision::new(line).ok_or_else(|| Error::InvalidCommitId {
                id: line.to_owned(),
            })
        })
        .collect()
}

/// Root directory of the current jj workspace.
pub fn workspace_root() -> Result<std::path::PathBuf, Error> {
    let root = text(&["workspace", "root"])?;
    Ok(std::path::PathBuf::from(
        root.trim_end_matches(['\r', '\n']),
    ))
}

/// Every file with added lines in the net diff of `revisions`.
pub fn added_lines(revisions: &RevisionSet) -> Result<AddedLines, Error> {
    let raw = output(&[
        "diff",
        "-r",
        &revisions.as_union_expr(),
        "--git",
        "--context",
        "0",
    ])?;
    AddedLines::from_git_diff(&raw)
}
