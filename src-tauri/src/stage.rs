//! The window's picture of the model: Sculta's studio render with the studio taken away.
//!
//! Upstream paints every render on its own light backdrop, captions each view in a pixel
//! font and, in the four-view sheet, rules a crosshair between them. In a window that has
//! its own light and dark themes, captions and sidebar, all three are in the way: the
//! backdrop stays white in dark mode and shows as a square smaller than the pane. So the
//! window takes the model alone — the backdrop, captions and crosshair become transparent,
//! and the picture is cropped to the model — and lays it out itself. The agent's renders
//! (`apply --out`, `export`, `render`) are upstream's, untouched.
//!
//! Nothing here guesses: the backdrop is upstream's own formula (render.rs, `Framebuffer::
//! reset`), recomputed bit for bit, and the captions and crosshair are its fixed colours in
//! their fixed places. Every pixel of exactly the backdrop's colour for its row is studio,
//! including the ones caught between an edge line and the outline: the model's shading
//! (steel blue, at most 1.1× its base) does not reach the backdrop's near-white.

use std::io::Cursor;

/// The pixel-font caption colour and the four-view crosshair colour (render.rs).
const CAPTION: [u8; 3] = [70, 82, 102];
const CROSSHAIR: [u8; 3] = [196, 204, 218];
/// A caption sits at (+8, +8) of its view, five 2-px rows tall, at most five 8-px glyphs.
const CAPTION_BOX: (usize, usize, usize, usize) = (8, 8, 48, 10);

/// One picture for the window: an RGBA PNG, transparent around the model.
pub struct Picture {
    pub png: Vec<u8>,
}

/// Upstream's backdrop at row `y` of an image `h` rows tall — the same f32 arithmetic.
fn backdrop(y: usize, h: usize) -> [u8; 3] {
    let inv_h = 1.0f32 / (h.max(1) as f32);
    let t = y as f32 * inv_h;
    [(246.0 - 12.0 * t) as u8, (248.0 - 11.0 * t) as u8, (252.0 - 8.0 * t) as u8]
}

struct Rgb {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Rgb {
    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.w + x) * 3;
        [self.px[i], self.px[i + 1], self.px[i + 2]]
    }
}

fn decode(png_bytes: &[u8]) -> Result<Rgb, String> {
    let mut reader = png::Decoder::new(Cursor::new(png_bytes)).read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("render too large")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgb || info.bit_depth != png::BitDepth::Eight {
        return Err(format!("unexpected render format {:?} {:?}", info.color_type, info.bit_depth));
    }
    buf.truncate(info.buffer_size());
    Ok(Rgb { w: info.width as usize, h: info.height as usize, px: buf })
}

/// Which pixels are studio, not model.
fn studio_mask(img: &Rgb, quad: bool) -> Vec<bool> {
    let (w, h) = (img.w, img.h);
    let mut studio = vec![false; w * h];
    for y in 0..h {
        let bg = backdrop(y, h);
        for x in 0..w {
            studio[y * w + x] = img.at(x, y) == bg;
        }
    }
    // Captions, one per view, at the view's top-left.
    let views: Vec<(usize, usize)> =
        if quad { vec![(0, 0), (w / 2, 0), (0, h / 2), (w / 2, h / 2)] } else { vec![(0, 0)] };
    let (cx, cy, cw, ch) = CAPTION_BOX;
    for (vx, vy) in views {
        for y in (vy + cy)..(vy + cy + ch).min(h) {
            for x in (vx + cx)..(vx + cx + cw).min(w) {
                if img.at(x, y) == CAPTION {
                    studio[y * w + x] = true;
                }
            }
        }
    }
    if quad {
        let half = w / 2;
        for i in 0..w.min(h) {
            if img.at(i, half) == CROSSHAIR {
                studio[half * w + i] = true;
            }
            if img.at(half, i) == CROSSHAIR {
                studio[i * w + half] = true;
            }
        }
    }
    studio
}

/// The model's pixels inside `(x0, y0, x1, y1)`, cropped tight (one pixel of air), as RGBA.
fn cut(img: &Rgb, studio: &[bool], (x0, y0, x1, y1): (usize, usize, usize, usize)) -> Result<Picture, String> {
    let w = img.w;
    let (mut lx, mut ly, mut hx, mut hy) = (usize::MAX, usize::MAX, 0, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            if !studio[y * w + x] {
                lx = lx.min(x);
                ly = ly.min(y);
                hx = hx.max(x);
                hy = hy.max(y);
            }
        }
    }
    let (lx, ly, hx, hy) = if lx == usize::MAX {
        (x0, y0, x0, y0)
    } else {
        (lx.saturating_sub(1).max(x0), ly.saturating_sub(1).max(y0), (hx + 1).min(x1 - 1), (hy + 1).min(y1 - 1))
    };
    let (cw, ch) = (hx - lx + 1, hy - ly + 1);
    let mut rgba = Vec::with_capacity(cw * ch * 4);
    for y in ly..=hy {
        for x in lx..=hx {
            if studio[y * w + x] {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let [r, g, b] = img.at(x, y);
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
    }
    let mut png_bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png_bytes, cw as u32, ch as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&rgba).map_err(|e| e.to_string())?;
    }
    Ok(Picture { png: png_bytes })
}

/// Upstream's render, as the window shows it: one picture, or four for the four-view sheet
/// (front, right, top, iso — upstream's order, left to right, top to bottom).
pub fn pictures(render: &[u8], quad: bool) -> Result<Vec<Picture>, String> {
    let img = decode(render)?;
    let studio = studio_mask(&img, quad);
    let (w, h) = (img.w, img.h);
    if !quad {
        return Ok(vec![cut(&img, &studio, (0, 0, w, h))?]);
    }
    let (hw, hh) = (w / 2, h / 2);
    [(0, 0, hw, hh), (hw, 0, w, hh), (0, hh, hw, h), (hw, hh, w, h)]
        .into_iter()
        .map(|r| cut(&img, &studio, r))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba(p: &Picture) -> (u32, u32, Vec<u8>) {
        let mut r = png::Decoder::new(Cursor::new(&p.png)).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size().unwrap()];
        let info = r.next_frame(&mut buf).unwrap();
        buf.truncate(info.buffer_size());
        (info.width, info.height, buf)
    }

    fn render(view: &str) -> Vec<u8> {
        let mut s = crate::session::Session::new();
        let out = s.tool("eval", &serde_json::json!({ "code": "a = box(2, 1, 1)" }), None);
        assert!(!out.is_error, "{}", out.text);
        s.render(view, 384, None).expect("a render")
    }

    #[test]
    fn the_backdrop_and_caption_are_gone_and_the_model_is_whole() {
        let pics = pictures(&render("iso"), false).unwrap();
        assert_eq!(pics.len(), 1);
        let (w, h, px) = rgba(&pics[0]);
        // Cropped to the model: no longer the 384 square.
        assert!(w < 384 && h < 384, "{w}x{h}");
        // Every corner is air, the centre is model.
        let a = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize];
        assert_eq!((a(0, 0), a(w - 1, 0), a(0, h - 1), a(w - 1, h - 1)), (0, 0, 0, 0));
        assert_eq!(a(w / 2, h / 2), 255);
        // Nothing of the backdrop survives as an opaque pixel.
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                if px[i + 3] == 255 {
                    assert!(px[i] < 236 || px[i + 1] < 236, "a backdrop-like pixel at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn four_views_are_four_pictures() {
        let pics = pictures(&render("quad"), true).unwrap();
        assert_eq!(pics.len(), 4);
        for p in &pics {
            let (w, h, _) = rgba(p);
            assert!(w > 8 && h > 8 && w < 192 && h < 192, "{w}x{h}");
        }
    }

    #[test]
    fn the_backdrop_formula_is_upstreams() {
        // render.rs: first row (246, 248, 252), and it darkens downwards.
        assert_eq!(backdrop(0, 512), [246, 248, 252]);
        let last = backdrop(511, 512);
        assert!(last[0] < 236 && last[2] < 246, "{last:?}");
    }
}
