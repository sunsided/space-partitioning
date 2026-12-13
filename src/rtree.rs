//! R-Tree implementation for axis-aligned bounding boxes.
//!
//! This module provides an in-memory, fixed-capacity R-Tree parameterized by:
//! - `T`: coordinate type (numeric, bounded).
//! - `N`: number of dimensions.
//! - `M`: maximum number of entries per node (leaf or non-leaf).
//!
//! # Design overview
//! - Nodes store bounding boxes that tightly enclose their children.
//! - Insertions follow the classic R-Tree choose-leaf / adjust-tree algorithm.
//! - Splits use a linear-cost strategy and enforce minimum fill (`ceil(M / 2)`).
//! - Removals condense the tree by pruning underfull nodes and reinserting entries.
//!
//! # Invariants
//! - Every `BoundingBox` has `start <= end` in every dimension.
//! - Every node stores at most `M` children or entries.
//! - Non-root nodes should have at least `ceil(M / 2)` entries after condensing.
//! - Each stored bounding box must enclose its corresponding entry or subtree.
//!
//! # Choosing a coordinate type
//! Prefer `f32` or `f64`. Areas and squared distances are computed in `T`, and inner nodes
//! enclose many entries, so an integer type must be able to hold the volume of the *entire*
//! populated space. In 3D, `i32` overflows once that space exceeds about 1290 units per side,
//! even if every single box is small. Use a wider type such as `i64` in that case.
//!
//! [`RTree::nearest_neighbor`] also needs the squared distance from the query point to any box
//! to fit, so a far-away point can overflow `i32` even if the populated space is small.
//!
//! Overflow panics in debug builds, but silently produces wrong results in release builds.
//!
//! # Example
//! Three dimensions, with up to 16 entries per node:
//! ```
//! use space_partitioning::rtree::{BoundingBox, RTree};
//!
//! let mut tree: RTree<f32, 3, 16> = RTree::default();
//! tree.insert(1, BoundingBox::from([0.0..=1.0, 0.0..=1.0, 0.0..=1.0]));
//! tree.insert(2, BoundingBox::from([4.0..=5.0, 4.0..=5.0, 4.0..=5.0]));
//!
//! let hits = tree.query_intersects(&BoundingBox::from([0.5..=2.0, 0.5..=2.0, 0.5..=2.0]));
//! assert_eq!(hits.len(), 1);
//! assert_eq!(hits[0].id, 1);
//!
//! let nearest = tree.nearest_neighbor([6.0, 6.0, 6.0]).unwrap();
//! assert_eq!(nearest.id, 2);
//! ```
//!
//! The tree also supports generic intersection queries using
//! types that implement `IntersectsWith<BoundingBox<_, _>>`.
#[allow(dead_code)]
mod bounding_box;
mod dimension_type;
#[allow(dead_code)]
mod extent;
#[allow(dead_code)]
mod nodes;
#[allow(clippy::module_inception)]
#[allow(dead_code)]
mod rtree;
#[allow(dead_code)]
mod splitting_strategies;

pub use crate::rtree::nodes::rtree_leaf::IndexRecordEntry as RTreeEntry;
pub use crate::rtree::rtree::BulkLoadStrategy;
pub use bounding_box::BoundingBox;
pub use dimension_type::DimensionType;
pub use extent::Extent;
pub use rtree::RTree;

/// Default tuple identifier type used by [`RTree`].
pub type DefaultTupleId = usize;
