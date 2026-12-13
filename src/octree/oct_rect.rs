use crate::octree::centered_aabb::CenteredAABB;
use crate::octree::AABB;

/// A rectangular prism describing the extents of the OctTree.
/// Only the tree node stores its extents; bounding boxes for sub-nodes are computed on the fly.
#[derive(Debug, Copy, Clone)]
pub struct OctRect {
    l: i32,
    t: i32,
    f: i32,
    hx: i32,
    hy: i32,
    hz: i32,
}

impl OctRect {
    pub fn new(left: i32, top: i32, front: i32, width: i32, height: i32, depth: i32) -> Self {
        Self {
            l: left,
            t: top,
            f: front,
            hx: width,
            hy: height,
            hz: depth,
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

        is_inside(rect.min.x, rect.max.x, self.l, self.hx)
            && is_inside(rect.min.y, rect.max.y, self.t, self.hy)
            && is_inside(rect.min.z, rect.max.z, self.f, self.hz)
    }
}

impl Default for OctRect {
    fn default() -> Self {
        OctRect {
            l: i32::MIN >> 1,
            t: i32::MIN >> 1,
            f: i32::MIN >> 1,
            hx: i32::MAX,
            hy: i32::MAX,
            hz: i32::MAX,
        }
    }
}

impl From<OctRect> for AABB {
    #[inline]
    fn from(val: OctRect) -> Self {
        AABB::new(
            val.l,
            val.t,
            val.f,
            val.l + val.hx,
            val.t + val.hy,
            val.f + val.hz,
        )
    }
}

impl From<OctRect> for CenteredAABB {
    #[inline]
    fn from(val: OctRect) -> Self {
        CenteredAABB::from_ltfwhd(val.l, val.t, val.f, val.hx, val.hy, val.hz)
    }
}

impl From<&OctRect> for CenteredAABB {
    #[inline]
    fn from(val: &OctRect) -> Self {
        CenteredAABB::from_ltfwhd(val.l, val.t, val.f, val.hx, val.hy, val.hz)
    }
}
