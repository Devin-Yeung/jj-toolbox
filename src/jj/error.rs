use std::process::ExitStatus;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid revset '{input}': empty expression")]
    InvalidRevset { input: String },
    #[error("jj exited with {status}: {stderr}")]
    CommandFailed { status: ExitStatus, stderr: String },
    #[error("jj printed a non-commit id: '{id}'")]
    InvalidCommitId { id: String },
    #[error("revset '{revset}' matched no revisions")]
    NoRevisions { revset: String },
    #[error("revset '{revset}' has {count} heads; narrow it to a single head")]
    MultipleHeads { revset: String, count: usize },
    #[error("invalid diff output: {0}")]
    InvalidDiff(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
