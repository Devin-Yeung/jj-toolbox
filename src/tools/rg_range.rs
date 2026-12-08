use crate::jj::{self, diff::AddedLines, revset::Revset};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use std::process::Command;

const BAT_CONTEXT_LINES: u64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOutcome {
    Matched,
    NoMatch,
}

#[derive(Deserialize)]
struct RgEvent {
    #[serde(rename = "type")]
    kind: String,
    data: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct RgMatch {
    path: RgText,
    lines: RgText,
    line_number: Option<u64>,
}

#[derive(Deserialize)]
struct RgText {
    text: Option<String>,
}

struct Match {
    path: String,
    line_no: u64,
    text: String,
}

pub fn run(revset: &Revset, rg_args: &[String]) -> Result<SearchOutcome> {
    let revisions = jj::revisions(revset)?;
    ensure_head_at_working_copy(revset)?;

    let added = jj::added_lines(&revisions)?;
    if added.is_empty() {
        return Ok(SearchOutcome::NoMatch);
    }

    let workspace_root = jj::workspace_root()?;
    let mut cmd = Command::new("rg");
    cmd.current_dir(&workspace_root).arg("--json").args(rg_args);
    if !rg_args.iter().any(|arg| arg == "--") {
        cmd.arg("--");
    }
    cmd.args(added.paths());

    let output = cmd.output().context("failed to run rg")?;
    io::stderr().write_all(&output.stderr)?;

    match output.status.code() {
        Some(0) => {}
        Some(1) => return Ok(SearchOutcome::NoMatch),
        Some(code) => bail!("rg exited with status {code}"),
        None => bail!("rg terminated without an exit code"),
    }

    let matches = collect_matches(&output.stdout, &added)?;
    if matches.is_empty() {
        return Ok(SearchOutcome::NoMatch);
    }

    if io::stdout().is_terminal() {
        render_with_bat(&workspace_root, &matches)?;
    } else {
        let stdout = io::stdout();
        let mut out = stdout.lock();
        for m in &matches {
            writeln!(out, "{}:{}:{}", m.path, m.line_no, m.text)?;
        }
    }

    Ok(SearchOutcome::Matched)
}

fn ensure_head_at_working_copy(revset: &Revset) -> Result<()> {
    let head = jj::single_head(revset)?;
    let working_copy = jj::single_head(&Revset::new("@")?)?;
    if head != working_copy {
        bail!("revset must end at the current working-copy revision (@)");
    }
    Ok(())
}

fn collect_matches(rg_stdout: &[u8], added: &AddedLines) -> Result<Vec<Match>> {
    let mut matches = Vec::new();
    for raw_line in rg_stdout.lines() {
        let line = raw_line?;
        if line.is_empty() {
            continue;
        }
        let event: RgEvent = serde_json::from_str(&line).context("invalid rg --json output")?;
        if event.kind != "match" {
            continue;
        }
        let Some(data) = event.data else {
            continue;
        };
        let m: RgMatch = serde_json::from_value(data).context("invalid rg match payload")?;
        let (Some(path), Some(line_no), Some(text)) = (m.path.text, m.line_number, m.lines.text)
        else {
            continue;
        };
        if !added.contains(Path::new(&path), line_no) {
            continue;
        }
        matches.push(Match {
            path,
            line_no,
            text: text.trim_end_matches(['\r', '\n']).to_owned(),
        });
    }
    Ok(matches)
}

fn render_with_bat(workspace_root: &Path, matches: &[Match]) -> Result<()> {
    let mut groups: Vec<(&str, Vec<u64>)> = Vec::new();
    for m in matches {
        match groups.last_mut() {
            Some((path, lines)) if *path == m.path => lines.push(m.line_no),
            _ => groups.push((&m.path, vec![m.line_no])),
        }
    }

    for (path, lines) in groups {
        let mut cmd = Command::new("bat");
        cmd.current_dir(workspace_root)
            .args(["--paging=never", "--style=header,numbers,snip"]);
        for line in lines {
            let start = line.saturating_sub(BAT_CONTEXT_LINES).max(1);
            let end = line.saturating_add(BAT_CONTEXT_LINES);
            cmd.arg("-H").arg(line.to_string());
            cmd.arg("-r").arg(format!("{start}:{end}"));
        }
        cmd.arg("--").arg(path);

        let status = cmd.status().context("failed to run bat")?;
        if !status.success() {
            bail!("bat exited with status {status}");
        }
    }

    Ok(())
}
