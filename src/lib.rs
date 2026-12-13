extern crate core;

mod free_list;
mod insert_error;
pub mod intersections;
pub mod interval_tree;
pub mod octree;
pub mod quadtree;
pub mod rtree;

pub use interval_tree::IntervalTree;
pub use octree::OctTree;
pub use quadtree::QuadTree;
pub use rtree::{BoundingBox, DefaultTupleId, DimensionType, Extent, RTree, RTreeEntry};

/// Runs the README examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
