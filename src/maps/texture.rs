use super::*;
use super::{font::upload_font, storage::pixel_index};

impl Atlas {
    pub(super) fn viewport(&self) -> Viewport {
        // Line up with the world grid so zooming out doesn't shift the samples
        let zoom = if self.open {
            self.zoom.max(0)
        } else {
            // The 768px map needs coarser samples at 0.5x to fit the atlas
            let session = data();
            i32::from(
                session.prefs.map_zoom < 0 && !(self.band.is_some() && session.prefs.cave_zoom),
            )
        };
        let stride = if self.open { 128 << zoom } else { 32 << zoom };
        let center = if self.open {
            self.center
        } else {
            self.location
        };
        Viewport {
            anchor: center.map(|v| (v / stride as f64).round() as i32 * stride),
            zoom,
            full: self.open,
        }
    }

    pub(super) fn upload(&mut self, host: &mut dyn ClientHost) {
        if !self.font_ready {
            self.font_ready = upload_font(host);
        }
        let view = self.viewport();
        let Viewport {
            anchor: center,
            zoom,
            full,
        } = view;
        let side = if full {
            WORLD_TEXTURE_SIZE
        } else {
            MINIMAP_TEXTURE_SIZE
        };
        let step = 2f64.powi(zoom);
        let coords = |c: i32| {
            (0..side)
                .map(|i| c + ((i - side / 2) as f64 * step).floor() as i32)
                .collect::<Vec<_>>()
        };
        let xs = coords(center[0]);
        let zs = coords(center[1]);
        let mut pixels = vec![0u8; (side * side * 4) as usize];
        let mut reads = 0;
        let mut retry = false;
        for tz in zs[0].div_euclid(TILE_SIDE)..=zs.last().unwrap().div_euclid(TILE_SIDE) {
            let top = zs.partition_point(|&z| z < tz * TILE_SIDE);
            let bottom = zs.partition_point(|&z| z < (tz + 1) * TILE_SIDE);
            for tx in xs[0].div_euclid(TILE_SIDE)..=xs.last().unwrap().div_euclid(TILE_SIDE) {
                let key = [tx, tz];
                if !self.tiles.contains_key(&key) {
                    if reads >= 6 {
                        retry = true;
                        continue;
                    }
                    reads += 1;
                }
                self.load_tile(host, key);
                let Some(tile) = self.tiles.get(&key) else {
                    continue;
                };
                if tile.pixels.is_empty() {
                    continue;
                }
                let left = xs.partition_point(|&x| x < tx * TILE_SIDE);
                let right = xs.partition_point(|&x| x < (tx + 1) * TILE_SIDE);
                for row in top..bottom {
                    for col in left..right {
                        let pixel = tile.pixels[pixel_index(xs[col], zs[row])];
                        if pixel == 0 {
                            continue;
                        }
                        let offset = (row * side as usize + col) * 4;
                        let color = if self.band.is_some() && pixel == 1 {
                            [19, 18, 22, 255]
                        } else {
                            rgba(pixel)
                        };
                        pixels[offset..offset + 4].copy_from_slice(&color);
                    }
                }
            }
        }
        let id = Identifier::parse(IMAGE).unwrap();
        let texture_size = side as u32;
        self.texture_ready = host
            .update_dynamic_texture(&id, texture_size, texture_size, &pixels)
            .or_else(|_| host.create_dynamic_texture(&id, texture_size, texture_size, &pixels))
            .is_ok();
        self.uploaded_view = self.texture_ready.then_some(view);
        self.texture_dirty = retry;
    }
}

// Same order as MapColor in horizon-items/blocks.rs
const MAP_COLORS: [u32; 62] = [
    0, 8368696, 16247203, 13092807, 16711680, 10526975, 10987431, 31744, 16777215, 10791096,
    9923917, 7368816, 4210943, 9402184, 16776437, 14188339, 11685080, 6724056, 15066419, 8375321,
    15892389, 5000268, 10066329, 5013401, 8339378, 3361970, 6704179, 6717235, 10040115, 1644825,
    16445005, 6085589, 4882687, 55610, 8476209, 7340544, 13742497, 10441252, 9787244, 7367818,
    12223780, 6780213, 10505550, 3746083, 8874850, 5725276, 8014168, 4996700, 4993571, 5001770,
    9321518, 2430480, 12398641, 9715553, 6035741, 1474182, 3837580, 5647422, 1356933, 6579300,
    14200723, 8365974,
];

fn rgba(p: u8) -> [u8; 4] {
    let rgb = match p >> 2 {
        0 => 0x384050,
        4 => 0xff7915,
        35 => 0xad4c46,
        1 => 0x88b85b,
        2 => 0xefe2ad,
        62 => 0x79a48a,
        63 => 0x406956,
        7 => 0x497c38,

        k => MAP_COLORS.get(k as usize).copied().unwrap_or(0x777777),
    };
    let shade = (p & 3) as usize;
    if p >> 2 == 12 {
        return [
            [43, 65, 123, 255],
            [54, 82, 146, 255],
            [74, 105, 167, 255],
            [103, 144, 193, 255],
        ][shade];
    }
    let light = [132, 179, 223, 255][shade];
    let ch = |s: u32| (((rgb >> s) & 255) * light / 255) as u8;
    [ch(16), ch(8), ch(0), 255]
}
