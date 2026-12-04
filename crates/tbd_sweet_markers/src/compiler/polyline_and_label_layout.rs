//! Ramer-Douglas-Peucker polyline simplification and 2D AABB text-collision
//! layout auditing / card de-confliction for Sweet Markers (`swt_markers_a3`).

use tbd_protocol::messages::editor::{SwtCardSpec, SwtLabelOverlap};

/// Default vertical pitch in meters between stacked lines inside an SWT map card.
pub const DEFAULT_LINE_PITCH_M: f64 = 152.0;

/// Internal representation of a single compiled Sweet Markers item.
#[derive(Debug, Clone)]
pub struct SwtItem {
    /// Sanitized label text (`""` for pure line segments).
    pub text: String,
    /// World `[x, y]` coordinates in meters.
    pub pos_xy: [f64; 2],
    /// `CfgMarkers` index (`>= 0`) or `-2` for rectangular line segment.
    pub marker_idx: i32,
    /// `CfgMarkerColors` index (`>= 0`).
    pub color_idx: usize,
    /// Compass rotation in degrees.
    pub dir_deg: f64,
    /// Scalar icon scale (`Icon(s)`) or `[half_w_m, half_len_m]` (`Rect([w, l])`).
    pub scale: SwtScale,
}

/// Scale field of a [`SwtItem`].
#[derive(Debug, Clone, Copy)]
pub enum SwtScale {
    /// Scalar icon scale (`0.25..2.0`).
    Icon(f64),
    /// Rectangular line/border segment `[half_width_m, half_length_m]`.
    Rect([f64; 2]),
}

/// Simplifies a 2D polyline using Ramer-Douglas-Peucker within perpendicular tolerance `epsilon_m`.
pub fn rdp_simplify(points: &[[f64; 2]], epsilon_m: f64) -> Vec<[f64; 2]> {
    let mut clean: Vec<[f64; 2]> = Vec::with_capacity(points.len());
    for &p in points {
        if clean
            .last()
            .is_none_or(|prev| (p[0] - prev[0]).hypot(p[1] - prev[1]) >= 2.0)
        {
            clean.push(p);
        }
    }
    if clean.len() <= 2 {
        return clean;
    }
    rdp_rec(&clean, epsilon_m.max(0.5))
}

fn rdp_rec(sub: &[[f64; 2]], eps: f64) -> Vec<[f64; 2]> {
    if sub.len() <= 2 {
        return sub.to_vec();
    }
    let a = sub[0];
    let Some(&b) = sub.last() else {
        return sub.to_vec();
    };
    let mut best_d = -1.0_f64;
    let mut best_i = 0_usize;
    for (i, &pt) in sub.iter().enumerate().take(sub.len() - 1).skip(1) {
        let d = perp_distance(pt, a, b);
        if d > best_d {
            best_d = d;
            best_i = i;
        }
    }
    if best_d > eps {
        let mut left = rdp_rec(&sub[..=best_i], eps);
        let right = rdp_rec(&sub[best_i..], eps);
        left.pop();
        left.extend(right);
        left
    } else {
        vec![a, b]
    }
}

fn perp_distance(pt: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-6 {
        return (pt[0] - a[0]).hypot(pt[1] - a[1]);
    }
    let t = (((pt[0] - a[0]) * dx + (pt[1] - a[1]) * dy) / l2).clamp(0.0, 1.0);
    let px = a[0] + t * dx;
    let py = a[1] + t * dy;
    (pt[0] - px).hypot(pt[1] - py)
}

/// Sanitizes SWT label text so it never contains `;` (which breaks Sweet Markers clipboard parsing)
/// or control newlines.
pub fn sanitize_swt_text(raw: &str) -> String {
    let replaced = raw.replace(';', " |").replace(['\r', '\n', '\t'], " ");
    let mut collapsed = String::with_capacity(replaced.len());
    let mut prev_space = false;
    for ch in replaced.chars() {
        if ch == ' ' {
            if !prev_space {
                collapsed.push(' ');
            }
            prev_space = true;
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }
    collapsed.trim().to_string()
}

/// De-conflicts stacked [`SwtCardSpec`] bounding boxes in place so no two cards overlap in 2D map space.
pub fn deconflict_cards(cards: &mut [SwtCardSpec], char_w_m: f64, line_pitch_m: f64) {
    if cards.len() < 2 {
        return;
    }

    for _iter in 0..24 {
        let mut moved = false;
        for i in 0..cards.len() {
            for j in (i + 1)..cards.len() {
                let (ax0, ay0, ax1, ay1) = card_aabb(&cards[i], char_w_m, line_pitch_m);
                let (bx0, by0, bx1, by1) = card_aabb(&cards[j], char_w_m, line_pitch_m);
                let ox = ax1.min(bx1) - ax0.max(bx0);
                let oy = ay1.min(by1) - ay0.max(by0);
                if ox > 25.0 && oy > 14.0 {
                    let shift = oy * 0.55 + 24.0;
                    if cards[i].card_xy[1] >= cards[j].card_xy[1] {
                        cards[i].card_xy[1] += shift;
                        cards[j].card_xy[1] -= shift;
                    } else {
                        cards[i].card_xy[1] -= shift;
                        cards[j].card_xy[1] += shift;
                    }
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

fn card_aabb(card: &SwtCardSpec, char_w_m: f64, line_pitch_m: f64) -> (f64, f64, f64, f64) {
    let max_chars = card
        .lines
        .iter()
        .map(|l| sanitize_swt_text(&l.text).chars().count())
        .max()
        .unwrap_or(8);
    let x0 = card.card_xy[0] + 55.0;
    let x1 = x0 + (max_chars as f64) * char_w_m;
    let n_lines = card.lines.len().max(1);
    let y_top = card.card_xy[1] + 0.5 * line_pitch_m;
    let y_bot = card.card_xy[1] - ((n_lines - 1) as f64 + 0.5) * line_pitch_m;
    (x0, y_bot, x1, y_top)
}

/// Audits all non-empty icon labels in `items` for 2D map bounding-box collisions.
pub fn audit_swt_text_overlaps(
    items: &[SwtItem],
    char_w_m: f64,
    line_h_m: f64,
) -> Vec<SwtLabelOverlap> {
    let mut boxes: Vec<(&str, f64, f64, f64, f64)> = Vec::new();
    for item in items {
        if item.marker_idx < 0 || item.text.is_empty() {
            continue;
        }
        let x0 = item.pos_xy[0] + 65.0;
        let x1 = x0 + (item.text.chars().count() as f64) * char_w_m;
        let y0 = item.pos_xy[1] - 0.5 * line_h_m;
        let y1 = item.pos_xy[1] + 0.5 * line_h_m;
        boxes.push((&item.text, x0, y0, x1, y1));
    }

    let mut overlaps = Vec::new();
    for i in 0..boxes.len() {
        let (ta, ax0, ay0, ax1, ay1) = boxes[i];
        for &(tb, bx0, by0, bx1, by1) in boxes.iter().skip(i + 1) {
            let ox = ax1.min(bx1) - ax0.max(bx0);
            let oy = ay1.min(by1) - ay0.max(by0);
            if ox > 35.0 && oy > 18.0 {
                overlaps.push(SwtLabelOverlap {
                    label_a: ta.to_string(),
                    label_b: tb.to_string(),
                    overlap_xy_m: [round1(ox), round1(oy)],
                });
            }
        }
    }
    overlaps
}

#[inline]
pub(crate) fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[inline]
pub(crate) fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
