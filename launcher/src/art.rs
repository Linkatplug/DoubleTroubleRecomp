//! Visuels du launcher, lus à l'exécution dans la copie du jeu du joueur (jamais embarqués) :
//! décors PCX pour la bannière, logo tiré de BUDTTLE2.FLC, curseur POINTER.PCX pour l'icône.
//! Si les fichiers manquent, le launcher garde un thème sans image.

use std::path::Path;

/// image RGBA 8 bits, alpha non prémultiplié
pub struct Rgba {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

/// image indexée 8 bits + palette RGB 0..255
struct Indexed {
    w: usize,
    h: usize,
    px: Vec<u8>,
    pal: [[u8; 3]; 256],
}

impl Indexed {
    fn to_rgba(&self, x0: usize, y0: usize, w: usize, h: usize, alpha: impl Fn(u8, [u8; 3]) -> u8) -> Rgba {
        let mut px = Vec::with_capacity(w * h * 4);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = self.px[y * self.w + x];
                let c = self.pal[i as usize];
                px.extend_from_slice(&[c[0], c[1], c[2], alpha(i, c)]);
            }
        }
        Rgba { w, h, px }
    }
}

fn u16le(d: &[u8], o: usize) -> usize {
    d.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).unwrap_or(0)
}
fn u32le(d: &[u8], o: usize) -> usize {
    d.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).unwrap_or(0)
}

/// PCX 8 bits RLE + palette de fin de fichier (même lecture que le jeu : DAC VGA 6 bits)
fn decode_pcx(d: &[u8]) -> Option<Indexed> {
    if d.len() < 128 + 769 || d[0] != 0x0A || d[3] != 8 {
        return None;
    }
    let (x0, y0, x1, y1) = (u16le(d, 4), u16le(d, 6), u16le(d, 8), u16le(d, 10));
    let (w, h) = (x1.checked_sub(x0)? + 1, y1.checked_sub(y0)? + 1);
    let bpl = match u16le(d, 66) {
        0 => w,
        n => n,
    };
    let need = bpl * h;
    let mut out = vec![0u8; need];
    let (mut i, mut o) = (128, 0);
    let end_data = d.len() - 769;
    while o < need && i < end_data {
        let b = d[i];
        i += 1;
        if b >= 0xC0 {
            let n = (b - 0xC0) as usize;
            let v = d.get(i).copied().unwrap_or(0);
            i += 1;
            let e = (o + n).min(need);
            out[o..e].fill(v);
            o = e;
        } else {
            out[o] = b;
            o += 1;
        }
    }
    let px = if bpl == w { out } else { (0..h).flat_map(|r| out[r * bpl..r * bpl + w].to_vec()).collect() };
    let raw = &d[d.len() - 768..];
    let mut pal = [[0u8; 3]; 256];
    for (k, c) in pal.iter_mut().enumerate() {
        for j in 0..3 {
            c[j] = (((raw[3 * k + j] >> 2) as u32 * 255 + 31) / 63) as u8;
        }
    }
    Some(Indexed { w, h, px, pal })
}

/// dernière image d'une animation FLC (chunks COLOR_256/64, BYTE_RUN, DELTA_FLC, DELTA_FLI, BLACK, COPY)
fn decode_flc_last(d: &[u8]) -> Option<Indexed> {
    if d.len() < 128 || !matches!(u16le(d, 4), 0xAF12 | 0xAF11) {
        return None;
    }
    let (frames, w, h) = (u16le(d, 6), u16le(d, 8), u16le(d, 10));
    if w == 0 || h == 0 || w > 2048 || h > 2048 {
        return None;
    }
    let mut img = Indexed { w, h, px: vec![0; w * h], pal: [[0; 3]; 256] };
    let mut off = match u32le(d, 80) {
        0 => 128,
        n => n,
    };
    let mut done = 0;
    let mut best_filled = 0;
    let mut best = None;
    while done < frames && off + 16 <= d.len() {
        let (size, ty) = (u32le(d, off), u16le(d, off + 4));
        if size < 6 {
            break;
        }
        if ty == 0xF1FA {
            let n = u16le(d, off + 6);
            let mut c = off + 16;
            for _ in 0..n {
                let (csz, cty) = (u32le(d, c), u16le(d, c + 4));
                if csz < 6 || c + csz > d.len() {
                    break;
                }
                apply_chunk(&mut img, cty, &d[c + 6..c + csz]);
                c += csz;
            }
            done += 1;
            // l'écran-titre finit par un volet vers le noir : on garde la dernière image complète
            let filled = img.px.iter().filter(|&&p| p != 0).count();
            if filled >= best_filled {
                best_filled = filled;
                best = Some((img.px.clone(), img.pal));
            }
        }
        off += size;
    }
    if let Some((px, pal)) = best {
        img.px = px;
        img.pal = pal;
    }
    Some(img)
}

fn apply_chunk(img: &mut Indexed, ty: usize, d: &[u8]) {
    let (w, h) = (img.w, img.h);
    let get = |i: usize| d.get(i).copied().unwrap_or(0);
    match ty {
        4 | 11 => {
            // palette : paquets (saut, nombre)
            let shift = if ty == 11 { 2 } else { 0 };
            let (mut i, mut idx) = (2, 0usize);
            for _ in 0..u16le(d, 0) {
                idx += get(i) as usize;
                let mut n = get(i + 1) as usize;
                if n == 0 {
                    n = 256;
                }
                i += 2;
                for _ in 0..n {
                    if idx < 256 {
                        let s = |v: u8| if shift == 2 { ((v as u32 * 255 + 31) / 63) as u8 } else { v };
                        img.pal[idx] = [s(get(i)), s(get(i + 1)), s(get(i + 2))];
                    }
                    idx += 1;
                    i += 3;
                }
            }
        }
        13 => img.px.fill(0),
        16 => {
            let n = (w * h).min(d.len());
            img.px[..n].copy_from_slice(&d[..n]);
        }
        15 => {
            let mut i = 0;
            for y in 0..h {
                i += 1; // nombre de paquets, ignoré
                let mut x = 0;
                while x < w && i < d.len() {
                    let c = get(i) as i8;
                    i += 1;
                    if c < 0 {
                        for _ in 0..(-(c as i32)) as usize {
                            if x < w {
                                img.px[y * w + x] = get(i);
                            }
                            x += 1;
                            i += 1;
                        }
                    } else {
                        let v = get(i);
                        i += 1;
                        for _ in 0..c as usize {
                            if x < w {
                                img.px[y * w + x] = v;
                            }
                            x += 1;
                        }
                    }
                }
            }
        }
        7 => {
            let mut i = 2;
            let mut y = 0usize;
            for _ in 0..u16le(d, 0) {
                let packets;
                loop {
                    let word = u16le(d, i) as u16;
                    i += 2;
                    match word & 0xC000 {
                        0xC000 => y += (-(word as i16) as i32) as usize,
                        0x8000 => {
                            if y < h {
                                img.px[y * w + w - 1] = word as u8;
                            }
                        }
                        _ => {
                            packets = word as usize;
                            break;
                        }
                    }
                    if i >= d.len() {
                        return;
                    }
                }
                let mut x = 0usize;
                for _ in 0..packets {
                    x += get(i) as usize;
                    let c = get(i + 1) as i8;
                    i += 2;
                    if c > 0 {
                        for _ in 0..c as usize * 2 {
                            if y < h && x < w {
                                img.px[y * w + x] = get(i);
                            }
                            x += 1;
                            i += 1;
                        }
                    } else {
                        let (a, b) = (get(i), get(i + 1));
                        i += 2;
                        for _ in 0..(-(c as i32)) as usize {
                            for v in [a, b] {
                                if y < h && x < w {
                                    img.px[y * w + x] = v;
                                }
                                x += 1;
                            }
                        }
                    }
                }
                y += 1;
            }
        }
        12 => {
            let mut y = u16le(d, 0);
            let mut i = 4;
            for _ in 0..u16le(d, 2) {
                let packets = get(i) as usize;
                i += 1;
                let mut x = 0;
                for _ in 0..packets {
                    x += get(i) as usize;
                    let c = get(i + 1) as i8;
                    i += 2;
                    if c > 0 {
                        for _ in 0..c as usize {
                            if y < h && x < w {
                                img.px[y * w + x] = get(i);
                            }
                            x += 1;
                            i += 1;
                        }
                    } else {
                        let v = get(i);
                        i += 1;
                        for _ in 0..(-(c as i32)) as usize {
                            if y < h && x < w {
                                img.px[y * w + x] = v;
                            }
                            x += 1;
                        }
                    }
                }
                y += 1;
            }
        }
        _ => {}
    }
}

/// rectangle englobant des pixels pour lesquels `keep` est vrai
fn bbox(img: &Indexed, keep: impl Fn(u8, [u8; 3]) -> bool) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for y in 0..img.h {
        for x in 0..img.w {
            let i = img.px[y * img.w + x];
            if keep(i, img.pal[i as usize]) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    (x0 != usize::MAX).then(|| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
}

fn read(dir: &Path, rel: &str) -> Option<Vec<u8>> {
    std::fs::read(dir.join(rel)).ok()
}

/// décors utilisés en fond de bannière (partie jeu 320×140, sans le panneau)
const BACKDROPS: &[&str] = &["LOC01", "LOC20", "LOC10", "LOC50", "DICKDIGS", "LOC40A", "CLIO1"];

/// (nom du PCX, image) des décors trouvés
pub fn backdrops(dir: &Path) -> Vec<(&'static str, Rgba)> {
    BACKDROPS
        .iter()
        .filter_map(|n| {
            let p = decode_pcx(&read(dir, &format!("{n}.PCX"))?)?;
            let h = p.h.min(140);
            Some((*n, p.to_rgba(0, 0, p.w, h, |_, _| 255)))
        })
        .collect()
}

impl Rgba {
    /// garde les `num`/`den` premières lignes (partie jeu d'un décor HD plein écran)
    pub fn top(mut self, num: usize, den: usize) -> Self {
        self.h = self.h * num / den;
        self.px.truncate(self.w * self.h * 4);
        self
    }
}

/// logo « Bud Tucker in Double Trouble » : dernière image de l'écran-titre, le noir devient transparent
pub fn logo(dir: &Path) -> Option<Rgba> {
    let img = decode_flc_last(&read(dir, "GRAPHICS/BUDTTLE2.FLC")?)?;
    let lum = |c: [u8; 3]| c[0].max(c[1]).max(c[2]);
    let (x, y, w, h) = bbox(&img, |_, c| lum(c) > 40)?;
    Some(img.to_rgba(x, y, w, h, |_, c| (lum(c) as u32 * 4).min(255) as u8))
}

/// icône : premier curseur de POINTER.PCX (fond = couleur du coin bas droit), agrandi en 32×32
pub fn icon(dir: &Path) -> Option<Rgba> {
    let img = decode_pcx(&read(dir, "POINTER.PCX")?)?;
    let bg = img.px[img.w * img.h - 1];
    // premier sprite : en haut à gauche, jusqu'à la première ligne vide
    let mut h = 0;
    while h < img.h && img.px[h * img.w..h * img.w + 24.min(img.w)].iter().any(|&p| p != bg) {
        h += 1;
    }
    let sub = Indexed { w: img.w, h: h.max(1), px: img.px[..img.w * h.max(1)].to_vec(), pal: img.pal };
    let (x, y, w, h) = bbox(&sub, |i, _| i != bg)?;
    let side = w.max(h);
    let src = sub.to_rgba(x, y, w, h, |i, _| if i == bg { 0 } else { 255 });
    let n = 32;
    let mut px = vec![0u8; n * n * 4];
    let (ox, oy) = ((side - w) / 2, (side - h) / 2);
    for ty in 0..n {
        for tx in 0..n {
            let (sx, sy) = (tx * side / n, ty * side / n);
            if sx >= ox && sy >= oy && sx - ox < w && sy - oy < h {
                let s = ((sy - oy) * w + (sx - ox)) * 4;
                px[(ty * n + tx) * 4..][..4].copy_from_slice(&src.px[s..s + 4]);
            }
        }
    }
    Some(Rgba { w: n, h: n, px })
}

#[cfg(test)]
mod tests {
    #[test]
    fn dump_logo() {
        let Ok(dir) = std::env::var("DTR_GAME") else { return };
        let dir = std::path::Path::new(&dir);
        let d = std::fs::read(dir.join("GRAPHICS/BUDTTLE2.FLC")).expect("lecture FLC");
        let img = super::decode_flc_last(&d).expect("décodage FLC");
        let nonzero = img.px.iter().filter(|&&p| p != 0).count();
        eprintln!("flc {}x{} pixels non nuls {} pal[1..4] {:?}", img.w, img.h, nonzero, &img.pal[1..4]);
        let logo = super::logo(dir);
        eprintln!("logo {:?}", logo.as_ref().map(|l| (l.w, l.h)));
        if let (Ok(out), Some(l)) = (std::env::var("DTR_OUT"), logo) {
            let mut ppm = format!("P6 {} {} 255\n", l.w, l.h).into_bytes();
            for p in l.px.chunks(4) {
                ppm.extend_from_slice(&p[..3]);
            }
            std::fs::write(out, ppm).unwrap();
        }
    }
}

/// décor d'un lieu (LOCnn.PCX, ou LOCnnA.PCX pour les lieux en plusieurs parties), partie jeu 320×140
pub fn location(dir: &Path, loc: u32) -> Option<Rgba> {
    let p = [format!("LOC{loc:02}.PCX"), format!("LOC{loc:02}A.PCX")]
        .iter()
        .find_map(|n| decode_pcx(&read(dir, n)?))?;
    let h = p.h.min(140);
    Some(p.to_rgba(0, 0, p.w.min(320), h, |_, _| 255))
}
