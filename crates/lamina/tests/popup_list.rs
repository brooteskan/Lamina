//! Long `popup_list` menus (menu-bar dropdowns) behave like long combos: the
//! menu is bounded to the screen, scrolls, and opens at its first item.
//!
//! `popup_list` passes `usize::MAX` as "no selection". The combo menu opens
//! centred on the selection, so without care that value scrolls a fresh menu to
//! its last rows.

use lamina::{menu_bar_item, popup_list, GuiContext, GuiInput, GuiState, Id};

const SW: f32 = 900.0;
const SH: f32 = 700.0;
const ROW_H: f32 = 28.0;
const BAR_Y: f32 = 4.0;
const BAR_H: f32 = 28.0;
/// Top of the menu: one 2 px gap under the bar item.
const MENU_Y: f32 = BAR_Y + BAR_H + 2.0;
/// Long menus show 12 rows.
const MENU_H: f32 = ROW_H * 12.0;
/// A point on the "File" bar item.
const FILE_ITEM: (f32, f32) = (20.0, BAR_Y + BAR_H * 0.5);

fn file_id() -> Id {
    Id::new("file_menu")
}

fn commands() -> Vec<String> {
    (0..60).map(|i| format!("Command {i}")).collect()
}

/// Centre of the `visible_row`-th row currently shown in the menu.
fn row_point(visible_row: usize) -> (f32, f32) {
    (60.0, MENU_Y + ROW_H * visible_row as f32 + ROW_H * 0.5)
}

/// One frame of an app bar holding a File menu; returns the menu's pick.
fn frame(state: &mut GuiState, input: GuiInput, items: &[&str]) -> Option<usize> {
    let mut ctx = GuiContext::begin(SW, SH, 1.0, input, state);
    let (_, owner) = menu_bar_item(&mut ctx, file_id(), "File", 10.0, BAR_Y, BAR_H);
    let picked = popup_list(&mut ctx, file_id(), owner, items, 220.0);
    ctx.end();
    picked
}

/// Hover, press and release at `point`; returns any pick reported meanwhile.
fn click(state: &mut GuiState, point: (f32, f32), items: &[&str]) -> Option<usize> {
    let hover = GuiInput {
        pointer: Some(point),
        ..Default::default()
    };
    let press = GuiInput {
        pointer: Some(point),
        primary_down: true,
        ..Default::default()
    };
    [hover.clone(), press, hover]
        .into_iter()
        .filter_map(|input| frame(state, input, items))
        .last()
}

/// Wheel over the menu until it reaches its last rows.
fn scroll_to_bottom(state: &mut GuiState, items: &[&str]) {
    let input = GuiInput {
        pointer: Some(row_point(3)),
        scroll_delta: -100.0,
        ..Default::default()
    };
    frame(state, input, items);
}

fn opened(items: &[&str]) -> GuiState {
    let mut state = GuiState::default();
    click(&mut state, FILE_ITEM, items);
    assert_eq!(state.open_combo, Some(file_id()), "clicking File opens it");
    state
}

#[test]
fn long_popup_list_opens_at_its_first_item() {
    let labels = commands();
    let items: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut state = opened(&items);
    assert_eq!(click(&mut state, row_point(0), &items), Some(0));
}

#[test]
fn long_popup_list_is_bounded_to_twelve_rows() {
    let labels = commands();
    let items: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut state = opened(&items);
    let below_menu = (60.0, MENU_Y + MENU_H + ROW_H);
    assert!(below_menu.1 < SH);
    assert_eq!(click(&mut state, below_menu, &items), None);
    assert_eq!(state.open_combo, None, "a press below the menu closes it");
}

#[test]
fn long_popup_list_scrolls_to_its_last_item() {
    let labels = commands();
    let items: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut state = opened(&items);
    scroll_to_bottom(&mut state, &items);
    assert_eq!(click(&mut state, row_point(11), &items), Some(59));
}

#[test]
fn reopened_menu_starts_at_the_top_again() {
    let labels = commands();
    let items: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut state = opened(&items);
    scroll_to_bottom(&mut state, &items);
    click(&mut state, FILE_ITEM, &items);
    assert_eq!(state.open_combo, None, "clicking File again closes it");
    click(&mut state, FILE_ITEM, &items);
    assert_eq!(state.open_combo, Some(file_id()));
    assert_eq!(click(&mut state, row_point(0), &items), Some(0));
}
