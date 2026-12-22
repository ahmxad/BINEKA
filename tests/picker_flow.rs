//! Integration tests: a user working through the cat selection window.
//!
//! The picker is driven only through its public API (clicks, mouse moves and
//! time), exactly like the real window does, and painted into a buffer.

use std::time::Duration;

use bineka::cats::catalog;
use bineka::config::{IDLE_FRAME, PICKER_SIZE};
use bineka::ui::{Action, Picker};

const W: u32 = PICKER_SIZE.0;
const H: u32 = PICKER_SIZE.1;

fn paint(picker: &mut Picker) -> Vec<u32> {
    let mut pixels = vec![0u32; (W * H) as usize];
    picker.paint(&mut pixels);
    pixels
}

fn click_cat(picker: &mut Picker, cat: usize) {
    let spot = picker.state().layout().spots[cat];
    assert_eq!(picker.on_click(spot.x + 4.0, spot.y + 4.0), Action::None);
}

#[test]
fn a_user_can_pick_every_cat_in_the_catalog() {
    for (index, expected) in catalog().iter().enumerate() {
        let mut picker = Picker::new(W, H);
        click_cat(&mut picker, index);

        let choose = picker.state().layout().choose;
        let Action::Choose(chosen) = picker.on_click(choose.x + 4.0, choose.y + 4.0) else {
            panic!("expected a Choose action for {}", expected.name);
        };
        assert_eq!(chosen.id, expected.id);
    }
}

#[test]
fn hide_and_quit_buttons_work_for_every_selected_cat() {
    for cat in 0..catalog().len() {
        let mut picker = Picker::new(W, H);
        click_cat(&mut picker, cat);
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
fn each_cat_reacts_when_clicked() {
    for (index, cat) in catalog().iter().enumerate() {
        let mut picker = Picker::new(W, H);
        click_cat(&mut picker, index);
        picker.tick(Duration::from_secs(5));
        let calm = paint(&mut picker);

        click_cat(&mut picker, index);
        assert_ne!(calm, paint(&mut picker), "{}", cat.name);
    }
}

#[test]
fn an_idle_window_keeps_animating_the_cats() {
    let mut picker = Picker::new(W, H);
    let first = paint(&mut picker);
    assert!(picker.tick(IDLE_FRAME), "an idle cat has a new frame");
    assert_ne!(first, paint(&mut picker));
}

#[test]
fn hovering_a_cat_highlights_it_and_leaving_restores_the_picture() {
    let mut picker = Picker::new(W, H);
    let plain = paint(&mut picker);

    let spot = picker.state().layout().spots[1];
    assert!(picker.on_cursor_moved(spot.x + 6.0, spot.y + 6.0));
    assert_ne!(plain, paint(&mut picker));

    assert!(picker.on_cursor_moved(1.0, 1.0));
    assert_eq!(plain, paint(&mut picker));
}

#[test]
fn the_pointer_cursor_is_only_offered_over_clickable_things() {
    let picker = Picker::new(W, H);
    let l = picker.state().layout();
    assert!(picker.is_clickable_at(l.spots[0].x + 2.0, l.spots[0].y + 2.0));
    assert!(picker.is_clickable_at(l.hide.x + 2.0, l.hide.y + 2.0));
    assert!(!picker.is_clickable_at(2.0, 2.0));
}
