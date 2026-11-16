//! Exact linear-time $O(W \times H)$ separable 2D Meijster Euclidean Distance Transform (EDT)
//! for obstacle-clearance field generation over dynamic corridor windows.

/// Computes the exact 2D Euclidean distance (in meters) from every cell `(ix, iy)` in an
/// `nx * ny` grid (spacing `cell_step_m`) to the nearest `true` cell in `blocked`.
///
/// If `blocked` contains no `true` cells, every output cell receives `max_cap_m`.
pub fn meijster_edt_2d(
    blocked: &[bool],
    nx: usize,
    ny: usize,
    cell_step_m: f32,
    max_cap_m: f32,
) -> Vec<f32> {
    let total = nx * ny;
    if total == 0 || blocked.len() < total {
        return Vec::new();
    }

    let inf = (nx + ny + 4) as i64;
    let mut g = vec![inf; total];

    // Phase 1: Exact 1D vertical distance along each column `x`.
    for x in 0..nx {
        if blocked[x] {
            g[x] = 0;
        }
        for y in 1..ny {
            let idx = y * nx + x;
            if blocked[idx] {
                g[idx] = 0;
            } else {
                g[idx] = (g[(y - 1) * nx + x] + 1).min(inf);
            }
        }
        for y in (0..ny.saturating_sub(1)).rev() {
            let idx = y * nx + x;
            let below = g[(y + 1) * nx + x] + 1;
            if below < g[idx] {
                g[idx] = below;
            }
        }
    }

    // Check if no obstacle existed anywhere in the grid.
    if g.iter().all(|&v| v >= inf) {
        return vec![max_cap_m; total];
    }

    // Phase 2: Lower envelope of horizontal parabolas F_u(x) = (x - u)^2 + g(u, y)^2.
    let mut out = vec![max_cap_m; total];
    let mut s = vec![0_i64; nx];
    let mut t = vec![0_i64; nx];

    for y in 0..ny {
        let row_off = y * nx;
        let f_eval = |x: i64, i: i64| -> i64 {
            let gi = g[row_off + i as usize];
            let dx = x - i;
            dx * dx + gi * gi
        };
        let sep = |i: i64, u: i64| -> i64 {
            let gi = g[row_off + i as usize];
            let gu = g[row_off + u as usize];
            let num = (u * u + gu * gu) - (i * i + gi * gi);
            let den = 2 * (u - i);
            num.div_euclid(den)
        };

        let mut q: isize = 0;
        s[0] = 0;
        t[0] = 0;

        for u in 1..(nx as i64) {
            while q >= 0 && f_eval(t[q as usize], s[q as usize]) > f_eval(t[q as usize], u) {
                q -= 1;
            }
            if q < 0 {
                q = 0;
                s[0] = u;
                t[0] = 0;
            } else {
                let w = 1 + sep(s[q as usize], u);
                if w < nx as i64 {
                    q += 1;
                    s[q as usize] = u;
                    t[q as usize] = w;
                }
            }
        }

        let mut cur_q = q as usize;
        for x in (0..nx).rev() {
            let sq = f_eval(x as i64, s[cur_q]);
            let d_m = ((sq as f32).sqrt() * cell_step_m).min(max_cap_m);
            out[row_off + x] = d_m;
            if x as i64 == t[cur_q] && cur_q > 0 {
                cur_q -= 1;
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_exact_brute_force_euclidean_distances() {
        let nx = 37;
        let ny = 29;
        let step = 3.75_f32;
        let mut blocked = vec![false; nx * ny];
        let seeds = [(0, 0), (12, 7), (13, 7), (28, 19), (5, 25), (36, 28)];
        for &(sx, sy) in &seeds {
            blocked[sy * nx + sx] = true;
        }

        let edt = meijster_edt_2d(&blocked, nx, ny, step, 500.0);
        assert_eq!(edt.len(), nx * ny);

        for y in 0..ny {
            for x in 0..nx {
                let brute = seeds
                    .iter()
                    .map(|&(sx, sy)| {
                        let dx = (x as f32 - sx as f32) * step;
                        let dy = (y as f32 - sy as f32) * step;
                        dx.hypot(dy)
                    })
                    .fold(f32::INFINITY, f32::min);
                let got = edt[y * nx + x];
                assert!(
                    (got - brute).abs() < 1e-4,
                    "EDT mismatch at ({x},{y}): got {got}, expected {brute}"
                );
            }
        }
    }

    #[test]
    fn empty_obstacle_grid_returns_max_cap() {
        let edt = meijster_edt_2d(&[false; 16], 4, 4, 5.0, 42.0);
        assert!(edt.iter().all(|&d| (d - 42.0).abs() < 1e-5));
    }
}
