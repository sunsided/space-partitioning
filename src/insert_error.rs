//! The error returned when an element cannot be inserted into a tree with fixed bounds.

use std::{error, fmt};

/// Explains why an element was not inserted.
#[derive(Debug)]
pub enum InsertError {
    /// The element that was about to be inserted was not entirely within the bounds of the tree.
    OutOfBounds,
}

impl fmt::Display for InsertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutOfBounds => write!(f, "the element was not entirely within the tree bounds"),
        }
    }
}

impl error::Error for InsertError {}
