//! Reusing built images and placing them without drawing text over them.
//!
//! [`ImageCache`] keeps the `ratatui-image` protocols a game has built, keyed by any `Hash + Eq` value
//! the game chooses (a board scene, a logo size, ...). The same key never builds twice. When the image
//! mode or the cell size changes, every entry is dropped and a new picker is made.
//!
//! [`place_image`] draws a protocol into a [`Rect`]; [`ImageRegions`] remembers where images were
//! placed so later text (particles, overlays) can skip those cells. The image widget itself owns the
//! cells it covers, so the cells are not touched any further.
//!
//! The pictures themselves (boards, logos, bands) stay in each game.

use std::collections::HashMap;
use std::hash::Hash;

use image::{DynamicImage, RgbaImage};
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect, Size};
use ratatui::style::Style;
use ratatui::widgets::Widget as _;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use ratatui_image::{Image, Resize};
use tiny_skia::Pixmap;

use crate::graphics::{CellPixels, GraphicsDetection, GraphicsMode};

/// Converts a `tiny-skia` pixmap into an `image` RGBA buffer.
///
/// The bytes are copied as they are (premultiplied). Paint an opaque background first, as the games
/// do, and the values are the same as straight alpha.
pub fn pixmap_to_image(pixmap: Pixmap) -> RgbaImage {
    let (width, height) = (pixmap.width(), pixmap.height());
    RgbaImage::from_raw(width, height, pixmap.take()).expect("pixmap buffer matches its dimensions")
}

/// What [`ImageCache::prepare`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prepared {
    /// The cell size images must be drawn for.
    pub cell_pixels: CellPixels,
    /// True when the mode or the cell size changed and the cache was emptied. Games that keep
    /// their own derived caches (e.g. per-tile pixmaps) clear them when this is set.
    pub reset: bool,
}

/// A cache of built image protocols keyed by `K`.
///
/// Holds at most `limit` entries; when a new key arrives at the limit, all entries are dropped first
/// (the same simple policy the games used). A limit of 1 keeps just the latest image.
pub struct ImageCache<K> {
    signature: Option<(GraphicsMode, CellPixels)>,
    picker: Option<Picker>,
    entries: HashMap<K, Protocol>,
    limit: usize,
    builds: usize,
}

impl<K: Hash + Eq> ImageCache<K> {
    /// An empty cache holding at most `limit` images (at least 1).
    pub fn new(limit: usize) -> Self {
        Self {
            signature: None,
            picker: None,
            entries: HashMap::new(),
            limit: limit.max(1),
            builds: 0,
        }
    }

    /// The maximum number of images kept at once.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// How many images (and protocols) have been built so far. Not reset by [`ImageCache::clear`].
    pub fn build_count(&self) -> usize {
        self.builds
    }

    /// Number of images currently kept.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when no image is kept.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// True when an image for `key` is kept.
    pub fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    /// Drops every image and the picker.
    pub fn clear(&mut self) {
        self.signature = None;
        self.picker = None;
        self.entries.clear();
    }

    /// Checks the detection. Returns `None` when images are off or the cell size is unknown.
    /// When the mode or cell size differs from the last call, drops all entries and makes a new picker.
    pub fn prepare(&mut self, detection: &GraphicsDetection) -> Option<Prepared> {
        let cell_pixels = detection.cell_pixels?;
        if detection.mode == GraphicsMode::Off {
            return None;
        }
        let signature = (detection.mode, cell_pixels);
        let reset = self.signature != Some(signature);
        if reset {
            self.entries.clear();
            self.picker = detection.picker();
            self.signature = Some(signature);
        }
        Some(Prepared { cell_pixels, reset })
    }

    /// Returns the protocol for `key`, building it with `render` only if it is not kept yet.
    /// Call [`ImageCache::prepare`] first. `size` is the image size in cells.
    pub fn get_or_build(&mut self, key: K, size: Size, render: impl FnOnce() -> Pixmap) -> Option<&Protocol> {
        self.get_or_build_image(key, size, || DynamicImage::ImageRgba8(pixmap_to_image(render())))
    }

    /// Same as [`ImageCache::get_or_build`] for an image that is already an [`image::DynamicImage`].
    pub fn get_or_build_image(&mut self, key: K, size: Size, render: impl FnOnce() -> DynamicImage) -> Option<&Protocol> {
        if !self.entries.contains_key(&key) {
            if self.entries.len() >= self.limit {
                self.entries.clear();
            }
            let protocol = self.picker.as_ref()?.new_protocol(render(), size, Resize::Fit(None)).ok()?;
            self.builds += 1;
            return Some(self.entries.entry(key).or_insert(protocol));
        }
        self.entries.get(&key)
    }

    /// [`ImageCache::prepare`] followed by [`ImageCache::get_or_build`]. `key` and `render` receive the cell size.
    pub fn protocol(
        &mut self,
        detection: &GraphicsDetection,
        size: Size,
        key: impl FnOnce(CellPixels) -> K,
        render: impl FnOnce(CellPixels) -> Pixmap,
    ) -> Option<&Protocol> {
        let cell_pixels = self.prepare(detection)?.cell_pixels;
        self.get_or_build(key(cell_pixels), size, || render(cell_pixels))
    }
}

/// Draws `protocol` into `area` and returns `area` (record it in [`ImageRegions`]).
///
/// Use `frame.buffer_mut()` as `buffer`.
pub fn place_image(buffer: &mut Buffer, protocol: &Protocol, area: Rect) -> Rect {
    Image::new(protocol).render(area, buffer);
    area
}

/// The rectangles covered by images in the current frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageRegions {
    areas: Vec<Rect>,
}

impl ImageRegions {
    /// No image placed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records an image area. Empty rectangles are ignored.
    pub fn push(&mut self, area: Rect) {
        if !area.is_empty() {
            self.areas.push(area);
        }
    }

    /// Records an optional image area (as returned by a "draw as image or fall back" function).
    pub fn extend_option(&mut self, area: Option<Rect>) {
        if let Some(area) = area {
            self.push(area);
        }
    }

    /// The recorded areas.
    pub fn areas(&self) -> &[Rect] {
        &self.areas
    }

    /// True when no image area is recorded.
    pub fn is_empty(&self) -> bool {
        self.areas.is_empty()
    }

    /// Forgets every area.
    pub fn clear(&mut self) {
        self.areas.clear();
    }

    /// True when the cell at `position` is covered by an image.
    pub fn covers(&self, position: Position) -> bool {
        self.areas.iter().any(|area| area.contains(position))
    }

    /// True when `rect` overlaps any image.
    pub fn intersects(&self, rect: Rect) -> bool {
        self.areas.iter().any(|area| area.intersects(rect))
    }

    /// Writes `character` at `position` unless an image covers it or the position is outside `buffer`.
    /// Returns whether it was written.
    pub fn set_char(&self, buffer: &mut Buffer, position: Position, character: char, style: Style) -> bool {
        if self.covers(position) || !buffer.area.contains(position) {
            return false;
        }
        buffer[position].set_char(character).set_style(style);
        true
    }
}

impl From<Rect> for ImageRegions {
    fn from(area: Rect) -> Self {
        let mut regions = Self::new();
        regions.push(area);
        regions
    }
}

impl From<Option<Rect>> for ImageRegions {
    fn from(area: Option<Rect>) -> Self {
        let mut regions = Self::new();
        regions.extend_option(area);
        regions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::GraphicsReason;
    use ratatui::style::Color;
    use tiny_skia::Color as SkiaColor;

    const CELL: CellPixels = CellPixels::new(9, 20);

    fn detection(mode: GraphicsMode, cell_pixels: Option<CellPixels>) -> GraphicsDetection {
        GraphicsDetection {
            mode,
            cell_pixels,
            reason: GraphicsReason::QueryUnavailable,
        }
    }

    fn solid(cell: CellPixels, columns: u16, rows: u16) -> Pixmap {
        let mut pixmap = Pixmap::new(u32::from(cell.width) * u32::from(columns), u32::from(cell.height) * u32::from(rows)).unwrap();
        pixmap.fill(SkiaColor::from_rgba8(10, 20, 30, 255));
        pixmap
    }

    #[test]
    fn cache_without_images_returns_nothing() {
        let mut cache = ImageCache::<u8>::new(4);
        assert!(
            cache
                .protocol(&GraphicsDetection::default(), Size::new(2, 1), |_| 0, |cell| solid(cell, 2, 1))
                .is_none()
        );
        assert!(
            cache
                .protocol(
                    &detection(GraphicsMode::Off, Some(CELL)),
                    Size::new(2, 1),
                    |_| 0,
                    |cell| solid(cell, 2, 1)
                )
                .is_none()
        );
        assert!(
            cache
                .protocol(&detection(GraphicsMode::Kitty, None), Size::new(2, 1), |_| 0, |cell| solid(cell, 2, 1))
                .is_none()
        );
        assert_eq!(cache.build_count(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn cache_builds_once_per_key_and_resets_on_cell_size_or_mode_change() {
        let mut cache = ImageCache::<(CellPixels, u8)>::new(8);
        let kitty = detection(GraphicsMode::Kitty, Some(CELL));
        for _ in 0..3 {
            assert!(
                cache
                    .protocol(&kitty, Size::new(2, 1), |cell| (cell, 1), |cell| solid(cell, 2, 1))
                    .is_some()
            );
        }
        assert_eq!(cache.build_count(), 1, "rebuilt for the same key");
        assert!(
            cache
                .protocol(&kitty, Size::new(2, 1), |cell| (cell, 2), |cell| solid(cell, 2, 1))
                .is_some()
        );
        assert_eq!((cache.build_count(), cache.len()), (2, 2));

        let resized = detection(GraphicsMode::Kitty, Some(CellPixels::new(8, 16)));
        let prepared = cache.prepare(&resized).unwrap();
        assert!(prepared.reset);
        assert!(cache.is_empty(), "entries survive a cell size change");
        assert!(!cache.prepare(&resized).unwrap().reset);

        let sixel = detection(GraphicsMode::Sixel, Some(CellPixels::new(8, 16)));
        assert!(cache.prepare(&sixel).unwrap().reset);
    }

    #[test]
    fn cache_drops_everything_when_full_and_limit_one_keeps_the_latest() {
        let kitty = detection(GraphicsMode::Kitty, Some(CELL));
        let mut cache = ImageCache::<u8>::new(2);
        for key in [1, 2] {
            cache.protocol(&kitty, Size::new(1, 1), |_| key, |cell| solid(cell, 1, 1)).unwrap();
        }
        assert_eq!(cache.len(), 2);
        cache.protocol(&kitty, Size::new(1, 1), |_| 3, |cell| solid(cell, 1, 1)).unwrap();
        assert_eq!(cache.len(), 1);
        assert!(cache.contains(&3));

        let mut single = ImageCache::<u8>::new(1);
        single.protocol(&kitty, Size::new(1, 1), |_| 1, |cell| solid(cell, 1, 1)).unwrap();
        single.protocol(&kitty, Size::new(1, 1), |_| 1, |cell| solid(cell, 1, 1)).unwrap();
        single.protocol(&kitty, Size::new(1, 1), |_| 2, |cell| solid(cell, 1, 1)).unwrap();
        assert_eq!((single.build_count(), single.len()), (2, 1));
        assert!(single.contains(&2));
    }

    #[test]
    fn pixmap_to_image_keeps_size_and_bytes() {
        let image = pixmap_to_image(solid(CellPixels::new(3, 2), 2, 1));
        assert_eq!(image.dimensions(), (6, 2));
        assert_eq!(image.get_pixel(5, 1).0, [10, 20, 30, 255]);
    }

    #[test]
    fn placed_image_area_is_not_overwritten_by_text() {
        let kitty = detection(GraphicsMode::Kitty, Some(CELL));
        let mut cache = ImageCache::<u8>::new(1);
        let area = Rect::new(0, 0, 10, 4);
        let image_area = Rect::new(2, 1, 4, 2);
        let mut buffer = Buffer::empty(area);
        let protocol = cache.protocol(&kitty, Size::new(4, 2), |_| 0, |cell| solid(cell, 4, 2)).unwrap();
        let mut regions = ImageRegions::new();
        regions.push(place_image(&mut buffer, protocol, image_area));
        let before = buffer.clone();

        let style = Style::new().fg(Color::White);
        for y in 0..area.height {
            for x in 0..area.width {
                let position = Position::new(x, y);
                let written = regions.set_char(&mut buffer, position, '*', style);
                assert_eq!(written, !image_area.contains(position), "{x},{y}");
                if !written {
                    assert_eq!(buffer[position], before[position], "image cell changed at {x},{y}");
                }
            }
        }
        assert!(!regions.set_char(&mut buffer, Position::new(20, 20), '*', style));
        assert!(regions.intersects(Rect::new(5, 2, 3, 3)));
        assert!(!regions.intersects(Rect::new(6, 0, 3, 3)));
        assert_eq!(ImageRegions::from(None), ImageRegions::new());
        assert_eq!(ImageRegions::from(Some(image_area)).areas(), [image_area]);
    }
}
