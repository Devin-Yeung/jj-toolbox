//! Diff parsing for jj revisions.

use super::Error;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use unidiff::PatchSet;

/// Added 1-based line numbers per modified file in a diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedLines {
    files: BTreeMap<PathBuf, HashSet<u64>>,
}

impl AddedLines {
    /// Parse added lines from raw `git diff` output.
    ///
    /// Files that were only deleted or renamed without content additions are omitted.
    pub fn from_git_diff(raw: &[u8]) -> Result<Self, Error> {
        let mut patches = PatchSet::new();
        patches
            .parse_bytes(raw)
            .map_err(|err| Error::InvalidDiff(err.to_string()))?;

        let mut files: BTreeMap<PathBuf, HashSet<u64>> = BTreeMap::new();
        for file in patches {
            if file.target_file == "/dev/null" {
                continue;
            }
            let added: HashSet<u64> = file
                .hunks()
                .iter()
                .flat_map(|hunk| hunk.lines())
                .filter(|line| line.is_added())
                .filter_map(|line| line.target_line_no.map(|n| n as u64))
                .collect();
            if added.is_empty() {
                continue;
            }
            let rel = file
                .target_file
                .strip_prefix("b/")
                .unwrap_or(&file.target_file);
            files.entry(PathBuf::from(rel)).or_default().extend(added);
        }

        Ok(Self { files })
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.files.keys().map(PathBuf::as_path)
    }

    pub fn contains(&self, path: &Path, line: u64) -> bool {
        self.files
            .get(path)
            .is_some_and(|lines| lines.contains(&line))
    }
}
