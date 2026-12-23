use super::*;
use std::time::Instant;
use windows_sys::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

pub const RED: u32 = 0xff0000;
pub const GREEN: u32 = 0x00ff00;
pub const BLUE: u32 = 0x0000ff;
pub const WHITE: u32 = 0xffffff;

pub fn folder() -> PathBuf {
    unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
    let folder = std::env::temp_dir().join(crate::model::new_id());
    std::fs::create_dir_all(&folder).unwrap();
    folder
}
/// Writes an uncompressed 24 bit picture.
pub fn bmp(path: &Path, width: u32, height: u32, color: impl Fn(u32, u32) -> u32) {
    let stride = (width * 3).div_ceil(4) * 4;
    let mut bytes = Vec::with_capacity((54 + stride * height) as usize);
    bytes.extend(b"BM");
    for value in [54 + stride * height, 0, 54, 40, width, height] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([1, 0, 24, 0]);
    bytes.extend([0; 24]);
    for y in (0..height).rev() {
        for x in 0..width {
            bytes.extend(&color(x, y).to_le_bytes()[..3]);
        }
        bytes.resize(bytes.len().next_multiple_of(2), 0);
        while (bytes.len() - 54) % stride as usize != 0 {
            bytes.push(0);
        }
    }
    std::fs::write(path, bytes).unwrap();
}
fn quarters(x: u32, y: u32, width: u32, height: u32) -> u32 {
    match (x * 2 < width, y * 2 < height) {
        (true, true) => RED,
        (false, true) => GREEN,
        (true, false) => BLUE,
        (false, false) => WHITE,
    }
}
fn view(path: &Path, mode: PictureMode) -> View {
    View {
        path: path.into(),
        mode,
        dim: 0,
        zoom: 100,
        left: 50,
        top: 50,
        background: 0,
        dpi: 96,
    }
}
fn pixels(bitmap: &Bitmap) -> (usize, Vec<u32>) {
    unsafe {
        let mut dib = std::mem::zeroed::<DIBSECTION>();
        GetObjectW(
            bitmap.0 as _,
            std::mem::size_of_val(&dib) as i32,
            (&mut dib as *mut DIBSECTION).cast(),
        );
        let (width, height) = (dib.dsBm.bmWidth as usize, dib.dsBm.bmHeight as usize);
        let bits = std::slice::from_raw_parts(dib.dsBm.bmBits as *const u32, width * height);
        (width, bits.iter().map(|p| p & 0xffffff).collect())
    }
}
fn at(view: &View, size: (u32, u32), x: u32, y: u32) -> u32 {
    let (width, pixels) = pixels(&render(view, size.0, size.1).unwrap());
    pixels[y as usize * width + x as usize]
}

#[test]
fn section_stretch_and_tile_show_the_expected_part() {
    let folder = folder();
    let path = folder.join("quarters.bmp");
    bmp(&path, 200, 100, |x, y| quarters(x, y, 200, 100));

    // A section keeps the proportions, so a square panel cuts off both sides.
    let mut section = view(&path, PictureMode::Section);
    assert_eq!(
        super::section((200, 100), (50, 50), &section),
        [50, 0, 100, 100]
    );
    assert_eq!(at(&section, (50, 50), 5, 5), RED);
    assert_eq!(at(&section, (50, 50), 45, 45), WHITE);
    section.left = 0;
    assert_eq!(at(&section, (50, 50), 45, 5), RED);
    section.zoom = 200;
    section.left = 100;
    section.top = 100;
    assert_eq!(
        super::section((200, 100), (50, 50), &section),
        [150, 50, 50, 50]
    );
    assert_eq!(at(&section, (50, 50), 5, 5), WHITE);

    let stretch = view(&path, PictureMode::Stretch);
    assert_eq!(at(&stretch, (50, 300), 5, 5), RED);
    assert_eq!(at(&stretch, (50, 300), 45, 295), WHITE);

    let mut tile = view(&path, PictureMode::Tile);
    for (x, y, color) in [
        (10, 10, RED),
        (210, 10, RED),
        (410, 260, BLUE),
        (110, 110, GREEN),
    ] {
        assert_eq!(at(&tile, (450, 270), x, y), color, "{x} {y}");
    }
    tile.zoom = 200;
    assert_eq!(at(&tile, (450, 270), 210, 10), GREEN);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn toning_down_moves_the_picture_towards_the_panel_color() {
    assert_eq!(tone(0xffff0000, 0x000000, 0), 0xff0000);
    assert_eq!(tone(0xffff0000, 0x000000, 50), 0x800000);
    assert_eq!(tone(0xff000000, 0xffffff, 90), 0xe6e6e6);
    assert_eq!(tone(0x00000000, 0x123456, 0), 0x123456);
}

#[test]
fn photos_from_phones_are_upright() {
    let folder = folder();
    let path = folder.join("turned.jpg");
    std::fs::write(&path, include_bytes!("turned.jpg")).unwrap();
    assert_eq!(Source::open(&path).unwrap().size(), (16, 32));
    let view = view(&path, PictureMode::Stretch);
    let (top, bottom) = (at(&view, (16, 32), 8, 4), at(&view, (16, 32), 8, 28));
    assert!(top >> 16 > 200 && top & 255 < 60, "{top:06x}");
    assert!(bottom & 255 > 200 && bottom >> 16 < 60, "{bottom:06x}");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn turning_keeps_every_point_inside_the_stored_picture() {
    for orientation in 1..=8 {
        let upright = (3, 5);
        let stored = turned(orientation, upright);
        let mut seen = std::collections::HashSet::new();
        for y in 0..upright.1 {
            for x in 0..upright.0 {
                let (x, y) = stored_at(orientation, upright, (x, y));
                assert!(x < stored.0 && y < stored.1);
                assert!(seen.insert((x, y)));
            }
        }
    }
}

#[test]
fn missing_damaged_and_enormous_pictures_are_refused() {
    let folder = folder();
    let missing = folder.join("missing.png");
    let damaged = folder.join("damaged.png");
    std::fs::write(&damaged, b"\x89PNG\r\n\x1a\nnot a picture").unwrap();
    // Only the header claims 60000 x 60000 pixels.
    let enormous = folder.join("enormous.bmp");
    bmp(&enormous, 1, 1, |_, _| RED);
    let mut bytes = std::fs::read(&enormous).unwrap();
    for offset in [18, 22] {
        bytes[offset..offset + 4].copy_from_slice(&60_000u32.to_le_bytes());
    }
    std::fs::write(&enormous, bytes).unwrap();
    for path in [&missing, &damaged, &enormous, &folder] {
        assert!(render(&view(path, PictureMode::Section), 100, 100).is_none());
        assert!(keep(path, &folder.join("kept")).is_none());
    }
    assert!(!folder.join("kept").exists());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn extreme_proportions_and_sizes_stay_cheap() {
    let folder = folder();
    let path = folder.join("line.bmp");
    bmp(&path, 6000, 1, |_, _| RED);
    for mode in [
        PictureMode::Section,
        PictureMode::Stretch,
        PictureMode::Tile,
    ] {
        assert_eq!(at(&view(&path, mode), (300, 400), 150, 200), RED);
    }
    let photo = folder.join("photo.bmp");
    bmp(&photo, 6000, 4000, |x, y| x ^ y);
    let started = Instant::now();
    assert!(render(&view(&photo, PictureMode::Section), 600, 400).is_some());
    eprintln!("24 megapixels: {:?}", started.elapsed());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_kept_copy_outlives_the_original_and_is_stored_once() {
    let folder = folder();
    let store = folder.join("Pictures");
    let path = folder.join("Büro.bmp");
    bmp(&path, 8, 8, |_, _| GREEN);
    let copy = keep(&path, &store).unwrap();
    assert_eq!(keep(&path, &store).as_ref(), Some(&copy));
    assert!(
        copy.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("Büro ")
    );
    assert_eq!(std::fs::read_dir(&store).unwrap().count(), 1);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(at(&view(&copy, PictureMode::Stretch), (8, 8), 4, 4), GREEN);
    std::fs::remove_dir_all(folder).unwrap();
}
