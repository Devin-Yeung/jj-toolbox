//! Revsets: the expressions jj evaluates to pick revisions.

use super::Error;
use std::fmt;
use std::str::FromStr;

/// One revset expression. jj parses and resolves it when a command runs, so
/// this type only rules out what is certainly not a revset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revset(String);

impl Revset {
    pub fn new(expr: &str) -> Result<Self, Error> {
        if expr.trim().is_empty() {
            return Err(Error::InvalidRevset {
                input: expr.to_owned(),
            });
        }
        Ok(Self(expr.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Revset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Revset {
    type Err = Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::new(input)
    }
}
