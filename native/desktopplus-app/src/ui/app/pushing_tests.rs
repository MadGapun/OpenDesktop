use super::*;
use crate::ui::app::preferences::tests::Workspace;

const LEFT: i32 = 60;
const TOP: i32 = 60;
const OPEN: i32 = 250;

/// Three folded panels that are snapped below each other. Hidden windows of the
/// test program.
struct Chain {
    workspace: Workspace,
    panels: Vec<usize>,
    title: i32,
}
impl Chain {
    fn new(hover: bool) -> Self {
        unsafe {
            let class = wide(CLASS);
            RegisterClassW(&WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(window_proc),
                hInstance: GetModuleHandleW(null()),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            });
        }
        let mut workspace = Workspace::new();
        // Creates the windows without showing them on the desktop.
        workspace.0.hidden = true;
        let title = chrome::scale(workspace.0.main, PANEL_HEADER_HEIGHT);
        let mut chain = Self {
            workspace,
            panels: Vec::new(),
            title,
        };
        for index in 0..3 {
            chain.add(TOP + index * title, hover);
        }
        chain.app().capture_geometry();
        chain
    }
    fn app(&mut self) -> &mut App {
        &mut self.workspace.0
    }
    fn add(&mut self, top: i32, hover: bool) {
        let mut panel = Panel {
            panel_title: format!("Panel {}", self.panels.len()),
            panel_type: "List".into(),
            left: LEFT as f64,
            top: top as f64,
            width: 300.0,
            height: PANEL_HEADER_HEIGHT as f64,
            expanded_height: OPEN as f64,
            is_collapsed: true,
            ..Panel::default()
        };
        panel.normalize();
        panel_options::Options {
            hover,
            ..Default::default()
        }
        .write(&mut panel);
        self.app().settings.windows.push(panel.clone());
        self.app().open_panel(&panel).unwrap();
        let id = &panel.panel_id;
        let hwnd = *self
            .workspace
            .0
            .windows
            .iter()
            .find(|(_, window)| &window.id == id)
            .unwrap()
            .0;
        self.panels.push(hwnd);
    }
    fn open(&mut self, index: usize, open: bool) {
        let hwnd = self.panels[index];
        self.app().set_panel_collapsed(hwnd, !open);
    }
    fn click(&mut self, index: usize) {
        let hwnd = self.panels[index];
        self.app().event(Event::HeaderClick(hwnd, false)).unwrap();
    }
    /// Long after the last click.
    fn wait(&mut self) {
        for window in self.app().windows.values_mut() {
            window.clicked = None;
        }
        self.app().event(Event::Timer(PUSH_TIMER)).unwrap();
    }
    fn area(&self, index: usize) -> RECT {
        let hwnd = self.panels[index] as HWND;
        let mut area = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut area) };
        motion::destination(hwnd).unwrap_or(area)
    }
    fn tops(&self) -> Vec<i32> {
        (0..self.panels.len())
            .map(|index| self.area(index).top)
            .collect()
    }
    fn height(&self, index: usize) -> i32 {
        let area = self.area(index);
        area.bottom - area.top
    }
    fn move_to(&mut self, index: usize, left: i32, top: i32) {
        let hwnd = self.panels[index];
        motion::cancel_resize(hwnd as _);
        unsafe {
            SetWindowPos(
                hwnd as _,
                null_mut(),
                left,
                top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        self.app().event(Event::Geometry(hwnd)).unwrap();
    }
    /// The places without a push.
    fn own(&self) -> Vec<i32> {
        (0..self.panels.len() as i32)
            .map(|index| TOP + index * self.title)
            .collect()
    }
    fn saved(&mut self) -> Vec<i32> {
        self.app().capture_geometry();
        tops(&self.app().settings.windows)
    }
    /// How far an open panel pushes the ones below.
    fn growth(&self) -> i32 {
        OPEN - self.title
    }
}
fn tops(panels: &[Panel]) -> Vec<i32> {
    panels.iter().map(|panel| panel.top as i32).collect()
}

#[test]
fn opening_pushes_the_chain_and_folding_brings_it_back() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    chain.open(0, true);
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + growth]);
    assert_eq!(chain.height(1), chain.title);
    // Doing something else changes nothing.
    chain.app().changed();
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + growth]);
    // Several open panels add up, and one that is open keeps its height.
    chain.open(1, true);
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + 2 * growth]);
    chain.open(0, false);
    assert_eq!(chain.tops(), [own[0], own[1], own[2] + growth]);
    assert_eq!(chain.height(1), OPEN);
    chain.open(1, false);
    assert_eq!(chain.tops(), own);
    assert!(chain.app().windows.values().all(|w| w.pushed.is_none()));
}

#[test]
fn the_pushed_place_is_never_saved() {
    let mut chain = Chain::new(false);
    let own = chain.own();
    chain.app().settings.panel_places = vec![Default::default()];
    chain.app().use_displays();
    chain.open(0, true);
    assert_ne!(chain.tops(), own);
    // The settings, the places for these monitors and a saved layout.
    assert_eq!(chain.saved(), own);
    let settings = &chain.app().settings;
    let places = &settings.panel_places[0].panels;
    for (panel, top) in settings.windows.iter().zip(&own) {
        assert_eq!(places[&panel.panel_id].top as i32, *top);
    }
    chain.app().save_layout("Test".into());
    assert_eq!(tops(&chain.app().settings.layouts[0].panels), own);
    // Opening one of the pushed panels does not change that either.
    chain.open(1, true);
    assert_eq!(chain.saved(), own);
    chain.app().save_layout("Test".into());
    assert_eq!(tops(&chain.app().settings.layouts[0].panels), own);
    // On exit all panels go back before the last save.
    chain.app().fold_for_next_start();
    assert_eq!(chain.tops(), own);
    assert_eq!(tops(&chain.app().settings.windows), own);
    // The next start shows the same picture: the open panels push again.
    chain.app().reopen().unwrap();
    let ids: Vec<_> = chain
        .app()
        .settings
        .windows
        .iter()
        .map(|panel| panel.panel_id.clone())
        .collect();
    chain.panels = ids
        .iter()
        .map(|id| {
            let windows = &chain.workspace.0.windows;
            *windows.iter().find(|(_, w)| &w.id == id).unwrap().0
        })
        .collect();
    let growth = chain.growth();
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + 2 * growth]);
    assert_eq!(chain.saved(), own);
}

#[test]
fn unfolding_under_the_pointer_covers_but_a_click_pushes() {
    let mut chain = Chain::new(true);
    let (own, growth) = (chain.own(), chain.growth());
    let first = chain.panels[0];
    let area = chain.area(0);
    chain.app().hover_at(first, true, area);
    chain.app().changed();
    assert_eq!(chain.height(0), OPEN);
    assert_eq!(chain.tops(), own);
    chain.click(0);
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + growth]);
    chain.wait();
    chain.click(0);
    assert_eq!(chain.tops(), own);
}

#[test]
fn a_click_on_a_pushed_panel_opens_it_and_it_returns_after_the_double_click_time() {
    let mut chain = Chain::new(true);
    let (own, growth) = (chain.own(), chain.growth());
    chain.click(0);
    chain.wait();
    let area = chain.area(1);
    let second = chain.panels[1];
    chain.app().hover_at(second, true, area);
    chain.click(1);
    // The first panel folds. The clicked one stays for the second click.
    assert_eq!(chain.height(0), chain.title);
    assert_eq!(chain.area(1).top, own[1] + growth);
    assert_eq!(chain.saved(), own);
    chain.wait();
    assert_eq!(chain.tops(), [own[0], own[1], own[2] + growth]);
    assert_eq!(chain.height(1), OPEN);
    chain.click(1);
    chain.wait();
    assert_eq!(chain.tops(), own);
}

#[test]
fn a_panel_can_be_set_to_cover_the_ones_below() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    let set = |chain: &mut Chain, push| {
        let panel = &mut chain.app().settings.windows[0];
        let mut options = panel_options::Options::read(panel);
        options.push = push;
        options.write(panel);
        chain.app().changed();
    };
    set(&mut chain, false);
    chain.open(0, true);
    assert_eq!(chain.tops(), own);
    // The choice takes effect at once.
    set(&mut chain, true);
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + growth]);
    set(&mut chain, false);
    assert_eq!(chain.tops(), own);
}

#[test]
fn a_dragged_panel_keeps_its_new_place() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    chain.open(0, true);
    // A click or a new size is not a move.
    let second = chain.panels[1];
    motion::cancel_resize(second as _);
    assert!(!chain.app().was_moved(second));
    chain.app().event(Event::Geometry(second)).unwrap();
    assert_eq!(chain.area(1).top, own[1] + growth);
    chain.move_to(1, LEFT + 500, own[1] + 20);
    // The third one no longer hangs below the first.
    assert_eq!(chain.tops(), [own[0], own[1] + 20, own[2]]);
    chain.open(0, false);
    assert_eq!(chain.tops(), [own[0], own[1] + 20, own[2]]);
    assert_eq!(chain.area(1).left, LEFT + 500);
    assert_eq!(chain.saved(), [own[0], own[1] + 20, own[2]]);
}

#[test]
fn moving_hiding_or_removing_the_open_panel_brings_the_others_back() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    chain.open(0, true);
    chain.move_to(0, LEFT + 500, TOP);
    assert_eq!(chain.tops()[1..], own[1..]);
    chain.move_to(0, LEFT, TOP);
    assert_eq!(chain.tops()[1..], [own[1] + growth, own[2] + growth]);
    chain.app().settings.windows[0].is_hidden = true;
    chain.app().changed();
    assert_eq!(chain.tops()[1..], own[1..]);
    chain.app().settings.windows[0].is_hidden = false;
    chain.app().changed();
    assert_eq!(chain.tops()[1..], [own[1] + growth, own[2] + growth]);
    let first = chain.panels.remove(0);
    chain.app().settings.windows.remove(0);
    chain.app().windows.remove(&first);
    unsafe { DestroyWindow(first as _) };
    chain.app().changed();
    assert_eq!(chain.tops(), own[1..]);
}

#[test]
fn a_change_of_the_monitors_starts_from_the_own_places() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    let pushed = [own[0], own[1] + growth, own[2] + growth];
    chain.open(0, true);
    for hwnd in chain.panels.clone() {
        motion::cancel_resize(hwnd as _);
    }
    // While the monitors change nothing is noted, even if Windows moves a panel.
    chain.app().displays_changing = true;
    unsafe {
        SetWindowPos(
            chain.panels[2] as _,
            null_mut(),
            5,
            5,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    chain.app().changed();
    assert_eq!(chain.saved(), own);
    chain.app().arrange_displays();
    assert_eq!(chain.tops(), pushed);
    assert_eq!(chain.saved(), own);
}

/// Arranges the chain in one column, with the default gap.
fn arrange(chain: &mut Chain, grid: Grid) -> Vec<i32> {
    chain.app().settings.grid = Some(Grid { columns: 1, ..grid });
    assert_eq!(chain.app().arrange_panels(), Ok(0));
    look(chain);
    let cells = chain.tops();
    assert!(cells[1] > cells[0] + chain.title, "there is a gap");
    cells
}
/// What the grid does shortly after every change.
fn look(chain: &mut Chain) {
    chain.app().event(Event::Timer(GRID_TIMER)).unwrap();
}

#[test]
fn panels_in_a_kept_grid_make_room_and_return_to_their_cells() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    chain.open(0, true);
    let cells = arrange(&mut chain, Grid::default());
    // Arranging starts from the own places.
    let before = &chain.app().settings.grid.as_ref().unwrap().before;
    let before: Vec<_> = before.iter().map(|place| place.top as i32).collect();
    assert_eq!(before, own);
    assert!(chain.app().windows.values().all(|w| w.pushed.is_none()));

    chain.open(0, true);
    let pushed = [cells[0], cells[1] + growth, cells[2] + growth];
    assert_eq!(chain.tops(), pushed);
    // The grid leaves them there, however often it looks, and saves the cells.
    for _ in 0..3 {
        look(&mut chain);
        assert_eq!(chain.tops(), pushed);
        assert_eq!(chain.saved(), cells);
        chain.app().changed();
    }
    // The same for a pushed panel that is open itself.
    chain.open(1, true);
    look(&mut chain);
    let both = [cells[0], cells[1] + growth, cells[2] + 2 * growth];
    assert_eq!(chain.tops(), both);
    assert_eq!(chain.saved(), cells);
    chain.open(0, false);
    look(&mut chain);
    assert_eq!(chain.tops(), [cells[0], cells[1], cells[2] + growth]);
    chain.open(1, false);
    look(&mut chain);
    assert_eq!(chain.tops(), cells);

    chain.open(0, true);
    // Without the grid the panels are where they were, and make room again.
    chain.app().restore_places().unwrap();
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + growth]);
    assert_eq!(chain.saved(), own);
}

#[test]
fn a_kept_grid_closes_ranks_while_panels_are_pushed() {
    let mut chain = Chain::new(false);
    let growth = chain.growth();
    let cells = arrange(&mut chain, Grid::default());
    chain.open(0, true);
    look(&mut chain);
    // The third panel takes the cell of the hidden one and still makes room.
    chain.app().settings.windows[1].is_hidden = true;
    chain.app().changed();
    look(&mut chain);
    assert_eq!(chain.area(2).top, cells[1] + growth);
    chain.app().settings.windows[1].is_hidden = false;
    chain.app().changed();
    look(&mut chain);
    let pushed = [cells[0], cells[1] + growth, cells[2] + growth];
    assert_eq!(chain.tops(), pushed);
    // Dropped on the open panel, the last one comes directly below its title.
    for hwnd in chain.panels.clone() {
        motion::cancel_resize(hwnd as _);
    }
    let left = chain.area(0).left;
    chain.move_to(2, left + 5, cells[0] + OPEN - 30);
    look(&mut chain);
    assert_eq!(chain.tops(), [pushed[0], pushed[2], pushed[1]]);
    // Dropped on a pushed one, it takes the place that is seen there.
    for hwnd in chain.panels.clone() {
        motion::cancel_resize(hwnd as _);
    }
    chain.move_to(2, left + 5, pushed[2] + 4);
    look(&mut chain);
    assert_eq!(chain.tops(), pushed);
    chain.open(0, false);
    look(&mut chain);
    assert_eq!(chain.tops(), cells);
}

#[test]
fn arranged_panels_make_room_also_without_keeping_the_grid() {
    let mut chain = Chain::new(false);
    let growth = chain.growth();
    let cells = arrange(
        &mut chain,
        Grid {
            keep: false,
            ..Grid::default()
        },
    );
    chain.open(0, true);
    assert_eq!(
        chain.tops(),
        [cells[0], cells[1] + growth, cells[2] + growth]
    );
    assert_eq!(chain.saved(), cells);
    chain.open(0, false);
    assert_eq!(chain.tops(), cells);
}

#[test]
fn a_grid_with_open_panels_makes_room_on_its_own() {
    let mut chain = Chain::new(false);
    let growth = chain.growth();
    let cells = arrange(
        &mut chain,
        Grid {
            fold: false,
            ..Grid::default()
        },
    );
    chain.open(0, true);
    look(&mut chain);
    // Moved once, not twice: these are the cells now.
    let moved = [cells[0], cells[1] + growth, cells[2] + growth];
    assert_eq!(chain.tops(), moved);
    assert_eq!(chain.saved(), moved);
    assert!(chain.app().windows.values().all(|w| w.pushed.is_none()));
    chain.open(0, false);
    look(&mut chain);
    assert_eq!(chain.tops(), cells);
}

#[test]
fn without_room_at_the_bottom_panels_stay_and_are_covered() {
    let mut chain = Chain::new(false);
    let (growth, title) = (chain.growth(), chain.title);
    let mut work = RECT::default();
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0);
    }
    // Only the second panel still fits below the open one.
    let top = work.bottom - OPEN - title - 10;
    for index in 0..3 {
        chain.move_to(index, LEFT, top + index as i32 * title);
    }
    chain.open(0, true);
    assert_eq!(
        chain.tops(),
        [top, top + title + growth, top + 2 * title],
        "work area {}",
        work.bottom
    );
    // Opened down there, it moves up like every panel near the bottom.
    chain.open(1, true);
    assert_eq!(chain.area(1).bottom, work.bottom);
    assert_eq!(chain.height(1), OPEN);
    let own = chain.saved();
    assert_eq!((own[0], own[2]), (top, top + 2 * title));
    chain.open(1, false);
    assert_eq!(chain.area(1).top, top + title + growth);
    chain.open(0, false);
    assert_eq!(chain.tops(), [top, top + title, top + 2 * title]);
    assert_eq!(chain.saved(), chain.tops());
}

#[test]
fn fitting_the_size_of_a_pushed_panel_keeps_its_own_place() {
    let mut chain = Chain::new(false);
    let (own, growth) = (chain.own(), chain.growth());
    chain.open(0, true);
    chain.open(2, true);
    for hwnd in chain.panels.clone() {
        motion::cancel_resize(hwnd as _);
    }
    let third = chain.panels[2];
    chain.app().fit_contents(third, false);
    assert_ne!(chain.height(2), OPEN);
    assert_eq!(chain.tops(), [own[0], own[1] + growth, own[2] + growth]);
    assert_eq!(chain.saved(), own);
    chain.open(0, false);
    assert_eq!(chain.tops(), own);
}
