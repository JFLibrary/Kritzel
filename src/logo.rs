// logo -- Kritzel's logo in the title bar: the private code point IC_LOGO, drawn through ui::icon_hook from
// res/titlebar/SIZE.png (the title bar icon's 16 DIP at 100 to 300 %; made from res/logo/kritzel-small.svg up to
// 40 px and kritzel.svg above).  The exe, Linux and MSIX icons are res/app.ico and res/app_SIZE.png.

use alloc::rc::Rc;
use alloc::vec::Vec;

use jflib::gfx::Surface;
use jflib::img_png;
use jflib::ui::{Gfx, Ui};

/// the logo as an icon (titlebar_begin)
pub(crate) const IC_LOGO: u32 = 0x10_F300;

/// ascending sizes
static PNGS: [&[u8]; 7] = [
    include_bytes!("../res/titlebar/16.png"),
    include_bytes!("../res/titlebar/20.png"),
    include_bytes!("../res/titlebar/24.png"),
    include_bytes!("../res/titlebar/28.png"),
    include_bytes!("../res/titlebar/32.png"),
    include_bytes!("../res/titlebar/40.png"),
    include_bytes!("../res/titlebar/48.png"),
];

/// draw IC_LOGO from now on: the largest picture that fits, 1:1 and centred in the icon's em box (an em box below
/// 16 px scales the smallest one)
pub(crate) fn install(ui: &mut Ui) {
    let pics: Vec<Surface> = PNGS.iter().filter_map(|d| img_png::decode_pargb(d)).collect();
    ui.icon_hook(Some(Rc::new(move |g: &mut Gfx, cp: u32, x: i32, y: i32, size: i32, _argb: u32| {
        if cp != IC_LOGO {
            return false;
        }
        let em = (size + 128) >> 8;
        let Some(p) = pics.iter().rev().find(|p| p.w <= em).or(pics.first()) else { return false };
        let s = p.w.min(em);
        // x, y have the origin applied, blit_scaled adds it again
        let (px, py) = (x - g.dc.ox + (em - s) / 2, y - g.dc.oy + (em - s) / 2);
        g.dc.blit_scaled(g.sf, p, px, py, s, s);
        true
    })));
}
