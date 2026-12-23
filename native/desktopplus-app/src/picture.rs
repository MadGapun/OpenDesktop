//! Reads a background picture and prepares exactly the pixels a panel shows.
use crate::{
    model::PictureMode,
    shell::{Bitmap, wide},
};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows::{
    Win32::{
        Foundation::GENERIC_READ,
        Graphics::Imaging::*,
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
    },
    core::{Interface, PCWSTR, w},
};
use windows_sys::Win32::Graphics::Gdi::*;

/// Larger pictures are refused. The largest phone photos have 200 megapixels.
const MAX_SOURCE_PIXELS: u64 = 250_000_000;
const MAX_FILE: u64 = 100 * 1024 * 1024;
/// Longest edge of a tile at 100 percent, so that a photo repeats visibly.
const TILE_EDGE: f64 = 256.0;

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub path: PathBuf,
    pub mode: PictureMode,
    pub dim: u32,
    pub zoom: u32,
    pub left: u32,
    pub top: u32,
    /// Panel color as COLORREF. It shows through transparent pictures as well.
    pub background: u32,
    pub dpi: u32,
}

struct Source {
    wic: IWICImagingFactory,
    frame: IWICBitmapFrameDecode,
    /// Size of the stored picture, before it is turned.
    stored: (u32, u32),
    /// EXIF orientation from 1 to 8. Phones store photos turned.
    orientation: u16,
}
impl Source {
    fn open(path: &Path) -> Option<Self> {
        unsafe {
            let wic: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
            let frame = wic
                .CreateDecoderFromFilename(
                    PCWSTR(wide(path).as_ptr()),
                    None,
                    GENERIC_READ,
                    WICDecodeMetadataCacheOnDemand,
                )
                .ok()?
                .GetFrame(0)
                .ok()?;
            let mut stored = (0, 0);
            frame.GetSize(&mut stored.0, &mut stored.1).ok()?;
            if stored.0 == 0
                || stored.1 == 0
                || stored.0 as u64 * stored.1 as u64 > MAX_SOURCE_PIXELS
            {
                return None;
            }
            let orientation = frame
                .GetMetadataQueryReader()
                .and_then(|reader| {
                    let mut value = Default::default();
                    reader.GetMetadataByName(w!("System.Photo.Orientation"), &mut value)?;
                    u16::try_from(&value)
                })
                .ok()
                .filter(|value| (1..=8).contains(value))
                .unwrap_or(1);
            Some(Self {
                wic,
                frame,
                stored,
                orientation,
            })
        }
    }
    fn size(&self) -> (u32, u32) {
        turned(self.orientation, self.stored)
    }
    /// Reads an area of the upright picture in the wanted size, as premultiplied BGRA.
    fn read(&self, area: [u32; 4], size: (u32, u32)) -> Option<Vec<u32>> {
        let [x, y, width, height] = area;
        let upright = self.size();
        let first = stored_at(self.orientation, upright, (x, y));
        let last = stored_at(self.orientation, upright, (x + width - 1, y + height - 1));
        let (left, top) = (first.0.min(last.0), first.1.min(last.1));
        let rect = WICRect {
            X: left as i32,
            Y: top as i32,
            Width: (first.0.max(last.0) - left + 1) as i32,
            Height: (first.1.max(last.1) - top + 1) as i32,
        };
        let raw = turned(self.orientation, size);
        let mut pixels = vec![0u32; raw.0 as usize * raw.1 as usize];
        unsafe {
            let clip = self.wic.CreateBitmapClipper().ok()?;
            clip.Initialize(&self.frame, &rect).ok()?;
            // Scaling pictures with a color table would mix up the colors.
            let converter = self.wic.CreateFormatConverter().ok()?;
            converter
                .Initialize(
                    &clip,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .ok()?;
            let scaler = self.wic.CreateBitmapScaler().ok()?;
            scaler
                .Initialize(&converter, raw.0, raw.1, WICBitmapInterpolationModeFant)
                .ok()?;
            let bytes =
                std::slice::from_raw_parts_mut(pixels.as_mut_ptr().cast(), pixels.len() * 4);
            scaler
                .cast::<IWICBitmapSource>()
                .ok()?
                .CopyPixels(std::ptr::null(), raw.0 * 4, bytes)
                .ok()?;
        }
        if self.orientation == 1 {
            return Some(pixels);
        }
        let mut result = Vec::with_capacity(pixels.len());
        for y in 0..size.1 {
            for x in 0..size.0 {
                let (x, y) = stored_at(self.orientation, size, (x, y));
                result.push(pixels[y as usize * raw.0 as usize + x as usize]);
            }
        }
        Some(result)
    }
}
fn turned(orientation: u16, size: (u32, u32)) -> (u32, u32) {
    if orientation >= 5 {
        (size.1, size.0)
    } else {
        size
    }
}
/// Where a point of the upright picture lies in the stored one.
fn stored_at(orientation: u16, upright: (u32, u32), (x, y): (u32, u32)) -> (u32, u32) {
    let (right, bottom) = (upright.0 - 1 - x, upright.1 - 1 - y);
    match orientation {
        2 => (right, y),
        3 => (right, bottom),
        4 => (x, bottom),
        5 => (y, x),
        6 => (y, right),
        7 => (bottom, right),
        8 => (bottom, x),
        _ => (x, y),
    }
}

/// The part of the picture that fills the panel without distortion.
pub fn section(picture: (u32, u32), panel: (u32, u32), view: &View) -> [u32; 4] {
    let (width, height) = (picture.0 as f64, picture.1 as f64);
    let factor = (panel.0 as f64 / width).max(panel.1 as f64 / height)
        * view.zoom.clamp(100, 400) as f64
        / 100.0;
    let part =
        |panel: u32, picture: u32| ((panel as f64 / factor).round() as u32).clamp(1, picture);
    let (part_width, part_height) = (part(panel.0, picture.0), part(panel.1, picture.1));
    let place = |rest: u32, percent: u32| (rest as u64 * percent.min(100) as u64 / 100) as u32;
    [
        place(picture.0 - part_width, view.left),
        place(picture.1 - part_height, view.top),
        part_width,
        part_height,
    ]
}
fn tile(picture: (u32, u32), view: &View) -> (u32, u32) {
    let longest = picture.0.max(picture.1) as f64;
    let factor = (TILE_EDGE / longest).min(1.0) * view.zoom.clamp(100, 400) as f64 / 100.0
        * view.dpi as f64
        / 96.0;
    let edge = |value: u32| ((value as f64 * factor).round() as u32).clamp(1, 4096);
    (edge(picture.0), edge(picture.1))
}

/// Must run beside the user interface: large photos take a moment.
pub fn render(view: &View, width: u32, height: u32) -> Option<Bitmap> {
    let source = Source::open(&view.path)?;
    let size = source.size();
    let whole = [0, 0, size.0, size.1];
    let panel = (width, height);
    let (pixels, (tile_width, tile_height)) = match view.mode {
        PictureMode::None => return None,
        PictureMode::Section => (source.read(section(size, panel, view), panel)?, panel),
        PictureMode::Stretch => (source.read(whole, panel)?, panel),
        PictureMode::Tile => {
            let tile = tile(size, view);
            (source.read(whole, tile)?, tile)
        }
    };
    let bitmap = unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            return None;
        }
        let bitmap = Bitmap(bitmap as isize);
        let target =
            std::slice::from_raw_parts_mut(bits as *mut u32, width as usize * height as usize);
        let background = ((view.background & 255) << 16)
            | (view.background & 0xff00)
            | ((view.background >> 16) & 255);
        let pixels: Vec<u32> = pixels
            .into_iter()
            .map(|pixel| tone(pixel, background, view.dim.min(100)))
            .collect();
        for (y, row) in target.chunks_exact_mut(width as usize).enumerate() {
            let start = y % tile_height as usize * tile_width as usize;
            let line = &pixels[start..start + tile_width as usize];
            for part in row.chunks_mut(tile_width as usize) {
                part.copy_from_slice(&line[..part.len()]);
            }
        }
        bitmap
    };
    Some(bitmap)
}
/// Puts a premultiplied pixel on the background and lets the background cover it.
fn tone(pixel: u32, background: u32, dim: u32) -> u32 {
    let clear = 255 - (pixel >> 24);
    [0, 8, 16].into_iter().fold(0, |result, shift| {
        let behind = (background >> shift) & 255;
        let color = (((pixel >> shift) & 255) + (behind * clear + 127) / 255).min(255);
        result | (((color * (100 - dim) + behind * dim + 50) / 100) << shift)
    })
}

/// Copies a readable picture into the folder and returns the copy.
pub fn keep(path: &Path, folder: &Path) -> Option<PathBuf> {
    if std::fs::metadata(path).ok()?.len() > MAX_FILE {
        return None;
    }
    Source::open(path)?;
    let bytes = std::fs::read(path).ok()?;
    let name: String = path
        .file_stem()?
        .to_string_lossy()
        .chars()
        .take(40)
        .collect();
    let id: String = Sha256::digest(&bytes)[..6]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    let target = folder.join(format!("{} {id}.{extension}", name.trim()));
    if !target.is_file() {
        std::fs::create_dir_all(folder).ok()?;
        crate::config::atomic_write(&target, &bytes).ok()?;
    }
    Some(target)
}

#[cfg(test)]
pub mod tests;
