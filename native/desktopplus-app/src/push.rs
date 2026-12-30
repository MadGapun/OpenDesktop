//! Which panels make room when the one above them opens, and how far they move.
use crate::snap::Area;

/// A panel in its own place, before anything has pushed it.
pub struct Panel {
    /// Where it is folded. An open panel has such a place, too.
    pub folded: Area,
    pub monitor: usize,
    /// An open panel that covers the ones below instead of pushing them.
    pub covers: bool,
    /// The gap that the grid leaves below a panel, 0 without one.
    pub gap: i32,
}

/// How far each panel moves down. A panel makes room if it lies directly below another
/// one, as snapping or the grid leaves it, and the panels below it move along. `lower_edge` tells
/// where a panel ends after it was moved that far. Without room for it on the screen it
/// returns nothing, and the panel stays where it is.
pub fn distances(
    panels: &[Panel],
    tolerance: i32,
    lower_edge: impl Fn(usize, i32) -> Option<i32>,
) -> Vec<i32> {
    let mut order: Vec<_> = (0..panels.len()).collect();
    order.sort_by_key(|index| panels[*index].folded.1);
    let mut distances = vec![0; panels.len()];
    // What a panel passes on to the ones directly below it.
    let mut pushes = vec![0; panels.len()];
    for (position, &index) in order.iter().enumerate() {
        let panel = &panels[index];
        let wanted = order[..position]
            .iter()
            .filter(|above| directly_below(panel, &panels[**above], tolerance))
            .map(|above| pushes[*above])
            .max()
            .unwrap_or(0);
        let edge = lower_edge(index, wanted);
        if edge.is_some() {
            distances[index] = wanted;
        }
        let edge = edge.or_else(|| lower_edge(index, 0));
        pushes[index] = match edge {
            Some(edge) if !panel.covers => (edge - panel.folded.3).max(0),
            _ => distances[index],
        };
    }
    distances
}
fn directly_below(panel: &Panel, above: &Panel, tolerance: i32) -> bool {
    let (lower, upper) = (panel.folded, above.folded);
    panel.monitor == above.monitor
        && [0, above.gap]
            .iter()
            .any(|gap| (lower.1 - upper.3 - gap).abs() <= tolerance)
        && lower.0 < upper.2
        && upper.0 < lower.2
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE: i32 = 48;
    const SCREEN: i32 = 1040;
    /// Left, top, height and whether it covers the panels below.
    type Sample = (i32, i32, i32, bool);
    fn moved(samples: &[Sample]) -> Vec<i32> {
        moved_in_grid(samples, 0)
    }
    fn moved_in_grid(samples: &[Sample], gap: i32) -> Vec<i32> {
        let panels: Vec<_> = samples
            .iter()
            .map(|(left, top, _, covers)| Panel {
                folded: (*left, *top, left + 300, top + TITLE),
                monitor: 1,
                covers: *covers,
                gap,
            })
            .collect();
        distances(&panels, 2, |index, distance| {
            let edge = samples[index].1 + samples[index].2 + distance;
            (distance == 0 || edge <= SCREEN).then_some(edge)
        })
    }
    fn folded(left: i32, top: i32) -> Sample {
        (left, top, TITLE, false)
    }
    #[test]
    fn a_whole_chain_makes_room_and_comes_back() {
        let chain = |height| {
            moved(&[
                (0, 100, height, false),
                folded(0, 148),
                folded(100, 196),
                folded(0, 244),
            ])
        };
        assert_eq!(chain(300), [0, 252, 252, 252]);
        assert_eq!(chain(TITLE), [0; 4]);
    }
    #[test]
    fn only_panels_that_touch_are_pushed() {
        let open = (0, 100, 300, false);
        // With a gap, beside it, above it or somewhere under the open panel.
        for other in [
            folded(0, 160),
            folded(300, 148),
            folded(0, 52),
            folded(0, 230),
        ] {
            assert_eq!(moved(&[open, other]), [0, 0]);
        }
        // Shifted sideways it still lies below. Rounding may leave a pixel.
        assert_eq!(moved(&[open, folded(299, 148)]), [0, 252]);
        assert_eq!(moved(&[open, folded(0, 149)]), [0, 252]);
        // The order in the settings does not matter.
        assert_eq!(moved(&[folded(0, 148), open]), [252, 0]);
    }
    #[test]
    fn panels_in_a_grid_make_room_across_its_gap() {
        let column = [
            (0, 100, 300, false),
            folded(0, 156),
            folded(0, 212),
            // The next column.
            folded(308, 156),
        ];
        assert_eq!(moved_in_grid(&column, 8), [0, 252, 252, 0]);
        assert_eq!(moved(&column), [0; 4]);
        // Snapped panels still touch. Any other distance does not count.
        let open = (0, 100, 300, false);
        assert_eq!(moved_in_grid(&[open, folded(0, 148)], 8), [0, 252]);
        assert_eq!(moved_in_grid(&[open, folded(0, 152)], 8), [0, 0]);
        assert_eq!(moved_in_grid(&[open, folded(0, 164)], 8), [0, 0]);
    }
    #[test]
    fn several_open_panels_add_up_and_keep_their_height() {
        assert_eq!(
            moved(&[
                (0, 100, 300, false),
                (0, 148, 200, false),
                folded(0, 196),
                folded(0, 244),
            ]),
            [0, 252, 404, 404]
        );
    }
    #[test]
    fn a_panel_can_cover_the_ones_below_and_still_move_itself() {
        assert_eq!(moved(&[(0, 100, 300, true), folded(0, 148)]), [0, 0]);
        // The one in the middle moves, but its own height is not passed on.
        assert_eq!(
            moved(&[(0, 100, 300, false), (0, 148, 200, true), folded(0, 196)]),
            [0, 252, 252]
        );
    }
    #[test]
    fn panels_without_room_stay_where_they_are() {
        // Two titles still fit below the open panel, the third one does not.
        let chain = [
            (0, 700, 244, false),
            folded(0, 748),
            folded(0, 796),
            folded(0, 844),
        ];
        assert_eq!(moved(&chain), [0, 196, 196, 0]);
        // An open one needs room for its whole height. Without it, it only goes on
        // pushing the ones below, as before.
        let chain = [
            (0, 100, 600, false),
            (0, 148, 400, false),
            folded(0, 196),
            folded(0, 244),
        ];
        assert_eq!(moved(&chain), [0, 0, 352, 352]);
    }
    #[test]
    fn other_monitors_are_not_affected() {
        let mut panels = vec![
            Panel {
                folded: (0, 100, 300, 148),
                monitor: 1,
                covers: false,
                gap: 0,
            },
            Panel {
                folded: (0, 148, 300, 196),
                monitor: 1,
                covers: false,
                gap: 0,
            },
        ];
        let edge = |index: usize, distance: i32| Some([400, 196][index] + distance);
        assert_eq!(distances(&panels, 2, edge), [0, 252]);
        panels[1].monitor = 2;
        assert_eq!(distances(&panels, 2, edge), [0, 0]);
    }
}
