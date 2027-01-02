//! Grayscale drawing and the list-style screen layout (e-ink friendly: no animation).
use crate::usb::Usb;
use fontdue::{Font, FontSettings};

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![255; w * h] }
    }

    pub fn fill(&mut self, r: Rect, v: u8) {
        let x0 = r.x.clamp(0, self.w as i32) as usize;
        let x1 = (r.x + r.w).clamp(0, self.w as i32) as usize;
        for y in r.y.max(0)..(r.y + r.h).min(self.h as i32) {
            self.px[y as usize * self.w..][x0..x1.max(x0)].fill(v);
        }
    }

    pub fn frame(&mut self, r: Rect, t: i32, v: u8) {
        self.fill(Rect { h: t, ..r }, v);
        self.fill(Rect { y: r.y + r.h - t, h: t, ..r }, v);
        self.fill(Rect { w: t, ..r }, v);
        self.fill(Rect { x: r.x + r.w - t, w: t, ..r }, v);
    }

    /// Draws one line and returns its width. `base` is the text baseline.
    pub fn text(&mut self, f: &Font, size: f32, x: i32, base: i32, ink: u8, s: &str) -> i32 {
        self.styled(f,size,x,base,ink,s,0)
    }
    pub fn styled(&mut self,f:&Font,size:f32,x:i32,base:i32,ink:u8,s:&str,style:u8)->i32{
        let mut pen = x as f32;
        for c in s.chars() {
            thread_local!{static GLYPHS:std::cell::RefCell<std::collections::HashMap<(usize,u32,char),std::rc::Rc<(fontdue::Metrics,Vec<u8>)>>>=Default::default();}
            let cached=GLYPHS.with(|g|{
                let mut g=g.borrow_mut();
                if g.len()>=1300 {g.clear()}
                g.entry((f.file_hash(),size.to_bits(),c)).or_insert_with(||std::rc::Rc::new(f.rasterize(c,size))).clone()
            });
            let (m,bmp)=cached.as_ref();
            let gx = pen.round() as i32 + m.xmin;
            let gy = base - m.height as i32 - m.ymin;
            if style==0 && gx>=0 && gy>=0 && gx as usize+m.width<=self.w && gy as usize+m.height<=self.h {
                if m.width==0{pen+=m.advance_width;continue}
                for (row,mask) in bmp.chunks_exact(m.width).enumerate(){
                    let start=(gy as usize+row)*self.w+gx as usize;
                    let dst=&mut self.px[start..start+m.width];
                    if ink==0{
                        for (d,&a) in dst.iter_mut().zip(mask){*d=((*d as u16*(255-a as u16))/255) as u8}
                    }else{
                        for (d,&a) in dst.iter_mut().zip(mask){*d=((*d as u32*(255-a as u32)+ink as u32*a as u32)/255)as u8}
                    }
                }
                pen+=m.advance_width;continue
            }
            for (i, &a) in bmp.iter().enumerate() {
                let py=gy+(i/m.width)as i32;
                let px=gx+(i%m.width)as i32+if style&1!=0{(base-py)/5}else{0};
                if a > 0 && px >= 0 && py >= 0 && px < self.w as i32 && py < self.h as i32 {
                    if style&2!=0 && px as usize+1<self.w {let q=py as usize*self.w+px as usize+1;self.px[q]=self.px[q].min(255-a)}
                    let d = &mut self.px[py as usize * self.w + px as usize];
                    *d = ((*d as u32 * (255 - a as u32) + ink as u32 * a as u32) / 255) as u8;
                }
            }
            pen += m.advance_width;
        }
        (pen - x as f32).ceil() as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Net {
    Airplane,
    #[default]
    Disconnected,
    /// Connected, with 1 to 3 arcs lit.
    Wifi(u8),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Status {
    pub time: String,
    /// Such as "59%", or empty if unknown.
    pub battery: String,
    pub net: Net,
    pub charging: bool,
}

impl Canvas {
    /// Fill a square icon from an inside/outside test on 0..1 coordinates, antialiased.
    fn shape(&mut self, r: Rect, ink: u8, inside: impl Fn(f32, f32) -> bool) {
        for y in r.y.max(0)..(r.y + r.h).min(self.h as i32) {
            for x in r.x.max(0)..(r.x + r.w).min(self.w as i32) {
                let mut n = 0;
                for i in 0..16 {
                    let u = ((x - r.x) as f32 + (i % 4) as f32 / 4.0 + 0.125) / r.w as f32;
                    let v = ((y - r.y) as f32 + (i / 4) as f32 / 4.0 + 0.125) / r.h as f32;
                    n += inside(u, v) as u32;
                }
                let d = &mut self.px[y as usize * self.w + x as usize];
                *d = ((*d as u32 * (16 - n) + ink as u32 * n) / 16) as u8;
            }
        }
    }

    fn net_icon(&mut self, r: Rect, net: Net) {
        if net == Net::Airplane {
            return self.shape(r, 0, |u, v| {
                let d = (u - 0.5).abs();
                let nose = if v < 0.14 { 0.075 * (1.0 - ((0.14 - v) / 0.12).powi(2)).max(0.0).sqrt() } else { 0.075 };
                (d <= nose && (0.02..0.93).contains(&v))
                    || (d <= 0.48 && v >= 0.32 + 0.66 * d && v <= 0.56 + 0.30 * d)
                    || (d <= 0.22 && v >= 0.76 + 0.70 * d && v <= 0.90 + 0.35 * d)
            });
        }
        let lit = if let Net::Wifi(n) = net { n } else { 0 };
        for arc in 0..=3u8 {
            let on = arc <= lit && net != Net::Disconnected;
            self.shape(r, if on { 0 } else { 185 }, |u, v| {
                let (dx, dy) = (u - 0.5, 0.88 - v);
                let dist = dx.hypot(dy);
                if arc == 0 {
                    return dist <= 0.09;
                }
                let mid = 0.04 + 0.22 * arc as f32;
                dy >= dx.abs() && (dist - mid).abs() <= 0.055
            });
        }
        if net == Net::Disconnected {
            self.shape(r, 0, |u, v| (u - v).abs() <= 0.05 && (0.12..0.92).contains(&u));
        }
    }
}

pub fn width(f: &Font, size: f32, s: &str) -> i32 {
    s.chars().map(|c| f.metrics(c, size).advance_width).sum::<f32>().ceil() as i32
}

/// Shorten with an ellipsis so the text fits in `max` pixels.
pub fn fit(f: &Font, size: f32, s: &str, max: i32) -> String {
    if width(f, size, s) <= max {
        return s.to_string();
    }
    let mut used=f.metrics('…',size).advance_width;
    if used>max as f32{return String::new()}
    let mut end=0;
    for(i,ch)in s.char_indices(){
        used+=f.metrics(ch,size).advance_width;
        if used>max as f32{break}
        end=i+ch.len_utf8();
    }
    format!("{}…",s[..end].trim_end())
}

/// Break into lines at spaces. The last line is shortened if there is more.
pub fn wrap(f: &Font, size: f32, s: &str, max: i32, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut words = s.split_whitespace().peekable();
    while words.peek().is_some() && out.len() < lines {
        if out.len() + 1 == lines {
            out.push(fit(f, size, &words.by_ref().collect::<Vec<_>>().join(" "), max));
            break;
        }
        let mut line = words.next().unwrap().to_string();
        while let Some(w) = words.peek() {
            let longer = format!("{line} {w}");
            if width(f, size, &longer) > max {
                break;
            }
            line = longer;
            words.next();
        }
        out.push(fit(f, size, &line, max));
    }
    out
}

pub fn load_font(paths: &[&str]) -> Option<Font> {
    paths.iter().find_map(|p| {
        Font::from_bytes(std::fs::read(p).ok()?, FontSettings::default()).ok()
    })
}

pub struct Fonts {
    pub regular: Font,
    pub bold: Font,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Back,
    Prev,
    Next,
    Row(usize),
    Book(usize),
    Minus(usize),
    Plus(usize),
    /// A place on the slider, 0 to 100.
    Slide(i32),
    Key(char),
    Shift,
    Symbols,
    Delete,
    Enter,
    /// The button of the USB bar.
    Usb,
}

pub struct Row {
    pub label: String,
    /// Right-hand text, such as a value or ">" for a submenu.
    pub value: String,
    pub stepper: bool,
    /// Draws a slider at this position (0 to 100) and nothing else.
    pub slider: Option<i32>,
}

#[derive(Clone, Copy)]
pub struct View<'a> {
    pub title: &'a str,
    pub back: bool,
    pub status: &'a Status,
    pub rows: &'a [Row],
    pub page: usize,
    pub message: &'a str,
    /// Shown at the bottom, unless the page buttons are there.
    pub usb: Usb,
    /// Books with covers, above the rows.
    pub shelf: &'a [Cover<'a>],
}

#[derive(Clone, Copy)]
pub struct Cover<'a> {
    pub name: &'a str,
    pub note: &'a str,
    pub picture: Option<&'a Canvas>,
}

/// Largest size of a cover file, in pixels of the 600x800 screen.
pub const COVER: (usize, usize) = (164, 236);
/// Size of a cover on the home screen, and the width of its column.
pub const THUMB: (usize, usize) = (74, 106);
const COLUMN: i32 = 168;
const SHELF: i32 = 202;

const HEAD: i32 = 88;
const ROW: i32 = 88;
const FOOT: i32 = 96;
const PAD: i32 = 28;

pub fn per_page(w: usize, h: usize) -> usize {
    let s = w as f32 / 600.0;
    (((h as f32 / s) as i32 - HEAD - FOOT) / ROW).max(1) as usize
}

/// The free space under a short list of rows.
pub fn below(w: usize, h: usize, rows: usize) -> Rect {
    let k = |n: i32| (n as f32 * w as f32 / 600.0).round() as i32;
    let y = k(HEAD) + k(ROW) * rows as i32 + k(24);
    Rect { x: k(PAD), y, w: w as i32 - 2 * k(PAD), h: h as i32 - y - k(24) }
}

/// Height of the USB bar.
pub fn bar(w: usize) -> i32 {
    (FOOT as f32 * w as f32 / 600.0).round() as i32
}

pub fn pages(rows: usize, per: usize) -> usize {
    rows.div_ceil(per).max(1)
}

/// Draw a whole screen; returns the touch areas.
pub fn draw(c: &mut Canvas, f: &Fonts, v: &View) -> Vec<(Rect, Hit)> {
    let s = c.w as f32 / 600.0;
    let k = |n: i32| (n as f32 * s).round() as i32;
    let fs = |n: f32| n * s;
    let (w, h) = (c.w as i32, c.h as i32);
    let mut hits = Vec::new();
    c.px.fill(255);

    // Header
    let mut x = k(PAD);
    if v.back {
        c.text(&f.bold, fs(40.0), x, k(58), 0, "‹");
        x += k(36);
        hits.push((Rect { x: 0, y: 0, w: w * 2 / 3, h: k(HEAD) }, Hit::Back));
    }
    let mut cw = width(&f.regular, fs(22.0), &v.status.battery);
    c.text(&f.regular, fs(22.0), w - k(PAD) - cw, k(54), 0, &v.status.battery);
    if v.status.charging {
        cw += k(20);
        let bolt = Rect { x: w - k(PAD) - cw, y: k(33), w: k(16), h: k(26) };
        c.shape(bolt, 0, |u, v| {
            // Two mirrored triangles make a lightning bolt.
            let half = |u: f32, v: f32| (0.0..=0.58).contains(&v) && u <= 0.72 - 0.35 * v && u >= 0.72 - 1.17 * v;
            half(u, v) || half(1.0 - u, 1.0 - v)
        });
        cw += k(2);
    }
    if cw > 0 {
        cw += k(16);
    }
    cw += width(&f.regular, fs(22.0), &v.status.time);
    c.text(&f.regular, fs(22.0), w - k(PAD) - cw, k(54), 0, &v.status.time);
    let icon = k(30);
    cw += icon + k(14);
    let title = fit(&f.bold, fs(32.0), v.title, w - k(PAD) - cw - k(16) - x);
    c.text(&f.bold, fs(32.0), x, k(56), 0, &title);
    c.fill(Rect { x: 0, y: k(HEAD) - k(3), w, h: k(3) }, 0);

    // Books
    let top = if v.shelf.is_empty() { HEAD } else { HEAD + SHELF };
    let (bw, bh) = (k(THUMB.0 as i32), k(THUMB.1 as i32));
    let col = k(COLUMN);
    let gap = (w - 2 * k(PAD) - 3 * col) / 2;
    for (i, b) in v.shelf.iter().take(3).enumerate() {
        let spot = Rect { x: k(PAD) + i as i32 * (col + gap), y: k(HEAD) + k(16), w: bw, h: bh };
        let name = wrap(&f.regular, fs(19.0), b.name, col, 2);
        if let Some(p) = b.picture.filter(|p| p.w as i32 <= bw && p.h as i32 <= bh) {
            let (x, y) = (spot.x, spot.y + bh - p.h as i32);
            for (n, line) in p.px.chunks_exact(p.w).enumerate() {
                let at = (y as usize + n) * c.w + x as usize;
                c.px[at..at + p.w].copy_from_slice(line);
            }
            c.frame(Rect { x: x - 1, y: y - 1, w: p.w as i32 + 2, h: p.h as i32 + 2 }, 1, 100);
        } else {
            c.frame(spot, k(2), 0);
            let initial: String = b.name.chars().take(1).collect();
            let tw = width(&f.bold, fs(44.0), &initial);
            c.text(&f.bold, fs(44.0), spot.x + (bw - tw) / 2, spot.y + k(68), 0, &initial);
        }
        for (n, l) in name.iter().enumerate() {
            c.text(&f.regular, fs(19.0), spot.x, spot.y + bh + k(26) + n as i32 * k(22), 0, l);
        }
        c.text(&f.regular, fs(20.0), spot.x + bw + k(12), spot.y + bh - k(4), 70, b.note);
        hits.push((Rect { x: spot.x - gap / 2, y: k(HEAD), w: col + gap, h: k(SHELF) }, Hit::Book(i)));
    }
    if !v.shelf.is_empty() {
        c.fill(Rect { x: k(PAD), y: k(top) - k(1), w: w - 2 * k(PAD), h: k(1).max(1) }, 160);
    }

    // Rows
    let per = per_page(c.w, c.h);
    let first = v.page * per;
    for (n, row) in v.rows.iter().enumerate().skip(first).take(per) {
        let y = k(top) + k(ROW) * (n - first) as i32;
        let base = y + k(55);
        let area = Rect { x: 0, y, w, h: k(ROW) };
        let mut right = w - k(PAD);
        if let Some(at) = row.slider {
            let bar = Rect { x: k(PAD), y: y + k(24), w: w - 2 * k(PAD), h: k(40) };
            let inner = bar.w - k(8);
            c.frame(bar, k(2), 0);
            c.fill(Rect { x: bar.x + k(4), y: bar.y + k(4), w: inner * at.clamp(0, 100) / 100, h: bar.h - k(8) }, 0);
            for q in 1..4 {
                let x = bar.x + k(4) + inner * q / 4;
                c.fill(Rect { x, y: bar.y + k(4), w: k(1).max(1), h: bar.h - k(8) }, if q * 25 < at { 255 } else { 160 });
            }
            // One narrow strip for each level; the ends reach the edges of the screen
            let x_of = |l: i32| bar.x + k(4) + (inner * (2 * l - 1)) / 200;
            for l in 0..=100 {
                let (a, b) = (if l == 0 { 0 } else { x_of(l) }, if l == 100 { w } else { x_of(l + 1) });
                hits.push((Rect { x: a, y, w: b - a, h: k(ROW) }, Hit::Slide(l)));
            }
            continue;
        }
        if row.stepper {
            let b = k(64);
            let by = y + (k(ROW) - b) / 2;
            let plus = Rect { x: right - b, y: by, w: b, h: b };
            let vw = k(84);
            let minus = Rect { x: plus.x - vw - b, y: by, w: b, h: b };
            for (r, t) in [(plus, "+"), (minus, "–")] {
                c.frame(r, k(2), 0);
                let tw = width(&f.bold, fs(34.0), t);
                c.text(&f.bold, fs(34.0), r.x + (b - tw) / 2, r.y + k(44), 0, t);
            }
            let tw = width(&f.regular, fs(26.0), &row.value);
            c.text(&f.regular, fs(26.0), plus.x - (vw + tw) / 2, base, 0, &row.value);
            hits.push((plus, Hit::Plus(n)));
            hits.push((minus, Hit::Minus(n)));
            right = minus.x;
        } else {
            if !row.value.is_empty() {
                let tw = width(&f.regular, fs(26.0), &row.value);
                right -= tw;
                c.text(&f.regular, fs(26.0), right, base, 70, &row.value);
            }
            hits.push((area, Hit::Row(n)));
        }
        let label = fit(&f.regular, fs(29.0), &row.label, right - k(PAD) - k(16));
        c.text(&f.regular, fs(29.0), k(PAD), base, 0, &label);
        c.fill(Rect { x: k(PAD), y: y + k(ROW) - k(1), w: w - 2 * k(PAD), h: k(1).max(1) }, 160);
    }

    // Footer: paging, with the message line above it
    let total = pages(v.rows.len(), per);
    let fy = h - k(FOOT);
    if total > 1 {
        let bw = k(150);
        let r = |x| Rect { x, y: fy + k(34), w: bw, h: k(54) };
        let (p, n) = (r(k(PAD)), r(w - k(PAD) - bw));
        for (r, t, hit, on) in [(p, "Previous", Hit::Prev, v.page > 0), (n, "Next", Hit::Next, v.page + 1 < total)] {
            if on {
                c.frame(r, k(2), 0);
                let tw = width(&f.regular, fs(24.0), t);
                c.text(&f.regular, fs(24.0), r.x + (bw - tw) / 2, r.y + k(36), 0, t);
                hits.push((r, hit));
            }
        }
        let t = format!("{} / {}", v.page + 1, total);
        let tw = width(&f.regular, fs(24.0), &t);
        c.text(&f.regular, fs(24.0), (w - tw) / 2, fy + k(70), 0, &t);
    }
    if total == 1 && v.usb != Usb::Off {
        let full = v.status.battery == "100%" && !v.status.charging;
        let ssh = format!("root@{}", crate::usb::ADDRESS);
        let (title, hint, action) = match v.usb {
            Usb::Ejected if full => ("USB ejected", "Safe to unplug. Fully charged.", "Reconnect"),
            Usb::Ejected => ("USB ejected", "Safe to unplug. Charging.", "Reconnect"),
            Usb::Charging if full => ("Fully charged", "Not connected to a computer", ""),
            Usb::Charging => ("Charging", "Not connected to a computer", ""),
            Usb::Ssh => ("SSH over USB", ssh.as_str(), "Use files"),
            Usb::ChargeOnly => ("Charging only", "Files are not shared", "Use files"),
            _ => ("Connected by USB", "Finish copying files before ejecting", "Eject"),
        };
        c.fill(Rect { x: 0, y: fy, w, h: k(3) }, 0);
        let bw = if action.is_empty() { 0 } else { k(164) };
        let b = Rect { x: w - k(PAD) - bw, y: fy + k(20), w: bw, h: k(60) };
        if bw > 0 {
            c.frame(b, k(2), 0);
            let tw = width(&f.bold, fs(24.0), action);
            c.text(&f.bold, fs(24.0), b.x + (b.w - tw) / 2, b.y + k(39), 0, action);
            // Easier to hit than the button alone
            hits.push((Rect { x: b.x - k(14), y: fy, w: w - b.x + k(14), h: k(FOOT) }, Hit::Usb));
        }
        c.text(&f.bold, fs(24.0), k(PAD), fy + k(45), 0, title);
        let note = if v.message.is_empty() { hint } else { v.message };
        let note = fit(&f.regular, fs(20.0), note, b.x - k(PAD) - k(16));
        c.text(&f.regular, fs(20.0), k(PAD), fy + k(74), 0, &note);
    } else if !v.message.is_empty() {
        let m = fit(&f.regular, fs(22.0), v.message, w - 2 * k(PAD));
        let tw = width(&f.regular, fs(22.0), &m);
        c.text(&f.regular, fs(22.0), (w - tw) / 2, fy + k(24), 0, &m);
    }
    hits
}

pub fn hit(hits: &[(Rect, Hit)], x: i32, y: i32) -> Option<Hit> {
    hits.iter().find(|(r, _)| r.contains(x, y)).map(|(_, h)| h.clone())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layer {
    Lower,
    Upper,
    Symbols,
    /// Number pad.
    Digits,
}

pub(super) const LETTERS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm"];
const DIGITS: [&str; 4] = ["123", "456", "789", "0"];
pub(super) const SYMBOLS: [&str; 4] = ["!@#$%^&*()", "-_=+[]{}\\|", ";:'\",.<>/", "?~`"];

/// Password entry with an on-screen keyboard.
pub fn draw_keyboard(c: &mut Canvas, f: &Fonts, v: &View, text: &str, layer: Layer) -> Vec<(Rect, Hit)> {
    let mut hits = draw(c, f, &View { message: "", usb: Usb::Off, ..*v });
    let s = c.w as f32 / 600.0;
    let k = |n: i32| (n as f32 * s).round() as i32;
    let (w, h) = (c.w as i32, c.h as i32);

    let field = Rect { x: k(PAD), y: k(170), w: w - 2 * k(PAD), h: k(70) };
    c.text(&f.regular, 24.0 * s, k(PAD), k(146), 70, if layer == Layer::Digits { "Port, from 1024 to 65535" } else { "Password" });
    c.frame(field, k(2), 0);
    // Show the end of long passwords, where typing happens.
    let max = field.w - k(40);
    let mut shown = text;
    while width(&f.regular, 30.0 * s, shown) > max {
        let mut it = shown.chars();
        it.next();
        shown = it.as_str();
    }
    let tw = c.text(&f.regular, 30.0 * s, field.x + k(16), field.y + k(46), 0, shown);
    c.fill(Rect { x: field.x + k(18) + tw, y: field.y + k(16), w: k(2), h: k(38) }, 0);

    let m = fit(&f.regular, 22.0 * s, v.message, w - 2 * k(PAD));
    c.text(&f.regular, 22.0 * s, k(PAD), k(280), 0, &m);

    let key_h = k(80);
    let top = h - 5 * key_h - k(8);
    let gap = k(3);
    let unit = w as f32 / 10.0;
    let mut key = |x: f32, row: i32, span: f32, label: &str, hit: Hit, dark: bool| {
        let r = Rect { x: (x * unit) as i32, y: top + row * key_h, w: (span * unit) as i32, h: key_h };
        let b = Rect { x: r.x + gap, y: r.y + gap, w: r.w - 2 * gap, h: r.h - 2 * gap };
        c.fill(b, if dark { 0 } else { 235 });
        let size = if label.chars().count() > 1 { 23.0 } else { 32.0 } * s;
        let lw = width(&f.regular, size, label);
        c.text(&f.regular, size, b.x + (b.w - lw) / 2, b.y + k(48), if dark { 255 } else { 0 }, label);
        hits.push((r, hit));
    };
    let pad = layer == Layer::Digits;
    let rows = match layer {
        Layer::Symbols => SYMBOLS,
        Layer::Digits => DIGITS,
        _ => LETTERS,
    };
    let span = if pad { 2.0 } else { 1.0 };
    for (row, chars) in rows.iter().enumerate() {
        let n = chars.chars().count() as f32;
        for (i, ch) in chars.chars().enumerate() {
            let ch = if layer == Layer::Upper { ch.to_ascii_uppercase() } else { ch };
            key((10.0 - n * span) / 2.0 + i as f32 * span, row as i32, span, &ch.to_string(), Hit::Key(ch), false);
        }
    }
    if pad {
        key(0.0, 4, 5.0, "Delete", Hit::Delete, false);
        key(5.0, 4, 5.0, "Save", Hit::Enter, true);
        return hits;
    }
    if layer != Layer::Symbols {
        key(0.0, 3, 1.5, "Shift", Hit::Shift, layer == Layer::Upper);
    }
    key(8.5, 3, 1.5, "Del", Hit::Delete, false);
    key(0.0, 4, 2.0, if layer == Layer::Symbols { "abc" } else { "#+=" }, Hit::Symbols, false);
    key(2.0, 4, 5.5, "Space", Hit::Key(' '), false);
    key(7.5, 4, 2.5, "Join", Hit::Enter, true);
    hits
}

/// Areas that differ between two frames, so only those parts of the screen refresh.
pub fn changed(old: &Canvas, new: &Canvas) -> Vec<Rect> {
    let mut out: Vec<Rect> = Vec::new();
    for y in 0..new.h {
        let (a, b) = (&old.px[y * new.w..][..new.w], &new.px[y * new.w..][..new.w]);
        if a==b{continue}
        let Some(x0) = a.iter().zip(b).position(|(p, q)| p != q) else { continue };
        let x1 = a.iter().zip(b).rposition(|(p, q)| p != q).unwrap() + 1;
        let (x0, x1, y) = (x0 as i32, x1 as i32, y as i32);
        match out.last_mut() {
            Some(r) if y - (r.y + r.h) < 12 => {
                let right = (r.x + r.w).max(x1);
                r.x = r.x.min(x0);
                r.w = right - r.x;
                r.h = y + 1 - r.y;
            }
            _ => out.push(Rect { x: x0, y, w: x1 - x0, h: 1 }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_printable_character_can_be_typed() {
        let all: String = LETTERS.concat() + &LETTERS.concat().to_uppercase() + &SYMBOLS.concat() + " ";
        for c in ' '..='~' {
            assert!(all.contains(c), "missing {c:?}");
        }
    }

    #[test]
    fn only_changed_areas() {
        let a = Canvas::new(100, 100);
        let mut b = Canvas::new(100, 100);
        assert!(changed(&a, &b).is_empty());
        let (p, q) = (Rect { x: 5, y: 5, w: 10, h: 4 }, Rect { x: 50, y: 60, w: 20, h: 8 });
        b.fill(p, 0);
        b.fill(q, 0);
        assert_eq!(changed(&a, &b), [p, q]);
    }
}
