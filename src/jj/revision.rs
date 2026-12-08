//! Revisions: concrete commits that jj has already resolved from a revset.

/// One commit, named by its full commit id as jj prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision(String);

impl Revision {
    pub(crate) fn new(id: &str) -> Option<Self> {
        let is_hex = !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit());
        is_hex.then(|| Self(id.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The commits a revset resolved to. Never empty: an empty result is an error
/// at resolution time, not a value of this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionSet(Vec<Revision>);

impl RevisionSet {
    pub fn new(revisions: Vec<Revision>) -> Option<Self> {
        (!revisions.is_empty()).then_some(Self(revisions))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Revision> {
        self.0.iter()
    }

    /// The set as a revset expression, so jj evaluates exactly these commits.
    pub fn as_union_expr(&self) -> String {
        self.0
            .iter()
            .map(Revision::as_str)
            .collect::<Vec<_>>()
            .join("|")
    }
}
