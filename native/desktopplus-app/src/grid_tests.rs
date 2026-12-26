use super::*;

const FOLDED: i32 = 48;
fn work(width: i32, height: i32) -> RECT {
    RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    }
}
fn shape(columns: usize, beside: bool, corner: Corner) -> Shape {
    Grid {
        columns,
        beside,
        corner,
        ..Grid::default()
    }
    .shape(96)
}
fn places(cells: &[Option<RECT>]) -> Vec<(i32, i32)> {
    cells
        .iter()
        .map(|cell| cell.map_or((-1, -1), |cell| (cell.left, cell.top)))
        .collect()
}
/// Cells lie inside the work area and keep the gap between each other.
fn check(work: RECT, cells: &[Option<RECT>], gap: i32) {
    let cells: Vec<_> = cells.iter().flatten().collect();
    for (index, a) in cells.iter().enumerate() {
        assert!(a.left >= work.left + gap && a.right <= work.right - gap);
        assert!(a.top >= work.top + gap && a.bottom <= work.bottom - gap);
        assert_eq!(a.right - a.left, cells[0].right - cells[0].left);
        for b in &cells[..index] {
            assert!(
                a.left >= b.right + gap
                    || b.left >= a.right + gap
                    || a.top >= b.bottom + gap
                    || b.top >= a.bottom + gap
            );
        }
    }
}

#[test]
fn one_column_keeps_the_same_gap_everywhere() {
    let result = cells(
        work(1920, 1040),
        &[FOLDED; 3],
        &shape(1, false, Corner::TopLeft),
    );
    assert_eq!(places(&result), [(8, 8), (8, 64), (8, 120)]);
    assert_eq!(result[0].unwrap().right, 308);
}
#[test]
fn several_columns_are_filled_downwards_or_sideways() {
    let area = work(1920, 1040);
    let below = cells(area, &[FOLDED; 5], &shape(2, false, Corner::TopLeft));
    assert_eq!(
        places(&below),
        [(8, 8), (8, 64), (8, 120), (316, 8), (316, 64)]
    );
    let beside = cells(area, &[FOLDED; 5], &shape(2, true, Corner::TopLeft));
    assert_eq!(
        places(&beside),
        [(8, 8), (316, 8), (8, 64), (316, 64), (8, 120)]
    );
}
#[test]
fn as_many_columns_as_needed_are_used() {
    // Four folded panels fit below each other.
    let area = work(1920, 240);
    let below = cells(area, &[FOLDED; 6], &shape(0, false, Corner::TopLeft));
    assert_eq!(
        places(&below),
        [(8, 8), (8, 64), (8, 120), (8, 176), (316, 8), (316, 64)]
    );
    let beside = cells(area, &[FOLDED; 7], &shape(0, true, Corner::TopLeft));
    assert_eq!(places(&beside)[5..], [(1548, 8), (8, 64)]);
}
#[test]
fn all_four_corners_can_be_the_start() {
    let area = RECT {
        left: -1920,
        top: 100,
        right: 0,
        bottom: 1140,
    };
    for (corner, first, second) in [
        (Corner::TopLeft, (-1912, 108), (-1604, 108)),
        (Corner::TopRight, (-308, 108), (-616, 108)),
        (Corner::BottomLeft, (-1912, 1084), (-1604, 1084)),
        (Corner::BottomRight, (-308, 1084), (-616, 1084)),
    ] {
        let result = cells(area, &[FOLDED; 2], &shape(0, true, corner));
        assert_eq!(places(&result), [first, second], "{corner:?}");
    }
}
#[test]
fn without_a_gap_panels_touch_but_do_not_overlap() {
    let grid = Grid {
        gap: 0,
        ..Grid::default()
    };
    let result = cells(work(600, 96), &[FOLDED; 4], &grid.shape(96));
    assert_eq!(places(&result), [(300, 0), (300, 48), (0, 0), (0, 48)]);
    check(work(600, 96), &result, 0);
}
#[test]
fn panels_become_narrower_before_one_is_left_out() {
    // Two rows and room for two columns of 300, or three of 234.
    let area = work(734, 120);
    let result = cells(area, &[FOLDED; 5], &shape(0, false, Corner::TopLeft));
    assert_eq!(placed_cells(&result), 5);
    assert_eq!(result[0].unwrap().right - result[0].unwrap().left, 234);
    check(area, &result, 8);
    // With four panels nothing has to change.
    let result = cells(area, &[FOLDED; 4], &shape(0, false, Corner::TopLeft));
    assert_eq!(result[0].unwrap().right - result[0].unwrap().left, 300);
}
#[test]
fn panels_without_room_get_no_cell() {
    let area = work(734, 120);
    let result = cells(area, &[FOLDED; 9], &shape(0, false, Corner::TopLeft));
    assert_eq!(placed_cells(&result), 6);
    assert!(result[6..].iter().all(Option::is_none));
    check(area, &result, 8);
    // One that is too tall does not keep the others out.
    let result = cells(area, &[400, FOLDED], &shape(1, false, Corner::TopLeft));
    assert_eq!(places(&result), [(-1, -1), (8, 8)]);
    for tiny in [work(200, 600), work(0, 0)] {
        let result = cells(tiny, &[FOLDED; 2], &shape(0, false, Corner::TopLeft));
        assert!(result.iter().all(Option::is_none));
    }
}
#[test]
fn open_and_folded_panels_never_overlap_at_any_scaling() {
    for dpi in [96, 120, 144, 192] {
        let scale = |value: i32| value * dpi as i32 / 96;
        for (width, height) in [(1366, 720), (1920, 1032), (3840, 2088), (820, 460)] {
            for columns in [0, 1, 3, 12] {
                for beside in [false, true] {
                    for corner in Corner::ALL {
                        for gap in [0, 8, 100] {
                            for panel_width in [220, 300, 1200] {
                                let grid = Grid {
                                    gap,
                                    panel_width,
                                    columns,
                                    beside,
                                    corner,
                                    ..Grid::default()
                                };
                                let heights: Vec<_> = (0..14)
                                    .map(|i| scale([48, 400, 48, 220, 700][i % 5]))
                                    .collect();
                                let area = work(width, height);
                                let result = cells(area, &heights, &grid.shape(dpi));
                                check(area, &result, scale(gap));
                                for (cell, height) in result.iter().zip(&heights) {
                                    let Some(cell) = cell else { continue };
                                    assert_eq!(cell.bottom - cell.top, *height);
                                    assert!(cell.right - cell.left >= scale(220));
                                    assert!(cell.right - cell.left <= scale(panel_width));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn a_dropped_panel_takes_the_nearest_cell() {
    let area = work(1920, 1040);
    let shape = shape(2, false, Corner::TopLeft);
    let others = [FOLDED; 3];
    for (place, index) in [((20, 0), 0), ((30, 70), 1), ((330, 20), 2), ((900, 900), 3)] {
        assert_eq!(nearest(area, &others, FOLDED, place, &shape), index);
    }
    assert_eq!(nearest(area, &[], FOLDED, (500, 500), &shape), 0);
}
#[test]
fn cells_read_back_in_the_order_they_were_filled() {
    for beside in [false, true] {
        for corner in Corner::ALL {
            let shape = shape(3, beside, corner);
            let cells = cells(work(1920, 1040), &[FOLDED; 11], &shape);
            let cells: Vec<_> = cells.into_iter().flatten().collect();
            assert_eq!(
                reading_order(&cells, &shape),
                (0..11).collect::<Vec<_>>(),
                "{corner:?} {beside}"
            );
        }
    }
}
#[test]
fn unknown_and_damaged_choices_become_usable_ones() {
    let mut grid: Grid = serde_json::from_value(serde_json::json!({
        "Gap": -5, "PanelWidth": 9000, "Columns": 99, "Corner": "Middle"
    }))
    .unwrap();
    grid.normalize();
    assert_eq!((grid.gap, grid.panel_width, grid.columns), (0, 1200, 12));
    assert_eq!(grid.corner, Corner::TopRight);
    assert!(grid.fold && grid.keep && !grid.active);
}
fn placed_cells(cells: &[Option<RECT>]) -> usize {
    cells.iter().flatten().count()
}
