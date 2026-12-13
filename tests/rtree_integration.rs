use space_partitioning::rtree::BulkLoadStrategy;
use space_partitioning::rtree::{BoundingBox, Extent, RTree};

#[test]
fn insert_and_query_intersects_works() {
    let mut tree: RTree<f32, 2, 3> = RTree::default();
    tree.insert(10, BoundingBox::from([0.0..=1.0, 0.0..=1.0]));
    tree.insert(20, BoundingBox::from([2.0..=3.0, 2.0..=3.0]));
    tree.insert(30, BoundingBox::from([4.0..=5.0, 4.0..=5.0]));
    tree.insert(40, BoundingBox::from([1.0..=2.0, 0.0..=1.0]));

    let hits = tree.query_intersects(&BoundingBox::from([1.5..=4.5, 1.5..=4.5]));
    let mut ids: Vec<_> = hits.iter().map(|entry| entry.id).collect();
    ids.sort();

    assert_eq!(ids, vec![20, 30]);
}

#[test]
fn query_contains_works() {
    let mut tree: RTree<f32, 2, 2> = RTree::default();
    tree.insert(1, BoundingBox::from([0.0..=1.0, 0.0..=1.0]));
    tree.insert(2, BoundingBox::from([2.0..=3.0, 2.0..=3.0]));
    tree.insert(3, BoundingBox::from([4.0..=5.0, 4.0..=5.0]));
    tree.insert(4, BoundingBox::from([1.0..=2.0, 0.0..=1.0]));

    let hits = tree.query_contains(&BoundingBox::from([0.0..=3.0, 0.0..=3.0]));
    let mut ids: Vec<_> = hits.iter().map(|entry| entry.id).collect();
    ids.sort();

    assert_eq!(ids, vec![1, 2, 4]);
}

#[test]
fn remove_works() {
    let mut tree: RTree<f32, 2, 2> = RTree::default();
    let bb1 = BoundingBox::from([0.0..=1.0, 0.0..=1.0]);
    let bb2 = BoundingBox::from([2.0..=3.0, 2.0..=3.0]);
    let bb3 = BoundingBox::from([4.0..=5.0, 4.0..=5.0]);

    tree.insert(1, bb1.clone());
    tree.insert(2, bb2.clone());
    tree.insert(3, bb3.clone());

    assert!(tree.remove(&2, &bb2));
    assert!(!tree.remove(&2, &bb2));

    let hits = tree.query_intersects(&BoundingBox::from([1.5..=4.5, 1.5..=4.5]));
    let mut ids: Vec<_> = hits.iter().map(|entry| entry.id).collect();
    ids.sort();
    assert_eq!(ids, vec![3]);
}

#[test]
fn bulk_load_works() {
    let entries = vec![
        (10, BoundingBox::from([0.0..=1.0, 0.0..=1.0])),
        (20, BoundingBox::from([2.0..=3.0, 2.0..=3.0])),
        (30, BoundingBox::from([4.0..=5.0, 4.0..=5.0])),
        (40, BoundingBox::from([1.0..=2.0, 0.0..=1.0])),
    ];

    let tree: RTree<f32, 2, 2> = RTree::bulk_load(entries);
    let hits = tree.query_intersects(&BoundingBox::from([1.5..=4.5, 1.5..=4.5]));
    let mut ids: Vec<_> = hits.iter().map(|entry| entry.id).collect();
    ids.sort();

    assert_eq!(ids, vec![20, 30]);
}

#[test]
fn bulk_load_with_strategy_insertion_works() {
    let entries = vec![
        (10, BoundingBox::from([0.0..=1.0, 0.0..=1.0])),
        (20, BoundingBox::from([2.0..=3.0, 2.0..=3.0])),
        (30, BoundingBox::from([4.0..=5.0, 4.0..=5.0])),
        (40, BoundingBox::from([1.0..=2.0, 0.0..=1.0])),
    ];

    let tree: RTree<f32, 2, 2> =
        RTree::bulk_load_with_strategy(entries, BulkLoadStrategy::Insertion);
    let hits = tree.query_intersects(&BoundingBox::from([1.5..=4.5, 1.5..=4.5]));
    let mut ids: Vec<_> = hits.iter().map(|entry| entry.id).collect();
    ids.sort();

    assert_eq!(ids, vec![20, 30]);
}

#[test]
fn nearest_neighbor_works() {
    let mut tree: RTree<f32, 2, 3> = RTree::default();
    tree.insert(1, BoundingBox::from([0.0..=1.0, 0.0..=1.0]));
    tree.insert(2, BoundingBox::from([2.0..=3.0, 2.0..=3.0]));
    tree.insert(3, BoundingBox::from([4.0..=5.0, 4.0..=5.0]));

    let nearest = tree.nearest_neighbor([0.1, 0.2]).expect("nearest entry");
    assert_eq!(nearest.id, 1);
}

/// Compares a 3D R-tree against a brute-force scan over randomized boxes.
mod randomized_3d {
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    use space_partitioning::intersections::IntersectsWith;
    use space_partitioning::rtree::{BoundingBox, RTree, RTreeEntry};

    /// A 3D box as stored in the tree.
    type Box3 = BoundingBox<f32, 3>;

    /// The expected tree content, used as the brute-force ground truth.
    type Entries = Vec<(usize, Box3)>;

    /// The number of boxes initially inserted.
    const COUNT: usize = 1_000;

    /// The number of random queries of each kind per check.
    const QUERIES: usize = 64;

    /// A 3D ray using precomputed inverse directions for the slab test.
    struct Ray3 {
        /// The start point of the ray.
        origin: [f32; 3],
        /// The component-wise inverse of the direction; always finite.
        inv_dir: [f32; 3],
    }

    impl IntersectsWith<Box3> for Ray3 {
        /// Slab test; boxes entirely behind the origin do not count.
        fn intersects_with(&self, other: &Box3) -> bool {
            let mut t_min = 0.0_f32;
            let mut t_max = f32::INFINITY;

            for (axis, extent) in other.dims.iter().enumerate() {
                let t1 = (extent.start - self.origin[axis]) * self.inv_dir[axis];
                let t2 = (extent.end - self.origin[axis]) * self.inv_dir[axis];
                t_min = t_min.max(t1.min(t2));
                t_max = t_max.min(t1.max(t2));
            }

            t_min <= t_max
        }
    }

    /// Draws an integer-valued coordinate, so that squared distances are exact in `f32`.
    fn random_coordinate(rng: &mut StdRng) -> f32 {
        f32::from(rng.gen_range(0_u16..1_000))
    }

    /// Draws a point within the populated space.
    fn random_point(rng: &mut StdRng) -> [f32; 3] {
        [(); 3].map(|()| random_coordinate(rng))
    }

    /// Draws a box whose sides are at most `max_side` long.
    fn random_box(rng: &mut StdRng, max_side: u16) -> Box3 {
        let ranges = [(); 3].map(|()| {
            let start = random_coordinate(rng);
            start..=start + f32::from(rng.gen_range(0..=max_side))
        });

        BoundingBox::from(ranges)
    }

    /// Draws a ray whose direction has no zero component, avoiding `NaN` in the slab test.
    fn random_ray(rng: &mut StdRng) -> Ray3 {
        let origin = random_point(rng);
        let inv_dir = [(); 3].map(|()| {
            let magnitude = f32::from(rng.gen_range(1_u16..=100));
            if rng.gen() {
                magnitude.recip()
            } else {
                -magnitude.recip()
            }
        });

        Ray3 { origin, inv_dir }
    }

    /// Calculates the squared distance between a point and the closest point of a box.
    fn distance_squared(bb: &Box3, point: &[f32; 3]) -> f32 {
        bb.dims
            .iter()
            .zip(point)
            .map(|(extent, &p)| (p - p.clamp(extent.start, extent.end)).powi(2))
            .sum()
    }

    /// Returns the sorted IDs of the tree's query result.
    fn sorted_ids(hits: &[&RTreeEntry<f32, 3, usize>]) -> Vec<usize> {
        let mut ids: Vec<_> = hits.iter().map(|entry| entry.id).collect();
        ids.sort_unstable();
        ids
    }

    /// Returns the sorted IDs of all expected entries whose box matches the predicate.
    fn scan(expected: &Entries, matches: impl Fn(&Box3) -> bool) -> Vec<usize> {
        let mut ids: Vec<_> = expected
            .iter()
            .filter(|(_, bb)| matches(bb))
            .map(|(id, _)| *id)
            .collect();
        ids.sort_unstable();
        ids
    }

    /// Asserts that every query kind agrees with a brute-force scan.
    fn assert_matches_scan<const M: usize>(
        tree: &RTree<f32, 3, M>,
        expected: &Entries,
        rng: &mut StdRng,
    ) {
        let mut hits = [0; 3];

        for _ in 0..QUERIES {
            let query = random_box(rng, 400);
            let ids = sorted_ids(&tree.query_intersects(&query));
            assert_eq!(ids, scan(expected, |bb| query.intersects(bb)));
            hits[0] += ids.len();
            let ids = sorted_ids(&tree.query_contains(&query));
            assert_eq!(ids, scan(expected, |bb| query.contains(bb)));
            hits[1] += ids.len();

            let ray = random_ray(rng);
            let ids = sorted_ids(&tree.query_intersects_generic(&ray));
            assert_eq!(ids, scan(expected, |bb| ray.intersects_with(bb)));
            hits[2] += ids.len();

            // Several boxes can be equally close, so compare distances rather than IDs.
            let point = random_point(rng);
            let nearest = tree
                .nearest_neighbor(point)
                .map(|entry| distance_squared(&entry.bb, &point));
            let expected_nearest = expected
                .iter()
                .map(|(_, bb)| distance_squared(bb, &point))
                .min_by(f32::total_cmp);
            assert_eq!(nearest, expected_nearest);
        }

        // Guards against queries that trivially match because nothing is ever found.
        assert!(hits.iter().all(|&count| count > 0), "hits: {hits:?}");
    }

    /// Runs inserts, removals, moves and a bulk load, checking the queries after each phase.
    fn check_tree_lifecycle<const M: usize>(seed: u64) {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut expected: Entries = (0..COUNT)
            .map(|id| (id, random_box(&mut rng, 100)))
            .collect();

        let mut tree: RTree<f32, 3, M> = RTree::default();
        for (id, bb) in &expected {
            tree.insert(*id, bb.clone());
        }
        assert_matches_scan(&tree, &expected, &mut rng);

        for (id, bb) in expected.split_off(COUNT / 2) {
            assert!(tree.remove(&id, &bb));
        }
        assert_matches_scan(&tree, &expected, &mut rng);

        for (id, bb) in expected.iter_mut().step_by(2) {
            assert!(tree.remove(id, bb));
            *bb = random_box(&mut rng, 100);
            tree.insert(*id, bb.clone());
        }
        assert_matches_scan(&tree, &expected, &mut rng);

        let bulk_loaded: RTree<f32, 3, M> = RTree::bulk_load(expected.clone());
        assert_matches_scan(&bulk_loaded, &expected, &mut rng);

        for mut tree in [tree, bulk_loaded] {
            for (id, bb) in &expected {
                assert!(tree.remove(id, bb));
            }
            assert!(tree.is_empty());
        }
    }

    /// A small node capacity forces deep trees with many splits and reinsertions.
    #[test]
    fn small_nodes_match_brute_force() {
        check_tree_lifecycle::<4>(34);
    }

    /// Covers the node capacity used by the benchmarks.
    #[test]
    fn large_nodes_match_brute_force() {
        check_tree_lifecycle::<16>(316);
    }
}

/// Coordinates whose sum exceeds the integer range must not overflow while ordering entries.
#[test]
fn bulk_load_supports_large_integer_coordinates() {
    let start = i32::MAX - 100;
    let entries = (0..20).map(|i| {
        (
            i as usize,
            BoundingBox::new([Extent::new(start + i, start + i + 1)]),
        )
    });

    let tree: RTree<i32, 1, 4> = RTree::bulk_load(entries);
    let hits = tree.query_intersects(&BoundingBox::new([Extent::new(start, i32::MAX)]));
    assert_eq!(hits.len(), 20);
}

/// Boxes wider than the integer range must not overflow while ordering entries.
#[test]
fn bulk_load_supports_wide_integer_boxes() {
    let end = 1_500_000_000;
    let entries = (0..20).map(|i| {
        (
            i as usize,
            BoundingBox::new([Extent::new(i - end, end + i)]),
        )
    });

    let tree: RTree<i32, 1, 4> = RTree::bulk_load(entries);
    let hits = tree.query_intersects(&BoundingBox::new([Extent::new(0, 1)]));
    assert_eq!(hits.len(), 20);
}
