mod aabb;
mod centered_aabb;
mod node;
mod node_data;
mod node_info;
mod node_list;
mod oct_rect;
mod octants;
#[allow(clippy::module_inception)]
mod octree;
mod octree_element;
mod point;

pub use crate::insert_error::InsertError;
pub use aabb::AABB;
pub use node_info::NodeInfo;
pub use oct_rect::OctRect;
pub use octree::{ElementIdType, OctTree, OctTreeElement};
pub use point::Point;

#[cfg(test)]
mod test {
    use super::*;
    use crate::octree::octree::build_test_tree;

    #[test]
    fn generic_queries_leave_no_gaps_in_odd_sized_worlds() {
        /// A plane perpendicular to the X axis.
        struct Plane(f32);

        impl crate::intersections::IntersectsWith<AABB> for Plane {
            fn intersects_with(&self, other: &AABB) -> bool {
                other.min.x as f32 <= self.0 && self.0 <= other.max.x as f32
            }
        }

        for size in [99, 100, 101, 127, 128, 129] {
            let mut tree = OctTree::new(OctRect::new(0, 0, 0, size, size, size), 8, 1, 1);
            for i in 0..size {
                tree.insert(OctTreeElement::new(
                    i,
                    AABB::new(i, i, i, i + 1, i + 1, i + 1),
                ))
                .expect("element is within bounds");
            }

            for i in 0..size {
                assert_eq!(tree.intersect_generic(&Plane(i as f32 + 0.5)), [i]);
            }
        }
    }

    #[test]
    fn insert_rejects_distant_elements() {
        let mut tree = OctTree::default();
        let (min, max) = (i32::MAX - 1, i32::MAX);
        let element = OctTreeElement::new(0, AABB::new(min, min, min, max, max, max));
        assert!(matches!(
            tree.insert(element),
            Err(InsertError::OutOfBounds)
        ));
    }

    #[test]
    fn insert_rejects_protruding_elements() {
        let mut tree = OctTree::new(OctRect::new(0, 0, 0, 16, 16, 16), 4, 1, 1);
        for rect in [
            AABB::new(-1, 0, 0, 1, 1, 1),
            AABB::new(15, 0, 0, 17, 1, 1),
            AABB::new(0, -1, 0, 1, 1, 1),
            AABB::new(0, 15, 0, 1, 17, 1),
            AABB::new(0, 0, -1, 1, 1, 1),
            AABB::new(0, 0, 15, 1, 1, 17),
        ] {
            let result = tree.insert(OctTreeElement::new(0, rect));
            assert!(matches!(result, Err(InsertError::OutOfBounds)));
        }

        // Elements may touch the edges.
        let rect = AABB::new(0, 0, 0, 16, 16, 16);
        assert!(tree.insert(OctTreeElement::new(0, rect)).is_ok());
        assert_eq!(tree.collect_ids(), [0]);
    }

    #[test]
    fn huge_smallest_cell_size_prevents_splitting() {
        let mut tree = OctTree::new(OctRect::new(0, 0, 0, 16, 16, 16), 4, 1, u32::MAX);
        for i in 0..16 {
            tree.insert(OctTreeElement::new(
                i,
                AABB::new(i, i, i, i + 1, i + 1, i + 1),
            ))
            .expect("element is within bounds");
        }

        let mut leaves = 0;
        tree.visit_leaves(|_| leaves += 1);
        assert_eq!(leaves, 1);
    }

    #[test]
    fn worlds_can_span_the_coordinate_range() {
        let (min, max) = (i32::MAX - 1, i32::MAX);
        let mut tree = OctTree::new(OctRect::new(0, 0, 0, max, max, max), 40, 1, 1);
        for (id, (a, b)) in [(0, 1), (2, 3), (min, max)].into_iter().enumerate() {
            let rect = AABB::new(a, a, a, b, b, b);
            tree.insert(OctTreeElement::new(id, rect))
                .expect("element is within bounds");
        }

        let corner = AABB::new(min, min, min, max, max, max);
        assert_eq!(tree.intersect_generic(&corner), [2]);
    }

    #[test]
    fn cleanup_collapses_empty_trees_in_one_call() {
        let mut tree = OctTree::new(OctRect::new(0, 0, 0, 128, 128, 128), 8, 1, 1);
        let elements: Vec<_> = (0..128)
            .map(|i| OctTreeElement::new(i, AABB::new(i, i, i, i + 1, i + 1, i + 1)))
            .collect();

        // Repeat to ensure that recycled nodes are usable.
        for _ in 0..3 {
            for element in &elements {
                tree.insert(*element).expect("element is within bounds");
            }
            assert_eq!(tree.collect_ids().len(), elements.len());

            for element in &elements {
                assert!(tree.remove(element));
            }
            assert!(tree.cleanup());
            assert!(!tree.cleanup());

            let mut leaves = 0;
            tree.visit_leaves(|_| leaves += 1);
            assert_eq!(leaves, 1);
        }
    }

    #[test]
    fn insert_once_works() {
        let mut tree = OctTree::default();
        tree.insert(OctTreeElement::new(0, AABB::new(0, 0, 0, 1, 1, 1)))
            .expect("insert should work");
        assert_eq!(tree.count_element_references(), 1);

        let inserted_ids = tree.collect_ids();
        assert_eq!(inserted_ids.len(), 1);
        assert!(inserted_ids.contains(&0));
    }

    #[test]
    fn insert_twice_works() {
        let mut tree = OctTree::default();
        for id in 0..2i32 {
            tree.insert(OctTreeElement::new(
                id,
                AABB::new(-id, -id, -id, id + 1, id + 1, id + 1),
            ))
            .expect("insert should work");
        }
        assert_eq!(tree.count_element_references(), 2);

        let inserted_ids = tree.collect_ids();
        assert_eq!(inserted_ids.len(), 2);
        assert!(inserted_ids.contains(&0));
        assert!(inserted_ids.contains(&1));
    }

    #[test]
    fn intersect_aabb_works() {
        let tree = build_test_tree();

        let octant = AABB::new(-17, -17, -17, 0, 0, 0);
        let results = tree.intersect_aabb(&octant);
        assert_eq!(results.len(), 2);
        assert!(results.contains(&1000));
        assert!(!results.contains(&1001));
        assert!(results.contains(&5000));
    }

    #[test]
    fn intersect_generic_works() {
        let tree = build_test_tree();

        let octant = AABB::new(-17, -17, -17, 0, 0, 0);
        let results = tree.intersect_generic(&octant);
        assert_eq!(results.len(), 2);
        assert!(results.contains(&1000));
        assert!(!results.contains(&1001));
        assert!(results.contains(&5000));
    }

    mod ray_box {
        use super::*;
        use crate::intersections::IntersectsWith;

        struct Ray3 {
            origin: [f32; 3],
            inv_dir: [f32; 3],
        }

        impl Ray3 {
            fn new(origin: [f32; 3], dir: [f32; 3]) -> Ray3 {
                Ray3 {
                    origin,
                    inv_dir: [1.0 / dir[0], 1.0 / dir[1], 1.0 / dir[2]],
                }
            }
        }

        impl IntersectsWith<AABB> for Ray3 {
            fn intersects_with(&self, other: &AABB) -> bool {
                let mut tmin = f32::NEG_INFINITY;
                let mut tmax = f32::INFINITY;

                let bounds = [
                    (other.min.x as f32, other.max.x as f32),
                    (other.min.y as f32, other.max.y as f32),
                    (other.min.z as f32, other.max.z as f32),
                ];

                for axis in 0..3 {
                    let t1 = (bounds[axis].0 - self.origin[axis]) * self.inv_dir[axis];
                    let t2 = (bounds[axis].1 - self.origin[axis]) * self.inv_dir[axis];
                    let (t1, t2) = if t1 < t2 { (t1, t2) } else { (t2, t1) };
                    tmin = tmin.max(t1);
                    tmax = tmax.min(t2);
                    if tmin > tmax {
                        return false;
                    }
                }

                tmax >= 0.0
            }
        }

        #[test]
        fn ray_box_intersection_works() {
            let r#box = AABB::new(-5, -5, -5, 5, 5, 5);
            let ray_inside = Ray3::new([0., 0., 0.], [0.1, 0.1, 1.]);
            let ray_outside = Ray3::new([20., 0., 0.], [1., 0.1, 0.1]);
            assert!(ray_inside.intersects_with(&r#box));
            assert!(!ray_outside.intersects_with(&r#box));
        }

        #[test]
        fn tree_ray_does_intersect() {
            let tree = build_test_tree();
            let ray = Ray3::new([1., 8., -10.], [1., 0.1, 1.]);
            let results = tree.intersect_generic(&ray);
            assert_eq!(results.len(), 1);
            assert!(results.contains(&4000));
        }
    }
}
