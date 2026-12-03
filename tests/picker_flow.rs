//! Integration tests: a user working through the cat selection window.
//!
//! The picker is driven only through its public API (clicks, mouse moves and
//! time), exactly like the real window does, and painted into a buffer.

use std::time::Duration;

use bineka::cats::{catalog, CatProfile};
use bineka::config::PICKER_SIZE;
use bineka::ui::layout::Layout;
use bineka::ui::{Action, Picker};

const W: u32 = PICKER_SIZE.0;
const H: u32 = PICKER_SIZE.1;

fn layout(expanded: Option<usize>) -> Layout {
    Layout::compute(W as f32, H as f32, catalog().len(), expanded)
}

fn paint(picker: &mut Picker) -> Vec<u32> {
    let mut pixels = vec![0u32; (W * H) as usize];
    picker.paint(&mut pixels);
    pixels
}

fn click_cat(picker: &mut Picker, card: usize) {
    let s = picker.state().layout().cards[card].sprite;
    assert_eq!(picker.on_click(s.x + 4.0, s.y + 4.0), Action::None);
}

fn click_choose(picker: &mut Picker, card: usize) -> Action {
    let c = picker.state().layout().cards[card]
        .choose
        .expect("card is open");
    picker.on_click(c.x + 4.0, c.y + 4.0)
}

#[test]
fn a_user_can_pick_every_cat_in_the_catalog() {
    for (index, expected) in catalog().iter().enumerate() {
        let mut picker = Picker::new(W, H);
        click_cat(&mut picker, index);

        let Action::Choose(chosen) = click_choose(&mut picker, index) else {
            panic!("expected a Choose action for {}", expected.name);
        };
        assert_eq!(chosen.id, expected.id);
    }
}

#[test]
fn the_choose_button_only_exists_on_the_open_card() {
    let mut picker = Picker::new(W, H);
    // Nothing is open: the place where the button would be does nothing.
    let would_be = layout(Some(0)).cards[0].choose.unwrap();
    assert_eq!(
        picker.on_click(would_be.x + 4.0, would_be.y + 4.0),
        Action::None
    );

    click_cat(&mut picker, 0);
    // Card 1 is closed, so there is no way to choose it from here.
    assert!(picker.state().layout().cards[1].choose.is_none());
}

#[test]
fn hide_and_quit_buttons_work_in_every_state() {
    for expanded in [None, Some(0), Some(1), Some(2)] {
        let mut picker = Picker::new(W, H);
        if let Some(card) = expanded {
            click_cat(&mut picker, card);
        }
        let l = picker.state().layout();
        assert_eq!(
            picker.on_click(l.hide.x + 3.0, l.hide.y + 3.0),
            Action::Hide
        );
        assert_eq!(
            picker.on_click(l.quit.x + 3.0, l.quit.y + 3.0),
            Action::Quit
        );
    }
}

#[test]
fn each_cat_reacts_in_its_own_way_when_clicked() {
    let reactions: Vec<_> = catalog()
        .iter()
        .map(|cat: &CatProfile| cat.reaction)
        .collect();
    assert_eq!(reactions.len(), 3);
    assert!(
        reactions[0] != reactions[1]
            && reactions[1] != reactions[2]
            && reactions[0] != reactions[2]
    );

    // And the picture really changes while the reaction plays.
    for index in 0..catalog().len() {
        let mut picker = Picker::new(W, H);
        let before = paint(&mut picker);
        click_cat(&mut picker, index);
        picker.tick(Duration::from_millis(250));
        assert_ne!(before, paint(&mut picker), "{}", catalog()[index].name);
    }
}

#[test]
fn expanding_a_card_changes_the_picture_and_collapsing_restores_it() {
    let mut picker = Picker::new(W, H);
    let collapsed = paint(&mut picker);

    let header = layout(None).cards[0].header;
    picker.on_click(header.right() - 6.0, header.y + 6.0);
    assert_eq!(picker.state().expanded(), Some(0));
    assert_ne!(collapsed, paint(&mut picker));

    picker.on_click(header.right() - 6.0, header.y + 6.0);
    assert_eq!(picker.state().expanded(), None);
    assert_eq!(collapsed, paint(&mut picker));
}

#[test]
fn an_idle_window_keeps_animating_the_walking_cats() {
    let mut picker = Picker::new(W, H);
    let first = paint(&mut picker);
    assert!(
        picker.tick(Duration::from_millis(120)),
        "the fast cat has a new frame"
    );
    assert_ne!(first, paint(&mut picker));
}

#[test]
fn hovering_a_card_highlights_it_and_leaving_restores_the_picture() {
    let mut picker = Picker::new(W, H);
    let plain = paint(&mut picker);

    let header = layout(None).cards[1].header;
    assert!(picker.on_cursor_moved(header.right() - 6.0, header.y + 6.0));
    let hovered = paint(&mut picker);
    assert_ne!(plain, hovered);

    assert!(picker.on_cursor_moved(1.0, 1.0));
    assert_eq!(plain, paint(&mut picker));
}

#[test]
fn the_pointer_cursor_is_only_offered_over_clickable_things() {
    let picker = Picker::new(W, H);
    let l = layout(None);
    assert!(picker.is_clickable_at(l.cards[0].sprite.x + 2.0, l.cards[0].sprite.y + 2.0));
    assert!(picker.is_clickable_at(l.hide.x + 2.0, l.hide.y + 2.0));
    assert!(!picker.is_clickable_at(2.0, 2.0));
}
