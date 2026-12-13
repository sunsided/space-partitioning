mod aabb;
mod centered_aabb;
mod node;
mod node_data;
mod node_info;
mod node_list;
mod point;
mod quad_rect;
mod quadrants;
#[allow(clippy::module_inception)]
mod quadtree;
mod quadtree_element;

pub use crate::insert_error::InsertError;
pub use aabb::AABB;
pub use node_info::NodeInfo;
pub use point::Point;
pub use quad_rect::QuadRect;
pub use quadtree::{ElementIdType, QuadTree, QuadTreeElement};

#[cfg(test)]
mod test {
    use super::*;
    use crate::quadtree::quadtree::build_test_tree;

    #[test]
    fn generic_queries_leave_no_gaps_in_odd_sized_worlds() {
        /// A plane perpendicular to the X axis.
        struct Plane(f32);

        impl crate::intersections::IntersectsWith<AABB> for Plane {
            fn intersects_with(&self, other: &AABB) -> bool {
                other.tl.x as f32 <= self.0 && self.0 <= other.br.x as f32
            }
        }

        for size in [99, 100, 101, 127, 128, 129] {
            let mut tree = QuadTree::new(QuadRect::new(0, 0, size, size), 8, 1, 1);
            for i in 0..size {
                tree.insert(QuadTreeElement::new(i, AABB::new(i, i, i + 1, i + 1)))
                    .expect("element is within bounds");
            }

            for i in 0..size {
                assert_eq!(tree.intersect_generic(&Plane(i as f32 + 0.5)), [i]);
            }
        }
    }

    #[test]
    fn insert_rejects_distant_elements() {
        let mut tree = QuadTree::default();
        let (min, max) = (i32::MAX - 1, i32::MAX);
        let element = QuadTreeElement::new(0, AABB::new(min, min, max, max));
        assert!(matches!(
            tree.insert(element),
            Err(InsertError::OutOfBounds)
        ));
    }

    #[test]
    fn insert_rejects_protruding_elements() {
        let mut tree = QuadTree::new(QuadRect::new(0, 0, 16, 16), 4, 1, 1);
        for rect in [
            AABB::new(-1, 0, 1, 1),
            AABB::new(15, 0, 17, 1),
            AABB::new(0, -1, 1, 1),
            AABB::new(0, 15, 1, 17),
        ] {
            let result = tree.insert(QuadTreeElement::new(0, rect));
            assert!(matches!(result, Err(InsertError::OutOfBounds)));
        }

        // Elements may touch the edges.
        let rect = AABB::new(0, 0, 16, 16);
        assert!(tree.insert(QuadTreeElement::new(0, rect)).is_ok());
        assert_eq!(tree.collect_ids(), [0]);
    }

    #[test]
    fn huge_smallest_cell_size_prevents_splitting() {
        let mut tree = QuadTree::new(QuadRect::new(0, 0, 16, 16), 4, 1, u32::MAX);
        for i in 0..16 {
            tree.insert(QuadTreeElement::new(i, AABB::new(i, i, i + 1, i + 1)))
                .expect("element is within bounds");
        }

        let mut leaves = 0;
        tree.visit_leaves(|_| leaves += 1);
        assert_eq!(leaves, 1);
    }

    #[test]
    fn worlds_can_span_the_coordinate_range() {
        let (min, max) = (i32::MAX - 1, i32::MAX);
        let mut tree = QuadTree::new(QuadRect::new(0, 0, max, max), 40, 1, 1);
        for (id, (a, b)) in [(0, 1), (2, 3), (min, max)].into_iter().enumerate() {
            let rect = AABB::new(a, a, b, b);
            tree.insert(QuadTreeElement::new(id, rect))
                .expect("element is within bounds");
        }

        let corner = AABB::new(min, min, max, max);
        assert_eq!(tree.intersect_generic(&corner), [2]);
    }

    #[test]
    fn cleanup_collapses_empty_trees_in_one_call() {
        let mut tree = QuadTree::new(QuadRect::new(0, 0, 128, 128), 8, 1, 1);
        let elements: Vec<_> = (0..128)
            .map(|i| QuadTreeElement::new(i, AABB::new(i, i, i + 1, i + 1)))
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
        let mut tree = QuadTree::default();
        tree.insert(QuadTreeElement::new(0, AABB::default()))
            .expect("insert should work");
        assert_eq!(tree.count_element_references(), 1);

        let inserted_ids = tree.collect_ids();
        assert_eq!(inserted_ids.len(), 1);
        assert!(inserted_ids.contains(&0));
    }

    #[test]
    fn insert_twice_works() {
        let mut tree = QuadTree::default();
        let count = 2i32;
        for id in 0..count {
            tree.insert(QuadTreeElement::new(
                id,
                AABB::new(-id, -id, id + 1, id + 1),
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
    fn insert_a_lot_works() {
        let mut tree = QuadTree::new(QuadRect::new(-16, -16, 32, 32), 8, 1, 1);
        let count = 1024i32;
        let mut x = -16;
        let mut y = -16;
        for id in 0..count {
            tree.insert(QuadTreeElement::new(id, AABB::new(x, y, x + 1, y + 1)))
                .expect("insert should work");
            x += 1;
            if x == 16 {
                x = -16;
                y += 1;
            }
        }
        let inserted_ids = tree.collect_ids();
        assert_eq!(inserted_ids.len(), count as usize);
    }

    #[test]
    fn intersect_aabb_works() {
        let tree = build_test_tree();

        // Select the top-left quadrant
        let quadrant_tl = AABB::new(-17, -17, 0, 0);

        // Perform the actual intersection.
        let results = tree.intersect_aabb(&quadrant_tl);
        assert_eq!(results.len(), 2);
        assert!(results.contains(&1000));
        assert!(!results.contains(&1001));
        assert!(results.contains(&5000));
    }

    #[test]
    fn intersect_generic_works() {
        let tree = build_test_tree();

        // Select the top-left quadrant
        let quadrant_tl = AABB::new(-17, -17, 0, 0);

        // Perform the actual intersection.
        let results = tree.intersect_generic(&quadrant_tl);
        assert_eq!(results.len(), 2);
        assert!(results.contains(&1000));
        assert!(!results.contains(&1001));
        assert!(results.contains(&5000));
    }

    #[test]
    fn erase_last_works() {
        let mut tree = build_test_tree();

        // Erase the last-inserted node.
        assert!(tree.remove(&QuadTreeElement::new(5000, AABB::new(-5, -5, 5, 5))));
        assert_eq!(tree.collect_ids().len(), 5);
        assert_eq!(tree.count_element_references(), 5);

        // Since there are still populated child nodes, cleanup doesn't do anything.
        assert!(!tree.cleanup());
    }

    #[test]
    fn erase_first_works() {
        let mut tree = build_test_tree();

        // Erase the first-inserted node.
        assert!(tree.remove(&QuadTreeElement::new(1000, AABB::new(-15, -15, -5, -5))));
        assert_eq!(tree.collect_ids().len(), 5);
        assert_eq!(tree.count_element_references(), 5);

        // Since there are still populated child nodes, cleanup doesn't do anything.
        assert!(!tree.cleanup());
    }

    mod ray_box {
        use super::*;
        use crate::intersections::IntersectsWith;

        struct Ray {
            x: f32,
            y: f32,
            inv_dx: f32,
            inv_dy: f32,
        }

        impl Ray {
            fn new(x: f32, y: f32, dx: f32, dy: f32) -> Ray {
                Ray {
                    x,
                    y,
                    inv_dx: 1.0 / dx,
                    inv_dy: 1.0 / dy,
                }
            }
        }

        impl IntersectsWith<AABB> for Ray {
            fn intersects_with(&self, other: &AABB) -> bool {
                // https://gamedev.stackexchange.com/a/18459/10433

                let t1 = (other.tl.x as f32 - self.x) * self.inv_dx;
                let t2 = (other.br.x as f32 - self.x) * self.inv_dx;
                let t3 = (other.br.y as f32 - self.y) * self.inv_dy;
                let t4 = (other.tl.y as f32 - self.y) * self.inv_dy;

                let tmin = t1.min(t2).max(t3.min(t4));
                let tmax = t1.max(t2).min(t3.max(t4));

                // if tmax < 0, ray (line) is intersecting AABB, but the whole AABB is behind us
                // if tmin > tmax, ray doesn't intersect AABB
                if (tmax < 0.) | (tmin > tmax) {
                    return false;
                }

                return true;
            }
        }

        #[test]
        fn ray_box_intersection_works() {
            let r#box = AABB::new(-5, -5, 5, 5);
            let ray_in_box_pointing_up = Ray::new(0., 0., 0., 1.);
            let ray_on_left_pointing_right = Ray::new(-10., 0., 1., 0.);
            let ray_on_right_pointing_right = Ray::new(10., 0., 1., 0.);
            let ray_on_right_pointing_left = Ray::new(10., 0., -1., 0.);
            let ray_on_top_pointing_right = Ray::new(10., -10., 1., 0.);
            let ray_on_bottom_pointing_right = Ray::new(10., 10., 1., 0.);
            assert!(ray_in_box_pointing_up.intersects_with(&r#box));
            assert!(ray_on_left_pointing_right.intersects_with(&r#box));
            assert!(ray_on_right_pointing_left.intersects_with(&r#box));
            assert!(!ray_on_right_pointing_right.intersects_with(&r#box));
            assert!(!ray_on_top_pointing_right.intersects_with(&r#box));
            assert!(!ray_on_bottom_pointing_right.intersects_with(&r#box));

            let diagonal_ray = Ray::new(-10., 0., 1., 0.1);
            assert!(diagonal_ray.intersects_with(&r#box));
        }

        #[test]
        fn tree_ray_between_elements_does_not_intersect() {
            let tree = build_test_tree();
            let ray = Ray::new(1., 5., 1., 0.);
            let results = tree.intersect_generic(&ray);
            assert_eq!(results.len(), 0);
        }

        #[test]
        fn tree_ray_does_intersect() {
            let tree = build_test_tree();
            let ray = Ray::new(1., 8., 1., 0.);
            let results = tree.intersect_generic(&ray);
            assert_eq!(results.len(), 1);
            assert!(results.contains(&4000));
        }
    }
}
