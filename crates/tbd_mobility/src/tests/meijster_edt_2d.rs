//! Unit tests for Meijster 2D Euclidean Distance Transform.

use crate::meijster_edt_2d;

#[test]
fn meijster_edt_matches_exact_euclidean_distance() {
    let w = 21;
    let h = 21;
    let mut blocked = vec![false; w * h];
    blocked[10 * w + 10] = true;
    blocked[2 * w + 3] = true;

    let dist = meijster_edt_2d(&blocked, w, h, 2.0, 200.0);
    for y in 0..h {
        for x in 0..w {
            let d1 = (((x as f32) - 10.0).hypot((y as f32) - 10.0)) * 2.0;
            let d2 = (((x as f32) - 3.0).hypot((y as f32) - 2.0)) * 2.0;
            let expected = d1.min(d2);
            let actual = dist[y * w + x];
            assert!(
                (actual - expected).abs() < 1e-4,
                "at ({x},{y}) expected {expected}, got {actual}"
            );
        }
    }
}

#[test]
fn meijster_edt_empty_grid_returns_large_clearance() {
    let dist = meijster_edt_2d(&[false; 16], 4, 4, 2.0, 250.0);
    assert_eq!(dist.len(), 16);
    assert!(dist.iter().all(|&d| d >= 250.0));
}
