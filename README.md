# Space Partitioning

Space partitioning algorithms in Rust. A work in progress.

## Which tree should I use?

| Tree          | Dimensions | Coordinates               | Bounds         | Queries                                           | Removal |
|---------------|------------|---------------------------|----------------|---------------------------------------------------|---------|
| Interval tree | 1          | any ordered type          | none           | one overlapping interval (not all)                | no      |
| QuadTree      | 2          | `i32`                     | fixed up front | box, custom shapes (e.g. rays)                    | yes     |
| R-Tree        | any        | floats (or wide integers) | none           | box, containment, custom shapes, nearest neighbor | yes     |

For 3D data, use the R-Tree.

If most objects move between queries, rebuilding the R-Tree with `RTree::bulk_load()` is usually
faster than removing and reinserting each entry.

Boxes that only touch at an edge count as intersecting in the R-Tree, but not in the QuadTree.

## Implemented algorithms

### R-Trees

Groups nearby bounding boxes into a balanced tree, in any number of dimensions. Entries can be
inserted, removed, or bulk-loaded. See [R-Tree] on Wikipedia.

```console
$ cargo run --example rtree
```

Usage example in 3D, with up to 16 entries per node:

```rust
use space_partitioning::rtree::{BoundingBox, RTree};

fn main() {
    let mut tree: RTree<f32, 3, 16> = RTree::default();
    tree.insert(1, BoundingBox::from([0.0..=1.0, 0.0..=1.0, 0.0..=1.0]));
    tree.insert(2, BoundingBox::from([4.0..=5.0, 4.0..=5.0, 4.0..=5.0]));

    let hits = tree.query_intersects(&BoundingBox::from([0.5..=2.0, 0.5..=2.0, 0.5..=2.0]));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, 1);

    let nearest = tree.nearest_neighbor([6.0, 6.0, 6.0]).unwrap();
    assert_eq!(nearest.id, 2);
}
```

Rays and other shapes can be queried by implementing `IntersectsWith<BoundingBox<T, N>>` and
calling `query_intersects_generic()`.

Prefer floating-point coordinates: areas are computed in the coordinate type, so in 3D an `i32`
tree overflows once the populated space exceeds about 1290 units per side. Nearest-neighbor
queries also square the distance to the query point, so a far-away point can overflow even in a
small space. Overflow panics in debug builds, but silently gives wrong results in release builds.

### QuadTrees

Partitions 2D space into a tree of four non-overlapping segments each. Intersection tests are only
implemented using axis-aligned bounding boxes. The tree is currently implemented using
`i32` types only to speed up intersection tests; proper pre-scaling of floating-point data 
is therefore required.

The example showcases a ray-box test where a 2D ray is implemented using `f32`. It can
be started using

```console
$ cargo run --release --example quadtree
```

![Ray-Box Test in QuadTree](docs/ray-box-test.png)

### Interval Trees

See [Interval Trees] on Wikipedia. 

```console
$ cargo run --example interval_tree
```

Usage example:

```rust
use space_partitioning::interval_tree::{IntervalTree, Interval, IntervalType};

#[derive(Debug, PartialOrd, PartialEq, Copy, Clone, Default)]
struct Vec2d {
    pub x: f64,
    pub y: f64,
}

impl IntervalType for Vec2d {}

fn main() {
    let tree = IntervalTree::from_iter([
        (
            Interval::new(Vec2d { x: 1., y: 2. }, Vec2d { x: 10., y: 10. }),
            "Any data (A)",
        ),
        (
            Interval::new(Vec2d { x: -5., y: -5. }, Vec2d { x: 5., y: 5. }),
            "Any data (B)",
        ),
        (
            Interval::new(Vec2d { x: -10., y: -10. }, Vec2d { x: -7., y: -7. }),
            "Any data (C)",
        ),
    ]);

    let test = Interval::new(Vec2d::default(), Vec2d::default());
    let result = tree.overlap_search(test).unwrap();

    assert_eq!(result.data, "Any data (B)")
}
```

[R-Tree]: https://en.wikipedia.org/wiki/R-tree
[Interval Trees]: https://en.wikipedia.org/wiki/Interval_tree
