//! Lists that say whether they are complete.
//!
//! Version 0.1.0 has no way to ask for the next part of a list. What it has
//! instead is a list that never passes for more than it is: a list holds at
//! most [`MAX_LISTED`] items, and says whether those are all.

use crate::error::AppError;
use crate::ports::{Row, SqlValue};

/// The largest number of items of one list.
pub const MAX_LISTED: usize = 200;

/// A list, and whether it is all there is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed<T> {
    pub items: Vec<T>,
    /// `false` when there is more than the list holds.
    pub complete: bool,
}

impl<T> Listed<T> {
    /// The limit to bind to a statement that fills a list: one row more
    /// than the list holds, which is how the list knows that it was cut.
    pub(crate) fn limit() -> SqlValue {
        MAX_LISTED.saturating_add(1).into()
    }

    /// Makes a list from the rows of a statement that was run with
    /// [`Listed::limit`]. A row that `read` answers with `None` is left
    /// out, and still counts as a row that was there.
    pub(crate) fn from_rows(
        rows: &[Row],
        read: impl Fn(&Row) -> Result<Option<T>, AppError>,
    ) -> Result<Self, AppError> {
        let mut items = Vec::with_capacity(rows.len().min(MAX_LISTED));
        for row in rows.iter().take(MAX_LISTED) {
            if let Some(item) = read(row)? {
                items.push(item);
            }
        }
        Ok(Self {
            items,
            complete: rows.len() <= MAX_LISTED,
        })
    }

    /// A list of other things, made from each item of this one.
    pub fn map<U>(self, change: impl FnMut(T) -> U) -> Listed<U> {
        Listed {
            items: self.items.into_iter().map(change).collect(),
            complete: self.complete,
        }
    }
}
