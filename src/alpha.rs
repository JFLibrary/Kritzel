// alpha -- transparency: the transparent colour, erasing and replacing pixels, the preview of a
// layer that is being erased, colour wells that show transparency
//
//   TRANSPARENT                          the colour "transparent" of the palette
//   is_transp(argb) -> bool              a colour without any opacity: painting with it erases
//   fade(argb, percent) -> argb          the colour with that much of its opacity (the slider's)
//   erase_row(dst, src)                  dst loses the share of its pixels that src covers
//   erase_by(dst, src, x, y)             the same with a surface at x, y
//   replace_by(dst, src, cov, x, y)      dst takes src's pixels, their transparency too
//                                        (cov: where, its alpha; None: everywhere in src)
//   preview_set(d, layer, key, rect, f)  the layer is shown as f leaves a copy of it
//   preview_end(d)                       it is shown as it is
//   preview_sweep(d)                     end of a pass: a preview nobody asked for ends
//   swatch(ui, id, argb, selected)       ui.swatch, with a checkerboard under what lets it through
//
// A colour with some opacity is blended over what is there, like everywhere; a colour with none
// would change nothing, so every tool erases with it: by the tool's coverage and the opacity
// slider.  That is how the lowest layer gets transparent areas too.
//
// What is being edited (a shape, a text box, floating pixels) is drawn over the canvas until it is
// committed.  Erasing cannot be drawn over something, and neither can pixels that replace what is
// below them: for those the document shows a changed copy of the layer instead (Preview).  The
// layer itself, the history and the document's version stay as they are.

use jflib::{gfx, ui};

use gfx::Surface;
use ui::*;

use crate::doc::{doc_damage, Doc};

/// "transparent": alpha 0 (not 0, which is an empty slot of the palette)
pub(crate) const TRANSPARENT: u32 = 0x00FF_FFFF;

/// painting with this colour erases
pub(crate) fn is_transp(argb: u32) -> bool {
    argb >> 24 == 0
}

/// fade(argb, percent) -- the alpha scaled; a colour that shows at all never becomes the transparent
/// one, which would erase
pub(crate) fn fade(argb: u32, percent: i32) -> u32 {
    if is_transp(argb) {
        return TRANSPARENT;
    }
    let a = ((argb >> 24) * percent as u32 / 100).max(1);
    a << 24 | (argb & 0x00FF_FFFF)
}

// round(v / 255)
#[inline(always)]
fn div255(v: u32) -> u32 {
    let t = v + 128;
    (t + (t >> 8)) >> 8
}

/// erase_row(dst, src) -- premultiplied dst times (1 - alpha of src)
pub(crate) fn erase_row(dst: &mut [u8], src: &[u8]) {
    for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
        match s[3] {
            0 => {}
            255 => d.copy_from_slice(&[0; 4]),
            a => {
                let ia = 255 - a as u32;
                for c in d.iter_mut() {
                    *c = div255(*c as u32 * ia) as u8;
                }
            }
        }
    }
}

// both(dst, src, x, y, f) -- f(row of dst, row of src, src row number, src column) for the part of
// src at x, y that lies inside dst
fn both(dst: &mut Surface, src: &Surface, x: i32, y: i32, mut f: impl FnMut(&mut [u8], &[u8], usize, usize)) {
    let x0 = x.max(0) as i64;
    let x1 = (x as i64 + src.w as i64).min(dst.w as i64);
    if x1 <= x0 {
        return;
    }
    let n = (x1 - x0) as usize * 4;
    let sx = (x0 - x as i64) as usize;
    for r in 0..src.h.max(0) {
        let dy = y as i64 + r as i64;
        if dy < 0 || dy >= dst.h as i64 {
            continue;
        }
        let d = dy as usize * dst.stride as usize + x0 as usize * 4;
        let s = r as usize * src.stride as usize + sx * 4;
        f(&mut dst.px[d..d + n], &src.px[s..s + n], r as usize, sx);
    }
}

/// erase_by(dst, src, x, y) -- dst loses what src, placed at x, y, covers
pub(crate) fn erase_by(dst: &mut Surface, src: &Surface, x: i32, y: i32) {
    both(dst, src, x, y, |d, s, _, _| erase_row(d, s));
}

/// replace_by(dst, src, cov, x, y) -- the pixels of dst become src's where cov (as large as src)
/// covers them, also the transparent ones; a half covered pixel keeps half of what it was
pub(crate) fn replace_by(dst: &mut Surface, src: &Surface, cov: Option<&Surface>, x: i32, y: i32) {
    both(dst, src, x, y, |d, s, row, col| {
        let Some(c) = cov else {
            d.copy_from_slice(s);
            return;
        };
        let o = row * c.stride as usize + col * 4;
        erase_row(d, &c.px[o..o + s.len()]);
        for (d, s) in d.iter_mut().zip(s) {
            *d = d.saturating_add(*s);
        }
    });
}

// ------------------------------------------------------------------ preview

/// a copy of one layer with a change that is not committed yet, shown in place of the layer
#[derive(Default)]
pub(crate) struct Preview {
    on: bool,
    used: bool,
    layer: i32,
    sf: Surface,
    /// where sf differs from the layer
    rect: [i32; 4],
    /// what was drawn into sf, and the document version it was copied from
    key: u32,
    ver: u32,
}

impl Preview {
    /// the layer that is replaced, and by what
    pub(crate) fn shown(&self) -> Option<(usize, &Surface)> {
        if self.on { Some((self.layer as usize, &self.sf)) } else { None }
    }
}

/// preview_set(layer, key, rect, draw) -- show the layer as draw changes a copy of it (inside rect:
/// x0, y0, x1, y1); the same key again draws nothing
pub(crate) fn preview_set(d: &mut Doc, layer: i32, key: u32, rect: [i32; 4], draw: impl FnOnce(&mut Surface)) {
    let ver = crate::doc::doc_version(d);
    let r = [rect[0].max(0), rect[1].max(0), rect[2].min(d.w), rect[3].min(d.h)];
    let pv = &mut d.pv;
    pv.used = true;
    let same = pv.on && pv.layer == layer && pv.ver == ver;
    if same && pv.key == key {
        return;
    }
    let old = if pv.on { pv.rect } else { [0; 4] };
    let src = &d.layers[layer as usize];
    if same {
        // only the last change goes
        let [x0, y0, x1, y1] = pv.rect;
        if x1 > x0 {
            let s = src.stride as usize;
            for y in y0..y1 {
                let o = y as usize * s;
                let (a, b) = (o + x0 as usize * 4, o + x1 as usize * 4);
                pv.sf.px[a..b].copy_from_slice(&src.px[a..b]);
            }
        }
    } else {
        pv.sf = Surface { px: src.px.clone(), ..*src };
    }
    pv.on = true;
    pv.layer = layer;
    pv.key = key;
    pv.ver = ver;
    pv.rect = r;
    if r[2] > r[0] && r[3] > r[1] {
        draw(&mut pv.sf);
    }
    doc_damage(d, old[0], old[1], old[2], old[3]);
    doc_damage(d, r[0], r[1], r[2], r[3]);
}

/// preview_end() -- the layer is shown as it is
pub(crate) fn preview_end(d: &mut Doc) {
    if !d.pv.on {
        return;
    }
    let r = d.pv.rect;
    d.pv = Preview::default();
    doc_damage(d, r[0], r[1], r[2], r[3]);
}

/// preview_sweep() -- after the overlays of a pass: what no tool asked for in it ends
pub(crate) fn preview_sweep(d: &mut Doc) {
    if d.pv.on && !d.pv.used {
        preview_end(d);
    }
    d.pv.used = false;
}

// ------------------------------------------------------------------ colour wells

/// swatch(id, argb, selected) -> EV_* -- the style's colour well; a colour that lets something
/// through lies on a checkerboard there (the styles draw it on the bar, "transparent" as an empty
/// slot)
pub(crate) fn swatch(ui: &mut Ui, id: u32, argb: u32, selected: bool) -> u32 {
    let ev = ui.swatch(id, argb, selected);
    if argb == 0 || argb >> 24 == 255 {
        return ev;
    }
    let r = ui.last_rect();
    // inside the well's border: a disc with round wells (winui), else a rectangle
    let round = ui.style.name() == "winui";
    let m = ui.dp(4);
    let b = [r[0] + m, r[1] + m, r[2] - m - m, r[3] - m - m];
    let cell = ui.dp(4).max(2);
    let well = |ui: &mut Ui, c: u32| {
        ui.draw_color(c);
        if round {
            let rad = b[2].min(b[3]) << 7;
            ui.draw_circle((b[0] << 8) + (b[2] << 7), (b[1] << 8) + (b[3] << 7), rad, 0);
        } else {
            ui.draw_rect(b[0], b[1], b[2], b[3]);
        }
    };
    well(ui, 0xFFFF_FFFF);
    // the grey cells, counted from the middle
    let (mx, my) = (b[0] + b[2] / 2, b[1] + b[3] / 2);
    let (nx, ny) = (b[2] / 2 / cell + 1, b[3] / 2 / cell + 1);
    for j in -ny..ny {
        for i in -nx..nx {
            if (i + j) & 1 == 0 {
                continue;
            }
            let (x0, y0) = ((mx + i * cell).max(b[0]), (my + j * cell).max(b[1]));
            let (x1, y1) = ((mx + (i + 1) * cell).min(b[0] + b[2]), (my + (j + 1) * cell).min(b[1] + b[3]));
            if x1 > x0 && y1 > y0 {
                ui.draw_clip(x0, y0, x1 - x0, y1 - y0);
                well(ui, 0xFFB8_B8B8);
                ui.draw_unclip();
            }
        }
    }
    if !is_transp(argb) {
        well(ui, argb);
    }
    ev
}
