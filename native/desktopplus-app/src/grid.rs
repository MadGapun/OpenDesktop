//! The grid for arranged panels: the saved choices and the calculation of the
//! cells. Nothing here needs a window, so every case can be tested directly.
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;
use windows_sys::Win32::Foundation::RECT;

pub const GAPS: RangeInclusive<i32> = 0..=100;
pub const WIDTHS: RangeInclusive<i32> = 220..=1200;
pub const COLUMNS: usize = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Corner {
    TopLeft,
    BottomLeft,
    BottomRight,
    #[default]
    #[serde(other)]
    TopRight,
}
impl Corner {
    pub const ALL: [Self; 4] = [
        Self::TopRight,
        Self::TopLeft,
        Self::BottomRight,
        Self::BottomLeft,
    ];
    pub fn caption(self) -> &'static str {
        match self {
            Self::TopRight => "Top right",
            Self::TopLeft => "Top left",
            Self::BottomRight => "Bottom right",
            Self::BottomLeft => "Bottom left",
        }
    }
    fn right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }
    fn bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }
}

/// Where a panel was before the panels were arranged.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Earlier {
    pub panel_id: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub is_collapsed: bool,
}

/// What the page "Arrange panels" saves. Sizes are for a scaling of 100 %.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Grid {
    pub fold: bool,
    pub gap: i32,
    pub panel_width: i32,
    /// 0 stands for as many as needed.
    pub columns: usize,
    /// Fills rows instead of columns.
    pub beside: bool,
    pub corner: Corner,
    /// Whether arranging also keeps the grid afterwards.
    pub keep: bool,
    /// The grid is being kept right now.
    pub active: bool,
    /// Panel IDs in the order of the cells. Hidden panels stay in it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<Earlier>,
}
impl Default for Grid {
    fn default() -> Self {
        Self {
            fold: true,
            gap: 8,
            panel_width: 300,
            columns: 0,
            beside: false,
            corner: Corner::default(),
            keep: true,
            active: false,
            order: Vec::new(),
            before: Vec::new(),
        }
    }
}
impl Grid {
    pub fn normalize(&mut self) {
        self.gap = self.gap.clamp(*GAPS.start(), *GAPS.end());
        self.panel_width = self.panel_width.clamp(*WIDTHS.start(), *WIDTHS.end());
        self.columns = self.columns.min(COLUMNS);
    }
    /// The same choices, but the panels are no longer kept in the grid.
    pub fn stopped(self) -> Self {
        Self {
            active: false,
            order: Vec::new(),
            before: Vec::new(),
            ..self
        }
    }
    /// The sizes in pixels of a monitor.
    pub fn shape(&self, dpi: u32) -> Shape {
        let scale = |value: i32| value * dpi.max(96) as i32 / 96;
        Shape {
            width: scale(self.panel_width),
            minimum: scale(*WIDTHS.start()),
            gap: scale(self.gap),
            columns: self.columns,
            beside: self.beside,
            corner: self.corner,
        }
    }
}

/// A grid in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub width: i32,
    /// Panels are narrowed down to this width before one is left out.
    pub minimum: i32,
    pub gap: i32,
    pub columns: usize,
    pub beside: bool,
    pub corner: Corner,
}

/// The column of each panel and its distance from the first cell.
type Slots = Vec<Option<(usize, i32)>>;

/// Fills one column after the other, with at most `most` panels in each.
fn below(heights: &[i32], room: i32, gap: i32, columns: usize, most: usize) -> Slots {
    let (mut column, mut offset, mut count) = (0, 0, 0);
    heights
        .iter()
        .map(|&height| {
            let full = |offset: i32, count: usize| count >= most || offset + height > room;
            if full(offset, count) && height <= room && column + 1 < columns {
                (column, offset, count) = (column + 1, 0, 0);
            }
            if full(offset, count) {
                return None;
            }
            let slot = (column, offset);
            offset += height + gap;
            count += 1;
            Some(slot)
        })
        .collect()
}
/// Puts each panel into the next column, or into the first one with room.
fn beside(heights: &[i32], room: i32, gap: i32, columns: usize) -> Slots {
    let mut offsets = vec![0; columns];
    let mut next = 0;
    heights
        .iter()
        .map(|&height| {
            let column = (0..columns)
                .map(|step| (next + step) % columns)
                .find(|&column| offsets[column] + height <= room)?;
            let slot = (column, offsets[column]);
            offsets[column] += height + gap;
            next = column + 1;
            Some(slot)
        })
        .collect()
}
fn placed(slots: &Slots) -> usize {
    slots.iter().flatten().count()
}

/// The cells for panels with these heights, in this order, inside the work area
/// of one monitor. Panels without a cell do not fit and stay where they are.
pub fn cells(work: RECT, heights: &[i32], shape: &Shape) -> Vec<Option<RECT>> {
    let (across, room) = (
        work.right - work.left - shape.gap,
        work.bottom - work.top - 2 * shape.gap,
    );
    let fitting = |width: i32| (across / (width + shape.gap).max(1)).max(0) as usize;
    // The width that lets this many columns fit, but never more than chosen.
    let width = |columns: usize| (across / columns as i32 - shape.gap).min(shape.width);
    let most = fitting(shape.minimum);
    if most == 0 || heights.is_empty() {
        return vec![None; heights.len()];
    }
    // More columns than fit at the chosen width need narrower panels.
    let candidates = if shape.columns > 0 {
        let columns = shape.columns.min(most);
        columns..=columns
    } else {
        fitting(shape.width).clamp(1, most)..=most
    };
    let mut best: Option<(Slots, i32)> = None;
    'search: for columns in candidates {
        // A fixed number of columns is filled evenly as long as there is room.
        let rows = if shape.columns > 0 && !shape.beside {
            heights.len().div_ceil(columns)
        } else {
            heights.len()
        };
        for rows in rows..=heights.len() {
            let slots = if shape.beside {
                beside(heights, room, shape.gap, columns)
            } else {
                below(heights, room, shape.gap, columns, rows)
            };
            if best
                .as_ref()
                .is_none_or(|(best, _)| placed(&slots) > placed(best))
            {
                let complete = placed(&slots) == heights.len();
                best = Some((slots, width(columns)));
                if complete {
                    break 'search;
                }
            }
        }
    }
    let (slots, width) = best.unwrap_or_default();
    slots
        .into_iter()
        .zip(heights)
        .map(|(slot, height)| {
            let (column, offset) = slot?;
            let x = shape.gap + column as i32 * (width + shape.gap);
            let y = shape.gap + offset;
            let left = if shape.corner.right() {
                work.right - x - width
            } else {
                work.left + x
            };
            let top = if shape.corner.bottom() {
                work.bottom - y - height
            } else {
                work.top + y
            };
            Some(RECT {
                left,
                top,
                right: left + width,
                bottom: top + height,
            })
        })
        .collect()
}

/// Where in the order a panel belongs that was dropped at `place`: before the
/// other panel with this index, or at the end.
pub fn nearest(work: RECT, others: &[i32], height: i32, place: (i32, i32), shape: &Shape) -> usize {
    (0..=others.len())
        .filter_map(|index| {
            let mut heights = others.to_vec();
            heights.insert(index, height);
            let cell = cells(work, &heights, shape)[index]?;
            let (x, y) = (
                i64::from(cell.left - place.0),
                i64::from(cell.top - place.1),
            );
            Some((x * x + y * y, index))
        })
        .min()
        .map_or(others.len(), |(_, index)| index)
}

/// Orders panels that were placed by hand the way the grid is filled.
pub fn reading_order(places: &[RECT], shape: &Shape) -> Vec<usize> {
    let key = |place: &RECT| {
        let x = if shape.corner.right() {
            -place.right
        } else {
            place.left
        };
        let y = if shape.corner.bottom() {
            -place.bottom
        } else {
            place.top
        };
        // Panels that are only roughly aligned still count as one column or row.
        if shape.beside {
            (y.div_euclid((shape.minimum / 5).max(1)), x)
        } else {
            (x.div_euclid((shape.minimum / 2).max(1)), y)
        }
    };
    let mut order: Vec<_> = (0..places.len()).collect();
    order.sort_by_key(|&index| key(&places[index]));
    order
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
