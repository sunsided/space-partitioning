use crate::quadtree::aabb::AABB;
use crate::quadtree::centered_aabb::CenteredAABB;

/// A rectangle describing the extents of the QuadTree.
///
/// # Remarks
/// Only the tree node stores its extents. Bounding boxes for sub-nodes are computed on the fly.
#[derive(Debug, Copy, Clone)]
pub struct QuadRect {
    l: i32,
    t: i32,
    hx: i32,
    hy: i32,
}

impl QuadRect {
    pub fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self {
            l: left,
            t: top,
            hx: width,
            hy: height,
        }
    }

    /// Tests whether `rect` lies entirely within these bounds. Touching the edges is allowed.
    #[inline]
    pub fn contains(&self, rect: &AABB) -> bool {
        let is_inside = |min: i32, max: i32, start: i32, size: i32| {
            // The end can exceed the i32 range.
            let end = i64::from(start) + i64::from(size);
            min >= start && i64::from(max) <= end
        };

        is_inside(rect.tl.x, rect.br.x, self.l, self.hx)
            && is_inside(rect.tl.y, rect.br.y, self.t, self.hy)
    }
}

impl Default for QuadRect {
    fn default() -> Self {
        QuadRect {
            l: i32::MIN >> 1,
            t: i32::MIN >> 1,
            hx: i32::MAX,
            hy: i32::MAX,
        }
    }
}

impl From<QuadRect> for AABB {
    #[inline]
    fn from(val: QuadRect) -> Self {
        AABB::new(val.l, val.t, val.l + val.hx, val.t + val.hy)
    }
}

impl From<QuadRect> for CenteredAABB {
    #[inline]
    fn from(val: QuadRect) -> Self {
        CenteredAABB::from_ltwh(val.l, val.t, val.hx, val.hy)
    }
}

impl From<&QuadRect> for CenteredAABB {
    #[inline]
    fn from(val: &QuadRect) -> Self {
        CenteredAABB::from_ltwh(val.l, val.t, val.hx, val.hy)
    }
}
