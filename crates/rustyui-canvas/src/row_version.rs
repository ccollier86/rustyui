//! Describe an application-owned collection revision and optional full-model membership.
type Membership<'a> = dyn Fn(&str, u64) -> bool + 'a;

/// An identity revision covering inserts, deletes, filtering and reorder across a view's collections.
#[derive(Clone, Copy)]
pub struct RowVersion<'a> {
    pub(crate) revision: u64,
    pub(crate) contains: Option<&'a Membership<'a>>,
}
impl<'a> RowVersion<'a> {
    /// Change the revision whenever any collection's ordered keys or underlying membership changes.
    pub fn new(revision: u64) -> Self {
        Self {
            revision,
            contains: None,
        }
    }
    /// Keep sparse row state while a record is filtered out of the projection but still exists in the model.
    pub fn with_membership(mut self, contains: &'a Membership<'a>) -> Self {
        self.contains = Some(contains);
        self
    }
}
