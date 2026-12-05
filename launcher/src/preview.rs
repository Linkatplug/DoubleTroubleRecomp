//! Aperçu des filtres d'image du jeu, calculé sur le processeur.
//! Portage fidèle des shaders de runtime/gfx_gl.c (FS_NEAREST, FS_SMOOTH, FS_XBR, FS_CRT) :
//! si un shader change là-bas, reporter le changement ici.

pub struct Src {
    pub w: usize,
    pub h: usize,
    /// RGB 0..1
    pub px: Vec<[f32; 3]>,
}

impl Src {
    /// découpe une zone de l'image RGBA 8 bits
    pub fn crop(rgba: &[u8], img_w: usize, x0: usize, y0: usize, w: usize, h: usize) -> Self {
        let mut px = Vec::with_capacity(w * h);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = (y * img_w + x) * 4;
                px.push([rgba[i] as f32 / 255.0, rgba[i + 1] as f32 / 255.0, rgba[i + 2] as f32 / 255.0]);
            }
        }
        Self { w, h, px }
    }

    fn fetch(&self, x: i32, y: i32) -> [f32; 3] {
        let x = x.clamp(0, self.w as i32 - 1) as usize;
        let y = y.clamp(0, self.h as i32 - 1) as usize;
        self.px[y * self.w + x]
    }

    /// texture() en GL_LINEAR, bords en GL_CLAMP_TO_EDGE
    fn bilinear(&self, u: f32, v: f32) -> [f32; 3] {
        let (x, y) = (u * self.w as f32 - 0.5, v * self.h as f32 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as i32, y0 as i32);
        let a = self.fetch(x0, y0);
        let b = self.fetch(x0 + 1, y0);
        let c = self.fetch(x0, y0 + 1);
        let d = self.fetch(x0 + 1, y0 + 1);
        let mut o = [0.0; 3];
        for i in 0..3 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bot = c[i] + (d[i] - c[i]) * fx;
            o[i] = top + (bot - top) * fy;
        }
        o
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn yuv(c: [f32; 3]) -> [f32; 3] {
    [
        0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2],
        -0.169 * c[0] - 0.331 * c[1] + 0.5 * c[2],
        0.5 * c[0] - 0.419 * c[1] - 0.081 * c[2],
    ]
}

fn nearest(s: &Src, u: f32, v: f32) -> [f32; 3] {
    s.fetch((u * s.w as f32).floor() as i32, (v * s.h as f32).floor() as i32)
}

fn smooth(s: &Src, u: f32, v: f32, ow: usize, oh: usize) -> [f32; 3] {
    let sz = [s.w as f32, s.h as f32];
    let out = [ow as f32, oh as f32];
    let mut uv = [0.0; 2];
    for i in 0..2 {
        let t = [u, v][i] * sz[i];
        let k = (out[i] / sz[i]).floor().max(1.0);
        let c = t.fract() - 0.5;
        let r = 0.5 - 0.5 / k;
        let f = (c - c.clamp(-r, r)) * k + 0.5;
        uv[i] = (t.floor() + f) / sz[i];
    }
    s.bilinear(uv[0], uv[1])
}

fn xbr(s: &Src, u: f32, v: f32, w: f32) -> [f32; 3] {
    let t = [u * s.w as f32, v * s.h as f32];
    let base = [t[0].floor() as i32, t[1].floor() as i32];
    let q = [t[0].fract() - 0.5, t[1].fract() - 0.5];
    let mut p = [[0.0f32; 3]; 25];
    let mut y = [[0.0f32; 3]; 25];
    for j in -2..=2 {
        for i in -2..=2 {
            let k = ((i + 2) + (j + 2) * 5) as usize;
            p[k] = s.fetch(base[0] + i, base[1] + j);
            y[k] = yuv(p[k]);
        }
    }
    let df = |a: usize, b: usize| {
        let d = [(y[a][0] - y[b][0]).abs(), (y[a][1] - y[b][1]).abs(), (y[a][2] - y[b][2]).abs()];
        48.0 * d[0] + 7.0 * d[1] + 6.0 * d[2]
    };
    let eq = |a: usize, b: usize| df(a, b) < 1.5;
    let mut res = p[12];
    let rots = [([1, 0], [0, 1]), ([0, 1], [-1, 0]), ([-1, 0], [0, -1]), ([0, -1], [1, 0])];
    for (ax, ay) in rots {
        let at = |a: i32, b: i32| {
            let d = [a * ax[0] + b * ay[0], a * ax[1] + b * ay[1]];
            ((d[0] + 2) + (d[1] + 2) * 5) as usize
        };
        let fp = [
            q[0] * ax[0] as f32 + q[1] * ax[1] as f32 + 0.5,
            q[0] * ay[0] as f32 + q[1] * ay[1] as f32 + 0.5,
        ];
        let (e, f, h, i, b, d) = (12, at(1, 0), at(0, 1), at(1, 1), at(0, -1), at(-1, 0));
        let (c, g, f4, i4, h5, i5) = (at(1, -1), at(-1, 1), at(2, 0), at(2, 1), at(0, 2), at(1, 2));
        let lv1 = !eq(e, f)
            && !eq(e, h)
            && ((!eq(f, b) && !eq(h, d)) || (eq(e, i) && !eq(f, i4) && !eq(h, i5)) || eq(e, g) || eq(e, c));
        let wd1 = df(e, c) + df(e, g) + df(i, f4) + df(i, h5) + 4.0 * df(h, f);
        let wd2 = df(h, d) + df(h, i5) + df(f, i4) + df(f, b) + 4.0 * df(e, i);
        if !(wd1 < wd2 && lv1) {
            continue;
        }
        let left = 2.0 * df(f, g) <= df(h, c) && !eq(e, g) && !eq(d, g);
        let up = df(f, g) >= 2.0 * df(h, c) && !eq(e, c) && !eq(b, c);
        let mut a = smoothstep(1.5 - w, 1.5 + w, fp[0] + fp[1]);
        if left {
            a = a.max(smoothstep(1.0 - w, 1.0 + w, 0.5 * fp[0] + fp[1]));
        }
        if up {
            a = a.max(smoothstep(1.0 - w, 1.0 + w, fp[0] + 0.5 * fp[1]));
        }
        let px = if df(e, f) <= df(e, h) { p[f] } else { p[h] };
        res = mix(res, px, a);
    }
    res
}

fn crt(s: &Src, u: f32, v: f32, px_x: usize, ow: usize) -> [f32; 3] {
    let lin = |c: [f32; 3]| c.map(|x| x * x * (x * 0.3 + 0.7));
    let row = |y: f32, x: f32| {
        let xc = (x - 0.5).floor();
        let f = x - 0.5 - xc;
        let (mut c, mut ws) = ([0.0f32; 3], 0.0);
        for i in -1..=2 {
            let d = i as f32 - f;
            let wt = (-2.5 * d * d).exp();
            let p = lin(s.fetch((xc + i as f32) as i32, y as i32));
            for k in 0..3 {
                c[k] += p[k] * wt;
            }
            ws += wt;
        }
        c.map(|x| x / ws)
    };
    let beam = |d: f32, c: [f32; 3]| {
        c.map(|x| {
            let sg = 0.27 + (0.42 - 0.27) * (x * 1.4).clamp(0.0, 1.0);
            let z = d / sg;
            (-0.5 * z * z).exp()
        })
    };
    let mut c = [u * 2.0 - 1.0, v * 2.0 - 1.0];
    c = [c[0] * (1.0 + c[1] * c[1] * 0.025), c[1] * (1.0 + c[0] * c[0] * 0.035)];
    let uv = [c[0] * 0.5 + 0.5, c[1] * 0.5 + 0.5];
    if uv[0] < 0.0 || uv[1] < 0.0 || uv[0] > 1.0 || uv[1] > 1.0 {
        return [0.0; 3];
    }
    let t = [uv[0] * s.w as f32, uv[1] * s.h as f32];
    let yy = t[1] - 0.5;
    let y0 = yy.floor();
    let dy = yy - y0;
    let (c0, c1) = (row(y0, t[0]), row(y0 + 1.0, t[0]));
    let (b0, b1) = (beam(dy, c0), beam(1.0 - dy, c1));
    let mut col = [0.0f32; 3];
    for k in 0..3 {
        col[k] = c0[k] * b0[k] + c1[k] * b1[k];
    }
    if ow as f32 / s.w as f32 >= 2.5 {
        let m = px_x % 3;
        for (k, x) in col.iter_mut().enumerate() {
            *x *= if k == m { 1.22 } else { 0.78 };
        }
    }
    let e = |x: f32| smoothstep(0.0, 0.012, x) * smoothstep(0.0, 0.012, 1.0 - x);
    let edge = e(uv[0]) * e(uv[1]);
    col.map(|x| (x * 1.35 * edge).clamp(0.0, 1.0).sqrt())
}

/// zone (x0, y0, cw, ch), en coordonnées 320×200, d'un décor HD de n'importe quelle taille, rééchantillonnée
/// en `ow`×`oh` (interpolation bilinéaire, comme le rendu du jeu pour la couche HD)
pub fn render_hd(hd: &crate::art::Rgba, x0: f32, y0: f32, cw: f32, ch: f32, ow: usize, oh: usize) -> Vec<u8> {
    let s = hd.w as f32 / 320.0;
    let src = Src::crop(&hd.px, hd.w, 0, 0, hd.w, hd.h);
    let mut out = Vec::with_capacity(ow * oh * 4);
    for py in 0..oh {
        let v = ((y0 + ch * (py as f32 + 0.5) / oh as f32) * s) / hd.h as f32;
        for px in 0..ow {
            let u = ((x0 + cw * (px as f32 + 0.5) / ow as f32) * s) / hd.w as f32;
            let c = src.bilinear(u, v);
            out.extend_from_slice(&[(c[0] * 255.0 + 0.5) as u8, (c[1] * 255.0 + 0.5) as u8, (c[2] * 255.0 + 0.5) as u8, 255]);
        }
    }
    out
}

/// rend `src` en `ow`×`oh` pixels avec le filtre `filter` (0 net, 1 lissé, 2 xBR, 3 CRT) ; RGBA 8 bits
pub fn render(src: &Src, filter: usize, ow: usize, oh: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(ow * oh * 4);
    // fwidth(t) du shader xBR : taille d'un pixel de sortie en pixels source
    let w = (src.w as f32 / ow as f32).max(src.h as f32 / oh as f32) * 0.75 + 0.02;
    for py in 0..oh {
        let v = (py as f32 + 0.5) / oh as f32;
        for px in 0..ow {
            let u = (px as f32 + 0.5) / ow as f32;
            let c = match filter {
                1 => smooth(src, u, v, ow, oh),
                2 => xbr(src, u, v, w),
                3 => crt(src, u, v, px, ow),
                _ => nearest(src, u, v),
            };
            out.extend_from_slice(&[
                (c[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
                (c[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
                (c[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
                255,
            ]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    /// DTR_GAME=dossier du jeu DTR_OUT=dossier : écrit preview_<filtre>.ppm
    #[test]
    fn dump_filters() {
        let (Ok(game), Ok(out)) = (std::env::var("DTR_GAME"), std::env::var("DTR_OUT")) else { return };
        let imgs = crate::art::backdrops(std::path::Path::new(&game));
        let img = &imgs[0].1;
        let (ow, oh) = (480usize, 252usize);
        let (cw, ch) = (ow / 4, (oh as f32 / 4.8) as usize);
        let src = super::Src::crop(&img.px, img.w, (img.w - cw) / 2, (img.h - ch) / 2, cw, ch);
        for f in 0..4 {
            let t = std::time::Instant::now();
            let px = super::render(&src, f, ow, oh);
            eprintln!("filtre {f} : {:?}", t.elapsed());
            let mut ppm = format!("P6 {ow} {oh} 255\n").into_bytes();
            for p in px.chunks(4) {
                ppm.extend_from_slice(&p[..3]);
            }
            std::fs::write(format!("{out}/preview_{f}.ppm"), ppm).unwrap();
        }
    }

    /// DTR_HD=décor HD (png) DTR_OUT=dossier : écrit preview_hd.ppm (même cadrage que dump_filters)
    #[test]
    fn dump_hd() {
        let (Ok(hd), Ok(out)) = (std::env::var("DTR_HD"), std::env::var("DTR_OUT")) else { return };
        let img = crate::mods::load_png(std::path::Path::new(&hd)).expect("png").top(140, 200);
        let (ow, oh) = (480usize, 252usize);
        let (cw, ch) = (ow / 4, (oh as f32 / 4.8) as usize);
        let px = super::render_hd(&img, ((320 - cw) / 2) as f32, ((140 - ch) / 2) as f32, cw as f32, ch as f32, ow, oh);
        let mut ppm = format!("P6 {ow} {oh} 255\n").into_bytes();
        for p in px.chunks(4) {
            ppm.extend_from_slice(&p[..3]);
        }
        std::fs::write(format!("{out}/preview_hd.ppm"), ppm).unwrap();
    }
}
