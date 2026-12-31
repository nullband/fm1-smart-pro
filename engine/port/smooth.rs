//! (Smart Pro version) The LCD made three times larger with smooth edges: an edge-following
//! Lanczos-like filter and a light sharpening, after AMD's FidelityFX Super Resolution 1 (EASU and
//! RCAS; MIT licence), written for the CPU. Only the rows whose surroundings changed are made again.
use std::arch::aarch64::*;

const N: usize = 240;
const K: usize = 3;
const P: usize = 4; // border round the source planes
const S: usize = N + 2 * P;
pub const OUT: usize = N * K;

pub struct Smooth {
    src: Vec<u16>,
    p: [Vec<f32>; 3],
    dx: Vec<f32>,
    dy: Vec<f32>,
    ln: Vec<f32>,
    mid: [Vec<f32>; 3], // OUT x OUT, before the sharpening
    pub px: Vec<u8>,
    fresh: bool,
    /// per source pixel: the 4 x 4 pixels round it (-1 to +2) are all one colour
    flat: Vec<bool>,
}

/// The changed columns of each source row (from, to; none: from >= to).
type Spans = [(usize, usize); N];

/// The columns that rows within `reach` of `y` changed, widened by `reach`.
fn span(changed: &Spans, reach: usize, y: usize) -> Option<(usize, usize)> {
    let (lo, hi) = changed[y.saturating_sub(reach)..(y + reach + 1).min(N)].iter().fold((N, 0), |a, c| if c.0 < c.1 { (a.0.min(c.0), a.1.max(c.1)) } else { a });
    (lo < hi).then(|| (lo.saturating_sub(reach), (hi + reach).min(N)))
}

impl Smooth {
    pub fn new() -> Smooth {
        let plane = || vec![0f32; S * S];
        let big = || vec![0f32; OUT * OUT];
        Smooth { src: vec![0; N * N], p: [plane(), plane(), plane()], dx: plane(), dy: plane(), ln: plane(), mid: [big(), big(), big()], px: vec![255; OUT * OUT * 4], fresh: true, flat: vec![false; (N + 1) * (N + 1)] }
    }

    /// `fb` (240 x 240, RGB565) into `px`; the rows of `px` made again, if any.
    pub fn frame(&mut self, fb: &[u16]) -> Option<(usize, usize)> {
        let mut changed: Spans = [(N, 0); N];
        for (y, c) in changed.iter_mut().enumerate() {
            let (old, new) = (&self.src[y * N..(y + 1) * N], &fb[y * N..(y + 1) * N]);
            if self.fresh {
                *c = (0, N);
            } else if old != new {
                let differs = |x: &usize| old[*x] != new[*x];
                *c = ((0..N).find(differs).unwrap_or(0), (0..N).rev().find(differs).unwrap_or(0) + 1);
            }
        }
        if changed.iter().all(|c| c.0 >= c.1) {
            return None;
        }
        self.fresh = false;
        self.src.copy_from_slice(&fb[..N * N]);
        for y in (0..N).filter(|&y| changed[y].0 < changed[y].1) {
            let at = (y + P) * S;
            for x in 0..N {
                let v = fb[y * N + x];
                self.p[0][at + P + x] = (v >> 11) as f32 / 31.0;
                self.p[1][at + P + x] = (v >> 5 & 63) as f32 / 63.0;
                self.p[2][at + P + x] = (v & 31) as f32 / 31.0;
            }
            for p in &mut self.p {
                let (l, r) = (p[at + P], p[at + P + N - 1]);
                p[at..at + P].fill(l);
                p[at + P + N..at + S].fill(r);
            }
        }
        for p in &mut self.p {
            for b in 0..P {
                p.copy_within(P * S..(P + 1) * S, b * S);
                p.copy_within((P + N - 1) * S..(P + N) * S, (P + N + b) * S);
            }
        }
        // how steep the picture is at each source pixel, and how much of an edge it is
        for y in 1..S - 1 {
            let sy = (y as i32 - P as i32).clamp(0, N as i32 - 1) as usize;
            if span(&changed, 2, sy).is_some() {
                self.slope(y);
            }
        }
        // (row and column 0 of `flat` stand for source -1)
        for y in 0..=N {
            if span(&changed, 2, y.min(N - 1)).is_none() {
                continue;
            }
            let row = |k: usize| -> &[u16] { let sy = (y + k).saturating_sub(2).min(N - 1); &self.src[sy * N..(sy + 1) * N] };
            let rs = [row(0), row(1), row(2), row(3)];
            let same: Vec<bool> = (0..N).map(|x| rs[0][x] == rs[1][x] && rs[1][x] == rs[2][x] && rs[2][x] == rs[3][x]).collect();
            for x in 0..=N {
                let col = |k: usize| (x + k).saturating_sub(2).min(N - 1);
                let v = rs[0][col(0)];
                self.flat[y * (N + 1) + x] = (0..4).all(|k| same[col(k)] && rs[0][col(k)] == v);
            }
        }
        let mut made = (OUT, 0);
        for y in 0..OUT {
            if let Some((lo, hi)) = span(&changed, 3, y / K) {
                self.scale_row(y, lo, hi);
            }
        }
        for y in 0..OUT {
            if let Some((lo, hi)) = span(&changed, 4, y / K) {
                self.sharpen_row(y, lo * K, hi * K);
                made = (made.0.min(y), y + 1);
            }
        }
        Some(made)
    }

    fn slope(&mut self, y: usize) {
        let row = |p: &Vec<f32>, y: usize| -> [f32; S] { p[y * S..(y + 1) * S].try_into().unwrap() };
        let luma = |p: &[Vec<f32>; 3], y: usize| -> [f32; S] {
            let (r, g, b) = (row(&p[0], y), row(&p[1], y), row(&p[2], y));
            std::array::from_fn(|x| 0.5 * r[x] + g[x] + 0.5 * b[x])
        };
        let (up, at, dn) = (luma(&self.p, y - 1), luma(&self.p, y), luma(&self.p, y + 1));
        let dxs = &mut self.dx[y * S..(y + 1) * S];
        let dys = &mut self.dy[y * S..(y + 1) * S];
        let lns = &mut self.ln[y * S..(y + 1) * S];
        for x in 1..S - 1 {
            let (b, c, d) = (at[x - 1], at[x], at[x + 1]);
            let dx = d - b;
            let lx = (dx.abs() / (d - c).abs().max((c - b).abs()).max(1e-5)).min(1.0);
            let dy = dn[x] - up[x];
            let ly = (dy.abs() / (dn[x] - c).abs().max((c - up[x]).abs()).max(1e-5)).min(1.0);
            dxs[x] = dx;
            dys[x] = dy;
            lns[x] = lx * lx + ly * ly;
        }
    }

    /// Output row `oy`, for the source columns lo..hi.
    fn scale_row(&mut self, oy: usize, lo: usize, hi: usize) {
        // the source row above-left of the output row's centre, and how far past it (thirds)
        let (fy, py) = [(oy as i32 / 3 - 1, 2.0f32 / 3.0), (oy as i32 / 3, 0.0), (oy as i32 / 3, 1.0 / 3.0)][oy % 3];
        let sy = (fy + P as i32) as usize;
        // (groups of four; the last may start early so that it ends at the edge)
        let (lo, hi) = (lo & !3, (hi + 3) & !3);
        for ph in 0..K {
            let (fx, px) = [(-1i32, 2.0f32 / 3.0), (0, 0.0), (0, 1.0 / 3.0)][ph];
            let flat = &self.flat[(fy + 1) as usize * (N + 1) + (fx + 1) as usize..][..N];
            for x in (lo..hi).step_by(4) {
                let at = sy * S + (x as i32 + fx + P as i32) as usize;
                let out = oy * OUT + x * K + ph;
                if flat[x..x + 4] == [true; 4] {
                    for c in 0..3 {
                        for i in 0..4 {
                            self.mid[c][out + i * K] = self.p[c][at + i];
                        }
                    }
                    continue;
                }
                // SAFETY: `at` is inside the planes with P = 4 pixels to spare on every side, and
                // the taps reach 2; NEON is part of every aarch64 target
                let v = unsafe { self.four(at, px, py) };
                for c in 0..3 {
                    for i in 0..4 {
                        self.mid[c][out + i * K] = v[c][i];
                    }
                }
            }
        }
    }

    /// Four neighbouring output samples: `at` is the plane index above-left of the first.
    #[inline]
    unsafe fn four(&self, at: usize, px: f32, py: f32) -> [[f32; 4]; 3] {
        let get = |p: &Vec<f32>, dx: isize, dy: isize| unsafe { vld1q_f32(p.as_ptr().offset(at as isize + dy * S as isize + dx)) };
        let blend = |p: &Vec<f32>| {
            let v = vmulq_n_f32(get(p, 0, 0), (1.0 - px) * (1.0 - py));
            let v = vfmaq_n_f32(v, get(p, 1, 0), px * (1.0 - py));
            let v = vfmaq_n_f32(v, get(p, 0, 1), (1.0 - px) * py);
            vfmaq_n_f32(v, get(p, 1, 1), px * py)
        };
        let one = vdupq_n_f32(1.0);
        let (dx, dy, ln) = (blend(&self.dx), blend(&self.dy), blend(&self.ln));
        let r = vfmaq_f32(vmulq_f32(dx, dx), dy, dy);
        let small = vdupq_n_f32(1.0 / 32768.0);
        let none = vcltq_f32(r, small);
        let r = vmaxq_f32(r, small);
        let e = vrsqrteq_f32(r);
        let e = vmulq_f32(e, vrsqrtsq_f32(vmulq_f32(r, e), e));
        let inv = vmulq_f32(e, vrsqrtsq_f32(vmulq_f32(r, e), e));
        let dx = vbslq_f32(none, one, vmulq_f32(dx, inv));
        let dy = vbslq_f32(none, vdupq_n_f32(0.0), vmulq_f32(dy, inv));
        let recip = |v| { let e = vrecpeq_f32(v); let e = vmulq_f32(e, vrecpsq_f32(v, e)); vmulq_f32(e, vrecpsq_f32(v, e)) };
        let l = vmulq_n_f32(ln, 0.5);
        let l = vmulq_f32(l, l);
        let st = recip(vmaxq_f32(vabsq_f32(dx), vabsq_f32(dy)));
        let l2x = vfmaq_f32(one, vsubq_f32(st, one), l);
        let l2y = vfmsq_n_f32(one, l, 0.5);
        let lob = vfmsq_n_f32(vdupq_n_f32(0.5), l, 0.29);
        let clp = recip(lob);
        let (ax, ay) = (vmulq_f32(dx, l2x), vmulq_f32(dy, l2x)); // along the edge's direction
        let (bx, by) = (vmulq_f32(dy, l2y), vmulq_f32(dx, l2y)); // across it
        let mut sum = vdupq_n_f32(0.0);
        let mut acc = [sum; 3];
        const TAPS: [(isize, isize); 12] = [(0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)];
        for (ox, oy) in TAPS {
            let (tx, ty) = (ox as f32 - px, oy as f32 - py);
            let vx = vfmaq_n_f32(vmulq_n_f32(ax, tx), ay, ty);
            let vy = vfmsq_n_f32(vmulq_n_f32(by, ty), bx, tx);
            let d2 = vminq_f32(vfmaq_f32(vmulq_f32(vx, vx), vy, vy), clp);
            let wb = vfmsq_n_f32(one, d2, 0.4);
            let wa = vfmsq_f32(one, d2, lob);
            let w = vmulq_f32(vfmaq_n_f32(vdupq_n_f32(-0.5625), vmulq_f32(wb, wb), 1.5625), vmulq_f32(wa, wa));
            sum = vaddq_f32(sum, w);
            for c in 0..3 {
                acc[c] = vfmaq_f32(acc[c], get(&self.p[c], ox, oy), w);
            }
        }
        let inv = recip(sum);
        let mut out = [[0f32; 4]; 3];
        for c in 0..3 {
            let p = &self.p[c];
            let (a, b, d, e) = (get(p, 0, 0), get(p, 1, 0), get(p, 0, 1), get(p, 1, 1));
            let lo = vminq_f32(vminq_f32(a, b), vminq_f32(d, e));
            let hi = vmaxq_f32(vmaxq_f32(a, b), vmaxq_f32(d, e));
            vst1q_f32(out[c].as_mut_ptr(), vminq_f32(vmaxq_f32(vmulq_f32(acc[c], inv), lo), hi));
        }
        out
    }

    /// Output row `y`, columns lo..hi.
    fn sharpen_row(&mut self, y: usize, lo: usize, hi: usize) {
        let (yu, yd) = (y.saturating_sub(1), (y + 1).min(OUT - 1));
        let to = &mut self.px[y * OUT * 4..(y + 1) * OUT * 4];
        let (a, b) = (lo.max(1), hi.min(OUT - 1));
        let mut x = a;
        while x < b {
            let x0 = x.min(OUT - 5); // (four at a time, x0 - 1 .. x0 + 5 inside the row)
            // SAFETY: rows and columns as bounded above
            let v: [[u32; 4]; 3] = unsafe {
                let at = |c: usize, y: usize, x: usize| vld1q_f32(self.mid[c].as_ptr().add(y * OUT + x));
                let mut lobe = vdupq_n_f32(-0.1875);
                let mut keep = [(lobe, lobe); 3];
                for c in 0..3 {
                    let (u, d, l, r, m) = (at(c, yu, x0), at(c, yd, x0), at(c, y, x0 - 1), at(c, y, x0 + 1), at(c, y, x0));
                    let mn = vminq_f32(vminq_f32(u, d), vminq_f32(l, r));
                    let mx = vmaxq_f32(vmaxq_f32(u, d), vmaxq_f32(l, r));
                    let e = vdupq_n_f32(1e-5);
                    let recip = |v| { let e = vrecpeq_f32(v); let e = vmulq_f32(e, vrecpsq_f32(v, e)); vmulq_f32(e, vrecpsq_f32(v, e)) };
                    let p = vnegq_f32(vmulq_f32(vminq_f32(mn, m), recip(vfmaq_n_f32(e, mx, 4.0))));
                    let q = vmulq_f32(vsubq_f32(vdupq_n_f32(1.0), vmaxq_f32(mx, m)), recip(vfmaq_n_f32(vdupq_n_f32(-4.00001), mn, 4.0)));
                    lobe = vmaxq_f32(lobe, vmaxq_f32(p, q));
                    keep[c] = (vaddq_f32(vaddq_f32(u, d), vaddq_f32(l, r)), m);
                }
                let l = vmulq_n_f32(vminq_f32(lobe, vdupq_n_f32(0.0)), 0.87);
                let w = vfmaq_n_f32(vdupq_n_f32(1.0), l, 4.0);
                let e = vrecpeq_f32(w);
                let e = vmulq_f32(e, vrecpsq_f32(w, e));
                let w = vmulq_f32(e, vrecpsq_f32(w, e));
                keep.map(|(s, m)| {
                    let v = vmulq_f32(vfmaq_f32(m, s, l), w);
                    let v = vminq_u32(vcvtq_u32_f32(vfmaq_n_f32(vdupq_n_f32(0.5), v, 255.0)), vdupq_n_u32(255));
                    let mut o = [0u32; 4];
                    vst1q_u32(o.as_mut_ptr(), v);
                    o
                })
            };
            for i in 0..4 {
                let p = &mut to[(x0 + i) * 4..][..3];
                (p[0], p[1], p[2]) = (v[0][i] as u8, v[1][i] as u8, v[2][i] as u8);
            }
            x = x0 + 4;
        }
        for x in [0, OUT - 1] {
            for c in 0..3 {
                to[x * 4 + c] = (self.mid[c][y * OUT + x] * 255.0 + 0.5) as u8;
            }
        }
    }
}
