//! Where a dragged panel snaps to: the edges of the screen and other panels.

/// Left, top, right and bottom.
pub type Area = (i32, i32, i32, i32);

/// Moves an area to the nearest edges within `reach`, on each axis on its own. Panels
/// count when the dragged one is beside, above or below them. It then touches them or
/// lines up with their edges. The size never changes.
pub fn snap(dragged: Area, work: Area, others: &[Area], reach: i32) -> Area {
    let (left, top, right, bottom) = dragged;
    let near = |a: (i32, i32), b: (i32, i32)| a.0 <= b.1 + reach && b.0 <= a.1 + reach;
    let mut across = vec![work.0 - left, work.2 - right];
    let mut down = vec![work.1 - top, work.3 - bottom];
    for other in others {
        if !near((left, right), (other.0, other.2)) || !near((top, bottom), (other.1, other.3)) {
            continue;
        }
        across.extend([
            other.2 - left,
            other.0 - right,
            other.0 - left,
            other.2 - right,
        ]);
        down.extend([
            other.3 - top,
            other.1 - bottom,
            other.1 - top,
            other.3 - bottom,
        ]);
    }
    let nearest = |distances: Vec<i32>| {
        distances
            .into_iter()
            .filter(|distance| distance.abs() <= reach)
            .min_by_key(|distance| distance.abs())
            .unwrap_or(0)
    };
    let (x, y) = (nearest(across), nearest(down));
    (left + x, top + y, right + x, bottom + y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Area = (0, 0, 1920, 1040);
    fn at(x: i32, y: i32) -> Area {
        (x, y, x + 300, y + 48)
    }
    fn place(x: i32, y: i32, others: &[Area]) -> (i32, i32) {
        let area = snap(at(x, y), WORK, others, 12);
        assert_eq!((area.2 - area.0, area.3 - area.1), (300, 48));
        (area.0, area.1)
    }
    #[test]
    fn edges_of_the_screen_attract_only_nearby_panels() {
        assert_eq!(place(9, 500, &[]), (0, 500));
        assert_eq!(place(-9, 7, &[]), (0, 0));
        assert_eq!(place(1610, 1000, &[]), (1620, 992));
        assert_eq!(place(13, 500, &[]), (13, 500));
        // Also on a monitor to the left of the main one.
        let left = (-1920, 0, 0, 1040);
        assert_eq!(snap(at(-1915, 300), left, &[], 12).0, -1920);
    }
    #[test]
    fn panels_touch_each_other_and_line_up() {
        let other = [at(600, 400)];
        // Below and above, with the same left edge.
        assert_eq!(place(607, 455, &other), (600, 448));
        assert_eq!(place(595, 345, &other), (600, 352));
        // Beside each other, with the same upper edge.
        assert_eq!(place(908, 404, &other), (900, 400));
        assert_eq!(place(292, 395, &other), (300, 400));
        // Below, but shifted: only the vertical place changes.
        assert_eq!(place(700, 455, &other), (700, 448));
        // A panel somewhere else does not matter, even with the same left edge.
        assert_eq!(place(607, 700, &other), (607, 700));
    }
    #[test]
    fn the_nearest_edge_wins() {
        let others = [at(600, 400), (600, 460, 900, 700)];
        assert_eq!(place(600, 442, &others).1, 448);
        assert_eq!(place(4, 100, &[(0, 148, 310, 200)]), (0, 100));
    }
}
