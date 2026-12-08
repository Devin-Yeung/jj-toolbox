// Integration snapshot tests running the real `jj` and `rg` against a
// throwaway repository. Each test records every commit's net diff followed by
// the `rg-range` invocation(s) and their exit code, stdout, and stderr.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

const RANGE: &str = "@--..@";

struct Repo {
    _home: TempDir,
    dir: TempDir,
    transcript: String,
}

impl Repo {
    fn new() -> Self {
        let repo = Repo {
            _home: TempDir::new().unwrap(),
            dir: TempDir::new().unwrap(),
            transcript: String::new(),
        };
        repo.jj(&["git", "init", "."]).success();
        repo
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, path: &str, contents: &str) {
        let full: PathBuf = self.path().join(path);
        fs::write(full, contents).unwrap();
    }

    fn remove(&self, path: &str) {
        fs::remove_file(self.path().join(path)).unwrap();
    }

    fn rename(&self, from: &str, to: &str) {
        fs::rename(self.path().join(from), self.path().join(to)).unwrap();
    }

    /// Describe the working-copy commit, record its diff in the transcript,
    /// and start a new empty commit after it.
    fn commit(&mut self, message: &str) {
        self.jj(&["describe", "-m", message]).success();
        let diff = self
            .jj(&["diff", "-r", "@", "--no-pager", "--color=never", "--git"])
            .success()
            .stdout_text();
        self.jj(&["new"]).success();

        writeln!(self.transcript, "=== commit: {message} ===").unwrap();
        if diff.trim().is_empty() {
            writeln!(self.transcript, "<empty>").unwrap();
        } else {
            writeln!(self.transcript, "{}", diff.trim_end()).unwrap();
        }
        self.transcript.push('\n');
    }

    /// Run `jj-toolbox rg-range` and record the invocation and output.
    fn run(&mut self, args: &[&str]) {
        let mut full = vec!["rg-range"];
        full.extend_from_slice(args);
        let output = self.command(env!("CARGO_BIN_EXE_jj-toolbox"), &full);

        writeln!(self.transcript, "=== run: rg-range {} ===", args.join(" ")).unwrap();
        writeln!(self.transcript, "exit: {}", output.code()).unwrap();
        append_stream(&mut self.transcript, "stdout", &output.stdout_text());
        append_stream(&mut self.transcript, "stderr", &output.stderr_text());
        self.transcript.push('\n');
    }

    fn jj(&self, args: &[&str]) -> Output {
        self.command("jj", args)
    }

    fn command(&self, program: &str, args: &[&str]) -> Output {
        Command::new(program)
            .current_dir(self.path())
            .env("HOME", self._home.path())
            .env("XDG_CONFIG_HOME", self._home.path())
            .env("JJ_USER", "Test")
            .env("JJ_EMAIL", "test@example.com")
            .args(args)
            .output()
            .unwrap()
    }

    fn finish(self) -> String {
        self.transcript.trim_end().to_owned()
    }
}

fn append_stream(buf: &mut String, label: &str, content: &str) {
    if content.is_empty() {
        writeln!(buf, "{label}: <empty>").unwrap();
    } else {
        writeln!(buf, "{label}:").unwrap();
        for line in content.lines() {
            writeln!(buf, "  {line}").unwrap();
        }
    }
}

trait OutputExt {
    fn success(self) -> Self;
    fn stdout_text(&self) -> String;
    fn stderr_text(&self) -> String;
    fn code(&self) -> i32;
}

impl OutputExt for Output {
    fn success(self) -> Self {
        assert!(
            self.status.success(),
            "command failed: {}",
            String::from_utf8_lossy(&self.stderr)
        );
        self
    }

    fn stdout_text(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }

    fn stderr_text(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }

    fn code(&self) -> i32 {
        self.status.code().unwrap()
    }
}

#[test]
fn searches_only_added_lines_with_working_copy_line_numbers() {
    let mut repo = Repo::new();
    repo.write("changed.txt", "TODO unchanged\nold\nTODO removed\n");
    repo.write("untouched.txt", "TODO already here\n");
    repo.commit("base");

    repo.write("changed.txt", "TODO unchanged\ninserted\nTODO new\n");
    repo.commit("change");

    repo.run(&[RANGE, "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn file_names_with_special_characters() {
    let mut repo = Repo::new();
    repo.write("base.txt", "base\n");
    repo.commit("base");

    let names = [
        "a(1).txt",
        "x:y.txt",
        "star*.txt",
        "q\"quote.txt",
        "back\\slash.txt",
    ];
    for name in names {
        repo.write(name, "TODO here\n");
    }
    repo.commit("change");

    repo.run(&[RANGE, "--sort", "path", "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn deleted_and_unchanged_renamed_lines_are_not_searched() {
    let mut repo = Repo::new();
    repo.write("gone.txt", "TODO removed\n");
    repo.write("ren.txt", "TODO moved\n");
    repo.commit("base");

    repo.remove("gone.txt");
    repo.rename("ren.txt", "ren2.txt");
    repo.commit("change");

    repo.run(&[RANGE, "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn forwards_rg_flags_to_rg() {
    let mut repo = Repo::new();
    repo.write("base.txt", "base\n");
    repo.commit("base");

    repo.write("hit.txt", "Todo mixed case\n");
    repo.commit("change");

    repo.run(&[RANGE, "-i", "todo"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn no_match_exits_one() {
    let mut repo = Repo::new();
    repo.write("a.txt", "old\n");
    repo.commit("base");

    repo.write("a.txt", "new\n");
    repo.commit("change");

    repo.run(&[RANGE, "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn searches_changes_across_multiple_revisions() {
    let mut repo = Repo::new();
    repo.write("base.txt", "base\n");
    repo.commit("base");
    repo.write("first.txt", "TODO first\n");
    repo.commit("first");
    repo.write("second.txt", "TODO second\n");
    repo.commit("second");

    repo.run(&["@---..@", "--sort", "path", "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn revset_matching_nothing_exits_two() {
    let mut repo = Repo::new();
    repo.write("a.txt", "TODO\n");
    repo.commit("base");

    repo.run(&["@-..@-", "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn revset_with_several_heads_exits_two() {
    let mut repo = Repo::new();
    repo.write("one.txt", "TODO one\n");
    repo.commit("one");

    // A sibling of `one`, so the two commits have no common descendant.
    repo.jj(&["new", "root()"]).success();
    repo.write("two.txt", "TODO two\n");
    repo.commit("two");

    repo.run(&[
        r#"description(substring:"one")|description(substring:"two")"#,
        "TODO",
    ]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn match_only_on_unchanged_line_of_changed_file_exits_one() {
    let mut repo = Repo::new();
    repo.write("changed.txt", "TODO unchanged\nold\n");
    repo.commit("base");

    repo.write("changed.txt", "TODO unchanged\nnew\n");
    repo.commit("change");

    repo.run(&[RANGE, "TODO"]);
    insta::assert_snapshot!(repo.finish());
}

#[test]
fn supports_pattern_starting_with_dash_via_e_flag() {
    let mut repo = Repo::new();
    repo.write("base.txt", "base\n");
    repo.commit("base");

    repo.write("notes.txt", "-TODO item\n");
    repo.commit("change");

    repo.run(&[RANGE, "-e", "-TODO"]);
    insta::assert_snapshot!(repo.finish());
}
