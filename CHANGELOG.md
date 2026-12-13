# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.6.0 - Unreleased

### Added

- Added R-Trees with the `rtree::RTree<T, N, M>` type, supporting any number of dimensions.
  Entries can be inserted, removed and bulk-loaded; queries cover intersection, containment,
  custom shapes (via `IntersectsWith`) and the nearest neighbor.
- Added octrees with the `octree::OctTree` type, the 3D counterpart of the `QuadTree`.
  Queries cover boxes and custom shapes such as rays.

### Changed

- The crate now uses the Rust 2021 edition and requires Rust 1.73 or later.
- Added dependencies on [num-traits](https://crates.io/crates/num-traits) and
  [arrayvec](https://crates.io/crates/arrayvec).

### Fixed

- The `QuadTree` now reuses all memory freed by removed elements. Previously, removing several
  elements before inserting new ones leaked all but the last freed slot.

### Internal

- Added benchmarks comparing the `QuadTree`, `OctTree` and `RTree`.

## 0.5.0 - 2021-08-22

### Changed

- The `intersect_X()` methods now return a vector, removing the need for the
  [hashbrown](https://crates.io/crates/hashbrown) crate. This is a breaking change.

### Internal

- The `QuadTree` now stores elements that intersect multiple quadrants
  in a separate node, reducing the total number of insertions and intersection tests.

## 0.4.0 - 2021-08-21

### Added

- Added opt-out support for [hashbrown](https://crates.io/crates/hashbrown).
- Added `QuadTree::intersect_aabb_fn()` and `QuadTree::intersect_generic_fn()` functions
  that execute a user-defined callback function for every intersected (candidate) item.

## 0.3.0 - 2021-08-21

### Changed

- For the `QuadTree`, the maximum number of elements per node and the smallest cell size
  are now parameters of the tree rather than constants.

### Internal

- The `QuadTree` now stores ID and AABB information for the nodes in two separate lists.
- The `QuadTree` now stores up to sixteen elements per node before it splits.

## 0.2.0 - 2021-08-18

### Added

- QuadTrees in `quadtree::QuadTree<T>`.

## 0.1.0 - 2021-08-01

### Added

- Added Interval Trees with the `interval_tree::IntervalTree` type. Only
  insertion to the tree is currently supported and no re-balancing is performed.
- Added in-order iterator for the Interval Tree.
