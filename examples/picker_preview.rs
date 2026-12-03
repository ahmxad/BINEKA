//! Renders the cat selection window to PNG files, without opening a window.
//!
//! Useful for looking at the UI on a machine without a display, and for
//! documentation screenshots.
//!
//! Run with: `cargo run --example picker_preview`
//! Output: `target/preview/*.png`

use std::fs::{create_dir_all, File};
use std::io::BufWriter;
use std::path::Path;
use std::time::Duration;

use bineka::config::PICKER_SIZE;
use bineka::ui::Picker;

fn save(picker: &mut Picker, name: &str) {
    let (width, height) = PICKER_SIZE;
    let mut pixels = vec![0u32; (width * height) as usize];
    picker.paint(&mut pixels);

    let rgb: Vec<u8> = pixels
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect();

    let path = Path::new("target/preview").join(name);
    let file = File::create(&path).expect("cannot create the preview file");
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&rgb))
        .expect("cannot write the preview file");
    println!("Wrote {}", path.display());
}

fn main() {
    create_dir_all("target/preview").expect("cannot create the preview folder");
    let (width, height) = PICKER_SIZE;

    let mut picker = Picker::new(width, height);
    save(&mut picker, "1_collapsed.png");

    let sprite = picker.state().layout().cards[0].sprite;
    picker.on_click(sprite.x + 4.0, sprite.y + 4.0);
    picker.tick(Duration::from_millis(250));
    picker.on_cursor_moved(1.0, 1.0);
    save(&mut picker, "2_mango_open.png");

    let sprite = picker.state().layout().cards[2].sprite;
    picker.on_click(sprite.x + 4.0, sprite.y + 4.0);
    picker.tick(Duration::from_millis(250));
    let choose = picker.state().layout().cards[2]
        .choose
        .expect("card is open");
    picker.on_cursor_moved(choose.x + 6.0, choose.y + 6.0);
    save(&mut picker, "3_snow_open_hover.png");
}
