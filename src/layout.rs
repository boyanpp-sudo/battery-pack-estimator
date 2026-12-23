use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PackPattern {
    Grid,
    HexStaggered,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoxShape {
    Rectangle,
    RoundedRect,
    Capsule,
    LShape,
    Triangle,
    RoundedTriangle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    Negative,
    Positive,
}

impl Polarity {
    pub fn opposite(self) -> Self {
        match self {
            Self::Negative => Self::Positive,
            Self::Positive => Self::Negative,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Negative => "-",
            Self::Positive => "+",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutConfig {
    pub box_w_mm: f32,
    pub box_h_mm: f32,
    pub cell_diam_mm: f32,
    pub gap_mm: f32,
    pub pattern: PackPattern,
    pub shape: BoxShape,
    pub corner_radius_mm: f32,
    pub cutout_w_mm: f32,
    pub cutout_h_mm: f32,
    pub tri_side_a_mm: f32,
    pub tri_side_b_mm: f32,
    pub tri_side_c_mm: f32,
    pub show_wiring: bool,
    pub visualizer_height_px: f32,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            box_w_mm: 160.0,
            box_h_mm: 240.0,
            cell_diam_mm: 21.2,
            gap_mm: 0.8,
            pattern: PackPattern::HexStaggered,
            shape: BoxShape::Rectangle,
            corner_radius_mm: 12.0,
            cutout_w_mm: 40.0,
            cutout_h_mm: 50.0,
            tri_side_a_mm: 220.0,
            tri_side_b_mm: 190.0,
            tri_side_c_mm: 170.0,
            show_wiring: true,
            visualizer_height_px: 520.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CellPlacement {
    pub index: usize,
    pub series_group: usize,
    pub parallel_slot: usize,
    pub x_mm: f32,
    pub y_mm: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SeriesLink {
    pub from_group: usize,
    pub to_group: usize,
    pub from_cell: usize,
    pub to_cell: usize,
    pub from_polarity: Polarity,
    pub to_polarity: Polarity,
    pub length_mm: f32,
    pub crosses_other_cells: bool,
    pub crosses_other_straps: bool,
}

#[derive(Clone, Debug)]
pub struct WiringPlan {
    pub group_count: usize,
    pub incomplete_groups: usize,
    pub b_minus_cell: Option<usize>,
    pub b_plus_cell: Option<usize>,
    pub links: Vec<SeriesLink>,
}

impl WiringPlan {
    pub fn cell_crossing_count(&self) -> usize {
        self.links.iter().filter(|l| l.crosses_other_cells).count()
    }

    pub fn strap_crossing_count(&self) -> usize {
        self.links.iter().filter(|l| l.crosses_other_straps).count()
    }

    pub fn is_chain_valid(&self, expected_series: usize) -> bool {
        self.group_count == expected_series
            && self.incomplete_groups == 0
            && self.b_minus_cell.is_some()
            && self.b_plus_cell.is_some()
            && self.links.len() == expected_series.saturating_sub(1)
    }
}

fn series_color(group_idx: usize) -> Color32 {
    const PALETTE: [Color32; 14] = [
        Color32::from_rgb(0, 114, 178),
        Color32::from_rgb(240, 228, 66),
        Color32::from_rgb(213, 94, 0),
        Color32::from_rgb(86, 180, 233),
        Color32::from_rgb(123, 30, 122),
        Color32::from_rgb(0, 158, 115),
        Color32::from_rgb(255, 143, 177),
        Color32::from_rgb(30, 58, 138),
        Color32::from_rgb(255, 165, 0),
        Color32::from_rgb(163, 230, 53),
        Color32::from_rgb(153, 27, 27),
        Color32::from_rgb(103, 232, 249),
        Color32::from_rgb(109, 40, 217),
        Color32::from_rgb(254, 215, 170),
    ];

    if group_idx < PALETTE.len() {
        return PALETTE[group_idx];
    }

    let i = group_idx as f32;
    let h = ((i * 0.381_966) % 1.0) * 6.0;
    let x = (1.0 - ((h % 2.0) - 1.0).abs()).clamp(0.0, 1.0);
    let (r, g, b) = match h as i32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    let (scale, bias) = if group_idx.is_multiple_of(2) {
        (0.62, 0.08)
    } else {
        (0.45, 0.50)
    };
    Color32::from_rgb(
        ((r * scale + bias).clamp(0.0, 1.0) * 255.0) as u8,
        ((g * scale + bias).clamp(0.0, 1.0) * 255.0) as u8,
        ((b * scale + bias).clamp(0.0, 1.0) * 255.0) as u8,
    )
}

pub fn triangle_vertices_mm(cfg: LayoutConfig) -> [Pos2; 3] {
    let a = cfg.tri_side_a_mm.max(10.0);
    let mut b = cfg.tri_side_b_mm.max(10.0);
    let mut c = cfg.tri_side_c_mm.max(10.0);

    let min_sum = a + 1.0;
    if b + c < min_sum {
        let scale = min_sum / (b + c);
        b *= scale;
        c *= scale;
    }
    if a + c < b + 1.0 {
        c = (b - a + 1.0).max(10.0);
    }
    if a + b < c + 1.0 {
        b = (c - a + 1.0).max(10.0);
    }

    let cos_alpha = ((a * a + c * c - b * b) / (2.0 * a * c)).clamp(-0.999, 0.999);
    let sin_alpha = (1.0 - cos_alpha * cos_alpha).sqrt().max(0.05);

    let raw_apex_x = c * cos_alpha;
    let raw_apex_y = -(c * sin_alpha);
    let raw_right_x = a;
    let raw_right_y = 0.0;
    let raw_left_x = 0.0;
    let raw_left_y = 0.0;

    let min_x = raw_apex_x.min(raw_right_x).min(raw_left_x);
    let min_y = raw_apex_y.min(raw_right_y).min(raw_left_y);

    let apex = Pos2::new(raw_apex_x - min_x, raw_apex_y - min_y);
    let bottom_right = Pos2::new(raw_right_x - min_x, raw_right_y - min_y);
    let bottom_left = Pos2::new(raw_left_x - min_x, raw_left_y - min_y);

    [apex, bottom_right, bottom_left]
}

fn shape_bounds_mm(cfg: LayoutConfig) -> (f32, f32) {
    match cfg.shape {
        BoxShape::Triangle | BoxShape::RoundedTriangle => {
            let verts = triangle_vertices_mm(cfg);
            let max_x = verts.iter().map(|p| p.x).fold(1.0_f32, f32::max);
            let max_y = verts.iter().map(|p| p.y).fold(1.0_f32, f32::max);
            (max_x, max_y)
        }
        _ => (cfg.box_w_mm.max(1.0), cfg.box_h_mm.max(1.0)),
    }
}

fn point_in_triangle(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let cross = |p1: Pos2, p2: Pos2, p3: Pos2| {
        (p2.x - p1.x) * (p3.y - p1.y) - (p2.y - p1.y) * (p3.x - p1.x)
    };
    let d1 = cross(p, a, b);
    let d2 = cross(p, b, c);
    let d3 = cross(p, c, a);
    let has_neg = (d1 < 0.0) || (d2 < 0.0) || (d3 < 0.0);
    let has_pos = (d1 > 0.0) || (d2 > 0.0) || (d3 > 0.0);
    !(has_neg && has_pos)
}

fn dist_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    if len_sq <= f32::EPSILON {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let proj = a + ab * t;
    p.distance(proj)
}

fn segments_intersect(a1: Pos2, a2: Pos2, b1: Pos2, b2: Pos2) -> bool {
    let ccw = |p1: Pos2, p2: Pos2, p3: Pos2| {
        (p3.y - p1.y) * (p2.x - p1.x) > (p2.y - p1.y) * (p3.x - p1.x)
    };
    let shared_endpoint = a1 == b1 || a1 == b2 || a2 == b1 || a2 == b2;
    if shared_endpoint {
        return false;
    }
    (ccw(a1, b1, b2) != ccw(a2, b1, b2)) && (ccw(a1, a2, b1) != ccw(a1, a2, b2))
}

fn inset_triangle(verts: [Pos2; 3], inset: f32) -> Option<[Pos2; 3]> {
    if inset <= 0.0 {
        return Some(verts);
    }
    let centroid = Pos2::new(
        (verts[0].x + verts[1].x + verts[2].x) / 3.0,
        (verts[0].y + verts[1].y + verts[2].y) / 3.0,
    );
    let mut out = [Pos2::ZERO; 3];
    for (i, &v) in verts.iter().enumerate() {
        let dir = v - centroid;
        let dist = dir.length();
        if dist <= inset * 1.15 {
            return None;
        }
        out[i] = centroid + dir * ((dist - inset) / dist);
    }
    Some(out)
}

fn rounded_triangle_points(verts: [Pos2; 3], radius: f32, arc_segments: usize) -> Vec<Pos2> {
    let r = radius.max(0.0);
    if r <= 0.1 {
        return verts.to_vec();
    }
    let mut pts = Vec::with_capacity(arc_segments * 3);
    for i in 0..3 {
        let prev = verts[(i + 2) % 3];
        let curr = verts[i];
        let next = verts[(i + 1) % 3];

        let to_prev = (prev - curr).normalized();
        let to_next = (next - curr).normalized();
        let edge_prev = prev.distance(curr);
        let edge_next = next.distance(curr);
        let trim = r.min(edge_prev * 0.45).min(edge_next * 0.45);

        let p_start = curr + to_prev * trim;
        let p_end = curr + to_next * trim;
        let ctrl = curr + (to_prev + to_next) * 0.35 * trim;

        for s in 0..=arc_segments {
            let t = s as f32 / arc_segments as f32;
            let u = 1.0 - t;
            let q = Pos2::new(
                u * u * p_start.x + 2.0 * u * t * ctrl.x + t * t * p_end.x,
                u * u * p_start.y + 2.0 * u * t * ctrl.y + t * t * p_end.y,
            );
            if s == 0 && !pts.is_empty() {
                continue;
            }
            pts.push(q);
        }
    }
    pts
}

fn cell_fits_in_shape(cfg: LayoutConfig, x: f32, y: f32, radius: f32) -> bool {
    let (w, h) = shape_bounds_mm(cfg);

    if x - radius < 0.0 || x + radius > w || y - radius < 0.0 || y + radius > h {
        return false;
    }

    match cfg.shape {
        BoxShape::Rectangle => true,
        BoxShape::RoundedRect => {
            let r = cfg.corner_radius_mm.clamp(0.0, w.min(h) * 0.5);
            if r <= 0.0 {
                return true;
            }
            let corners = [(r, r), (w - r, r), (r, h - r), (w - r, h - r)];
            for (cx, cy) in corners {
                let in_corner_zone = (x < r && y < r)
                    || (x > w - r && y < r)
                    || (x < r && y > h - r)
                    || (x > w - r && y > h - r);
                if in_corner_zone {
                    let dx = x - cx;
                    let dy = y - cy;
                    if (dx * dx + dy * dy).sqrt() + radius > r {
                        return false;
                    }
                }
            }
            true
        }
        BoxShape::Capsule => {
            if w >= h {
                let cap_r = h * 0.5;
                let left_cx = cap_r;
                let right_cx = (w - cap_r).max(cap_r);
                if x < left_cx {
                    let dx = x - left_cx;
                    let dy = y - cap_r;
                    (dx * dx + dy * dy).sqrt() + radius <= cap_r
                } else if x > right_cx {
                    let dx = x - right_cx;
                    let dy = y - cap_r;
                    (dx * dx + dy * dy).sqrt() + radius <= cap_r
                } else {
                    true
                }
            } else {
                let cap_r = w * 0.5;
                let top_cy = cap_r;
                let bot_cy = (h - cap_r).max(cap_r);
                if y < top_cy {
                    let dx = x - cap_r;
                    let dy = y - top_cy;
                    (dx * dx + dy * dy).sqrt() + radius <= cap_r
                } else if y > bot_cy {
                    let dx = x - cap_r;
                    let dy = y - bot_cy;
                    (dx * dx + dy * dy).sqrt() + radius <= cap_r
                } else {
                    true
                }
            }
        }
        BoxShape::LShape => {
            let cut_w = cfg.cutout_w_mm.clamp(0.0, w * 0.8);
            let cut_h = cfg.cutout_h_mm.clamp(0.0, h * 0.8);
            let cut_min_x = w - cut_w;
            let cut_max_y = cut_h;
            !((x + radius > cut_min_x) && (y - radius < cut_max_y))
        }
        BoxShape::Triangle => {
            let [a, b, c] = triangle_vertices_mm(cfg);
            let p = Pos2::new(x, y);
            if !point_in_triangle(p, a, b, c) {
                return false;
            }
            let min_edge_dist = dist_to_segment(p, a, b)
                .min(dist_to_segment(p, b, c))
                .min(dist_to_segment(p, c, a));
            min_edge_dist >= radius
        }
        BoxShape::RoundedTriangle => {
            let max_r = w.min(h) * 0.35;
            let r = cfg.corner_radius_mm.clamp(0.0, max_r);
            let verts = triangle_vertices_mm(cfg);
            let Some([a, b, c]) = inset_triangle(verts, r * 0.55) else {
                return false;
            };
            let p = Pos2::new(x, y);
            if !point_in_triangle(p, a, b, c) {
                return false;
            }
            let min_edge_dist = dist_to_segment(p, a, b)
                .min(dist_to_segment(p, b, c))
                .min(dist_to_segment(p, c, a));
            min_edge_dist >= radius
        }
    }
}

fn segment_crosses_unrelated_cell_pos(
    cells: &[CellPlacement],
    pa: Pos2,
    pb: Pos2,
    group_a: usize,
    group_b: usize,
    radius_mm: f32,
) -> bool {
    let clearance = radius_mm * 0.95;
    for cell in cells {
        if cell.series_group == group_a || cell.series_group == group_b {
            continue;
        }
        let p = Pos2::new(cell.x_mm, cell.y_mm);
        if dist_to_segment(p, pa, pb) < clearance {
            return true;
        }
    }
    false
}

fn assign_spatial_groups(cells: &mut [CellPlacement], parallel: usize, cell_diam_mm: f32) {
    let p_count = parallel.max(1);
    if cells.is_empty() {
        return;
    }

    let n = cells.len();
    let num_groups = n.div_ceil(p_count);
    let mut remaining: Vec<usize> = (0..n).collect();

    remaining.sort_by(|&a, &b| {
        cells[a]
            .y_mm
            .partial_cmp(&cells[b].y_mm)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                cells[a]
                    .x_mm
                    .partial_cmp(&cells[b].x_mm)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    let mut groups: Vec<Vec<usize>> = Vec::with_capacity(num_groups);
    let mut used = vec![false; n];

    for _ in 0..num_groups {
        let seed = match remaining.iter().copied().find(|&idx| !used[idx]) {
            Some(s) => s,
            None => break,
        };
        used[seed] = true;
        let mut cluster = vec![seed];

        while cluster.len() < p_count {
            let cx = cluster.iter().map(|&i| cells[i].x_mm).sum::<f32>() / cluster.len() as f32;
            let cy = cluster.iter().map(|&i| cells[i].y_mm).sum::<f32>() / cluster.len() as f32;

            let next = (0..n).filter(|&i| !used[i]).min_by(|&a, &b| {
                let da = (cells[a].x_mm - cx).hypot(cells[a].y_mm - cy);
                let db = (cells[b].x_mm - cx).hypot(cells[b].y_mm - cy);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            });

            match next {
                Some(idx) => {
                    used[idx] = true;
                    cluster.push(idx);
                }
                None => break,
            }
        }
        groups.push(cluster);
    }

    for (g_idx, cluster) in groups.iter().enumerate() {
        for &cell_idx in cluster {
            cells[cell_idx].series_group = g_idx;
        }
    }

    let g_count = groups.len();
    let mut visited = vec![false; g_count];
    let mut ordered_groups: Vec<usize> = Vec::with_capacity(g_count);
    let mut chosen_segments: Vec<(Pos2, Pos2)> = Vec::with_capacity(g_count.saturating_sub(1));
    let radius_mm = cell_diam_mm.max(1.0) * 0.5;

    let start_g = (0..g_count)
        .min_by(|&a, &b| {
            let ay = groups[a].iter().map(|&i| cells[i].y_mm).sum::<f32>()
                / groups[a].len().max(1) as f32;
            let by = groups[b].iter().map(|&i| cells[i].y_mm).sum::<f32>()
                / groups[b].len().max(1) as f32;
            let ax = groups[a].iter().map(|&i| cells[i].x_mm).sum::<f32>()
                / groups[a].len().max(1) as f32;
            let bx = groups[b].iter().map(|&i| cells[i].x_mm).sum::<f32>()
                / groups[b].len().max(1) as f32;
            ay.partial_cmp(&by)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| ax.partial_cmp(&bx).unwrap_or(std::cmp::Ordering::Equal))
        })
        .unwrap_or(0);

    visited[start_g] = true;
    ordered_groups.push(start_g);

    while ordered_groups.len() < g_count {
        let cur_g = *ordered_groups.last().unwrap();
        let mut best_next: Option<usize> = None;
        let mut best_seg = (Pos2::ZERO, Pos2::ZERO);
        let mut best_score = f32::INFINITY;

        for cand_g in 0..g_count {
            if visited[cand_g] {
                continue;
            }
            for &a_idx in &groups[cur_g] {
                for &b_idx in &groups[cand_g] {
                    let pa = Pos2::new(cells[a_idx].x_mm, cells[a_idx].y_mm);
                    let pb = Pos2::new(cells[b_idx].x_mm, cells[b_idx].y_mm);
                    let dist = pa.distance(pb);
                    let cell_cross =
                        segment_crosses_unrelated_cell_pos(cells, pa, pb, cur_g, cand_g, radius_mm);
                    let strap_cross = chosen_segments
                        .iter()
                        .any(|&(s1, s2)| segments_intersect(pa, pb, s1, s2));

                    let score = dist
                        + if cell_cross { 10_000.0 } else { 0.0 }
                        + if strap_cross { 4_000.0 } else { 0.0 };

                    if score < best_score {
                        best_score = score;
                        best_next = Some(cand_g);
                        best_seg = (pa, pb);
                    }
                }
            }
        }

        let Some(next_g) = best_next else { break };
        visited[next_g] = true;
        ordered_groups.push(next_g);
        chosen_segments.push(best_seg);
    }

    let mut ordered_cells = Vec::with_capacity(n);
    for (new_group_idx, old_group_idx) in ordered_groups.into_iter().enumerate() {
        let mut cluster = groups[old_group_idx].clone();
        cluster.sort_by(|&a, &b| {
            cells[a]
                .y_mm
                .partial_cmp(&cells[b].y_mm)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    cells[a]
                        .x_mm
                        .partial_cmp(&cells[b].x_mm)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });
        for (slot, idx) in cluster.into_iter().enumerate() {
            let mut c = cells[idx];
            c.series_group = new_group_idx;
            c.parallel_slot = slot;
            ordered_cells.push(c);
        }
    }

    for (i, mut c) in ordered_cells.into_iter().enumerate() {
        c.index = i;
        cells[i] = c;
    }
}

pub fn compute_cells(cfg: LayoutConfig, total_cells: usize, parallel: usize) -> Vec<CellPlacement> {
    let (bound_w, bound_h) = shape_bounds_mm(cfg);
    let diam = cfg.cell_diam_mm.max(1.0);
    let gap = cfg.gap_mm.max(0.0);
    let pitch = diam + gap;
    let radius = diam * 0.5;

    let row_step = match cfg.pattern {
        PackPattern::Grid => pitch,
        PackPattern::HexStaggered => pitch * 3.0_f32.sqrt() * 0.5,
    };

    let p_count = parallel.max(1);
    let mut out = Vec::with_capacity(total_cells);
    let mut row = 0usize;
    let mut y = radius + gap * 0.5;

    while y + radius <= bound_h && out.len() < total_cells {
        let stagger = if cfg.pattern == PackPattern::HexStaggered && row % 2 == 1 {
            pitch * 0.5
        } else {
            0.0
        };
        let mut x = radius + gap * 0.5 + stagger;

        while x + radius <= bound_w && out.len() < total_cells {
            if cell_fits_in_shape(cfg, x, y, radius) {
                let idx = out.len();
                out.push(CellPlacement {
                    index: idx,
                    series_group: idx / p_count,
                    parallel_slot: idx % p_count,
                    x_mm: x,
                    y_mm: y,
                });
            }
            x += pitch;
        }

        row += 1;
        y += row_step;
    }

    assign_spatial_groups(&mut out, parallel, diam);
    out
}

pub fn group_polarity(group_idx: usize) -> Polarity {
    if group_idx.is_multiple_of(2) {
        Polarity::Negative
    } else {
        Polarity::Positive
    }
}

pub fn build_wiring_plan(
    cells: &[CellPlacement],
    cfg: LayoutConfig,
    parallel: usize,
) -> WiringPlan {
    if cells.is_empty() {
        return WiringPlan {
            group_count: 0,
            incomplete_groups: 0,
            b_minus_cell: None,
            b_plus_cell: None,
            links: Vec::new(),
        };
    }

    let p_target = parallel.max(1);
    let group_count = cells.iter().map(|c| c.series_group).max().unwrap_or(0) + 1;
    let mut incomplete_groups = 0usize;
    let mut group_cells: Vec<Vec<&CellPlacement>> = vec![Vec::new(); group_count];
    for c in cells {
        if c.series_group < group_count {
            group_cells[c.series_group].push(c);
        }
    }
    for g in &group_cells {
        if g.len() != p_target {
            incomplete_groups += 1;
        }
    }

    let b_minus_cell = group_cells.first().and_then(|g| g.first()).map(|c| c.index);
    let b_plus_cell = group_cells.last().and_then(|g| g.last()).map(|c| c.index);

    let radius_mm = cfg.cell_diam_mm.max(1.0) * 0.5;
    let mut pairs: Vec<(usize, usize)> = Vec::with_capacity(group_count.saturating_sub(1));

    for g in 0..group_count.saturating_sub(1) {
        let a_list = &group_cells[g];
        let b_list = &group_cells[g + 1];
        if a_list.is_empty() || b_list.is_empty() {
            continue;
        }
        let mut best = (a_list[0].index, b_list[0].index);
        let mut best_d = f32::INFINITY;
        for &a in a_list {
            for &b in b_list {
                let d = (a.x_mm - b.x_mm).hypot(a.y_mm - b.y_mm);
                if d < best_d {
                    best_d = d;
                    best = (a.index, b.index);
                }
            }
        }
        pairs.push(best);
    }

    for _pass in 0..4 {
        let mut improved = false;
        for g in 0..pairs.len() {
            let a_list = &group_cells[g];
            let b_list = &group_cells[g + 1];
            let mut best_pair = pairs[g];
            let mut best_score = f32::INFINITY;

            for &a in a_list {
                for &b in b_list {
                    let pa = Pos2::new(a.x_mm, a.y_mm);
                    let pb = Pos2::new(b.x_mm, b.y_mm);
                    let dist = pa.distance(pb);
                    let cell_cross =
                        segment_crosses_unrelated_cell_pos(cells, pa, pb, g, g + 1, radius_mm);
                    let strap_crosses = pairs
                        .iter()
                        .enumerate()
                        .filter(|&(other_g, _)| other_g != g)
                        .filter(|&(other_g, _)| other_g + 1 != g && g + 1 != other_g)
                        .filter(|&(_, &(oa, ob))| {
                            let (Some(ca), Some(cb)) = (cells.get(oa), cells.get(ob)) else {
                                return false;
                            };
                            segments_intersect(
                                pa,
                                pb,
                                Pos2::new(ca.x_mm, ca.y_mm),
                                Pos2::new(cb.x_mm, cb.y_mm),
                            )
                        })
                        .count() as f32;

                    let score =
                        dist + if cell_cross { 10_000.0 } else { 0.0 } + strap_crosses * 4_000.0;

                    if score < best_score {
                        best_score = score;
                        best_pair = (a.index, b.index);
                    }
                }
            }

            if best_pair != pairs[g] {
                pairs[g] = best_pair;
                improved = true;
            }
        }
        if !improved {
            break;
        }
    }

    let mut links = Vec::with_capacity(pairs.len());
    for (g, (from_idx, to_idx)) in pairs.iter().enumerate() {
        let (Some(a), Some(b)) = (cells.get(*from_idx), cells.get(*to_idx)) else {
            continue;
        };
        let pa = Pos2::new(a.x_mm, a.y_mm);
        let pb = Pos2::new(b.x_mm, b.y_mm);
        let crosses_other_cells =
            segment_crosses_unrelated_cell_pos(cells, pa, pb, g, g + 1, radius_mm);
        let crosses_other_straps = pairs
            .iter()
            .enumerate()
            .filter(|&(other_g, _)| other_g != g)
            .any(|(_, &(oa, ob))| {
                let (Some(ca), Some(cb)) = (cells.get(oa), cells.get(ob)) else {
                    return false;
                };
                segments_intersect(
                    pa,
                    pb,
                    Pos2::new(ca.x_mm, ca.y_mm),
                    Pos2::new(cb.x_mm, cb.y_mm),
                )
            });

        let from_pol = group_polarity(g);
        let to_pol = from_pol.opposite();
        links.push(SeriesLink {
            from_group: g,
            to_group: g + 1,
            from_cell: *from_idx,
            to_cell: *to_idx,
            from_polarity: from_pol,
            to_polarity: to_pol,
            length_mm: pa.distance(pb),
            crosses_other_cells,
            crosses_other_straps,
        });
    }

    WiringPlan {
        group_count,
        incomplete_groups,
        b_minus_cell,
        b_plus_cell,
        links,
    }
}

fn draw_box_shape(
    painter: &egui::Painter,
    cfg: LayoutConfig,
    origin: Pos2,
    box_px: Vec2,
    scale: f32,
) {
    let box_rect = Rect::from_min_size(origin, box_px);
    let fill = Color32::from_rgb(33, 37, 45);
    let stroke = Stroke::new(1.5, Color32::LIGHT_GRAY);

    match cfg.shape {
        BoxShape::Rectangle => {
            painter.rect_filled(box_rect, 4.0, fill);
            painter.rect_stroke(box_rect, 4.0, stroke, egui::StrokeKind::Inside);
        }
        BoxShape::RoundedRect => {
            let (w, h) = shape_bounds_mm(cfg);
            let r_px = (cfg.corner_radius_mm.clamp(0.0, w.min(h) * 0.5)) * scale;
            painter.rect_filled(box_rect, r_px, fill);
            painter.rect_stroke(box_rect, r_px, stroke, egui::StrokeKind::Inside);
        }
        BoxShape::Capsule => {
            let r_px = (box_px.x.min(box_px.y) * 0.5).max(1.0);
            painter.rect_filled(box_rect, r_px, fill);
            painter.rect_stroke(box_rect, r_px, stroke, egui::StrokeKind::Inside);
        }
        BoxShape::LShape => {
            let cut_w = (cfg.cutout_w_mm.clamp(0.0, cfg.box_w_mm * 0.8)) * scale;
            let cut_h = (cfg.cutout_h_mm.clamp(0.0, cfg.box_h_mm * 0.8)) * scale;
            let x0 = origin.x;
            let y0 = origin.y;
            let x1 = origin.x + box_px.x;
            let y1 = origin.y + box_px.y;

            let points = vec![
                Pos2::new(x0, y0),
                Pos2::new(x1 - cut_w, y0),
                Pos2::new(x1 - cut_w, y0 + cut_h),
                Pos2::new(x1, y0 + cut_h),
                Pos2::new(x1, y1),
                Pos2::new(x0, y1),
            ];
            painter.add(egui::Shape::convex_polygon(
                points.clone(),
                fill,
                Stroke::NONE,
            ));
            painter.add(egui::Shape::closed_line(points, stroke));
        }
        BoxShape::Triangle => {
            let verts = triangle_vertices_mm(cfg)
                .map(|p| Pos2::new(origin.x + p.x * scale, origin.y + p.y * scale));
            let points = verts.to_vec();
            painter.add(egui::Shape::convex_polygon(
                points.clone(),
                fill,
                Stroke::NONE,
            ));
            painter.add(egui::Shape::closed_line(points, stroke));
        }
        BoxShape::RoundedTriangle => {
            let (w, h) = shape_bounds_mm(cfg);
            let max_r = w.min(h) * 0.35;
            let r_px = cfg.corner_radius_mm.clamp(0.0, max_r) * scale;
            let verts = triangle_vertices_mm(cfg)
                .map(|p| Pos2::new(origin.x + p.x * scale, origin.y + p.y * scale));
            let points = rounded_triangle_points(verts, r_px, 10);
            painter.add(egui::Shape::convex_polygon(
                points.clone(),
                fill,
                Stroke::NONE,
            ));
            painter.add(egui::Shape::closed_line(points, stroke));
        }
    }
}

fn draw_busbar_underlay(
    painter: &egui::Painter,
    cells: &[CellPlacement],
    group_count: usize,
    origin: Pos2,
    scale: f32,
    r_px: f32,
) {
    if cells.is_empty() {
        return;
    }

    let to_px = |c: &CellPlacement| Pos2::new(origin.x + c.x_mm * scale, origin.y + c.y_mm * scale);

    for g in 0..group_count {
        let g_cells: Vec<&CellPlacement> = cells.iter().filter(|c| c.series_group == g).collect();
        if g_cells.len() < 2 {
            continue;
        }

        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for c in &g_cells {
            let p = to_px(c);
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }

        let pad_rect = Rect::from_min_max(
            Pos2::new(min_x - r_px * 0.72, min_y - r_px * 0.72),
            Pos2::new(max_x + r_px * 0.72, max_y + r_px * 0.72),
        );
        let border_color = match group_polarity(g) {
            Polarity::Negative => Color32::from_rgba_unmultiplied(125, 211, 252, 165),
            Polarity::Positive => Color32::from_rgba_unmultiplied(253, 224, 71, 165),
        };
        let fill = Color32::from_rgba_unmultiplied(15, 23, 42, 110);

        painter.rect_filled(pad_rect, (r_px * 0.45).max(3.0), fill);
        painter.rect_stroke(
            pad_rect,
            (r_px * 0.45).max(3.0),
            Stroke::new(1.2, border_color),
            egui::StrokeKind::Inside,
        );
    }
}

fn draw_intra_series_wires(
    painter: &egui::Painter,
    cells: &[CellPlacement],
    group_count: usize,
    origin: Pos2,
    scale: f32,
    r_px: f32,
) {
    let wire_w = (r_px * 0.16).clamp(1.4, 2.4);
    let pad_r = (r_px * 0.18).clamp(2.0, 3.6);

    for g in 0..group_count {
        let g_cells: Vec<Pos2> = cells
            .iter()
            .filter(|c| c.series_group == g)
            .map(|c| Pos2::new(origin.x + c.x_mm * scale, origin.y + c.y_mm * scale))
            .collect();
        if g_cells.len() < 2 {
            continue;
        }

        let base = series_color(g);
        let wire_color = Color32::from_rgba_unmultiplied(
            base.r().saturating_add(40),
            base.g().saturating_add(40),
            base.b().saturating_add(40),
            235,
        );

        let mut connected = vec![false; g_cells.len()];
        connected[0] = true;
        let mut edges = Vec::with_capacity(g_cells.len() - 1);

        while edges.len() + 1 < g_cells.len() {
            let mut best = (0usize, 1usize);
            let mut best_d = f32::INFINITY;
            for (i, &pi) in g_cells.iter().enumerate() {
                if !connected[i] {
                    continue;
                }
                for (j, &pj) in g_cells.iter().enumerate() {
                    if connected[j] {
                        continue;
                    }
                    let d = pi.distance(pj);
                    if d < best_d {
                        best_d = d;
                        best = (i, j);
                    }
                }
            }
            connected[best.1] = true;
            edges.push(best);
        }

        for (i, j) in edges {
            let pa = g_cells[i];
            let pb = g_cells[j];
            painter.line_segment(
                [pa, pb],
                Stroke::new(wire_w + 2.0, Color32::from_rgb(12, 14, 18)),
            );
            painter.line_segment([pa, pb], Stroke::new(wire_w, wire_color));
        }

        for &p in &g_cells {
            painter.circle_filled(p, pad_r, Color32::from_rgb(226, 232, 240));
            painter.circle_stroke(p, pad_r, Stroke::new(1.0, Color32::from_rgb(15, 23, 42)));
        }
    }
}

fn draw_segment_with_halo(
    painter: &egui::Painter,
    a: Pos2,
    b: Pos2,
    core_w: f32,
    core_color: Color32,
) {
    painter.line_segment(
        [a, b],
        Stroke::new(core_w + 2.6, Color32::from_rgb(12, 14, 18)),
    );
    painter.line_segment([a, b], Stroke::new(core_w, core_color));
}

fn draw_wiring_overlay(
    painter: &egui::Painter,
    cells: &[CellPlacement],
    plan: &WiringPlan,
    box_rect: Rect,
    origin: Pos2,
    scale: f32,
    r_px: f32,
) {
    if cells.is_empty() || plan.group_count == 0 {
        return;
    }

    draw_intra_series_wires(painter, cells, plan.group_count, origin, scale, r_px);

    let to_px = |c: &CellPlacement| Pos2::new(origin.x + c.x_mm * scale, origin.y + c.y_mm * scale);
    let jumper_w = (r_px * 0.24).clamp(2.0, 3.6);

    let mut hovered_link: Option<&SeriesLink> = None;
    let pointer_pos = painter.ctx().input(|i| i.pointer.hover_pos());

    for link in &plan.links {
        debug_assert_eq!(link.to_group, link.from_group + 1);
        debug_assert_eq!(link.to_polarity, link.from_polarity.opposite());

        let (Some(a), Some(b)) = (cells.get(link.from_cell), cells.get(link.to_cell)) else {
            continue;
        };
        let pa = to_px(a);
        let pb = to_px(b);

        if let Some(pos) = pointer_pos {
            if dist_to_segment(pos, pa, pb) <= (jumper_w * 2.5).max(6.0) {
                hovered_link = Some(link);
            }
        }

        let dir = (pb - pa).normalized();
        let trim = (r_px * 0.45).min(pa.distance(pb) * 0.25);
        let p0 = pa + dir * trim;
        let p1 = pb - dir * trim;

        let color = if link.crosses_other_cells || link.crosses_other_straps {
            Color32::from_rgb(251, 191, 36)
        } else {
            Color32::from_rgb(248, 113, 113)
        };

        draw_segment_with_halo(painter, p0, p1, jumper_w, color);
        painter.circle_filled(p0, jumper_w * 0.8, color);
        painter.circle_filled(p1, jumper_w * 0.8, color);
    }

    if let Some(link) = hovered_link {
        let anchor = pointer_pos.unwrap_or(box_rect.min);
        let mut flags = Vec::new();
        if link.crosses_other_cells {
            flags.push("CELL-CROSS");
        }
        if link.crosses_other_straps {
            flags.push("STRAP-CROSS");
        }
        let flag_suffix = if flags.is_empty() {
            String::new()
        } else {
            format!(" · {}", flags.join("+"))
        };
        let tag = format!(
            "S{}({}) -> S{}({}) · {:.1} mm{}",
            link.from_group + 1,
            link.from_polarity.symbol(),
            link.to_group + 1,
            link.to_polarity.symbol(),
            link.length_mm,
            flag_suffix
        );
        let pill_w = (tag.len() as f32 * 6.6 + 16.0).max(100.0);
        let pill_rect = Rect::from_min_size(
            Pos2::new(anchor.x + 12.0, anchor.y - 26.0),
            Vec2::new(pill_w, 22.0),
        );
        painter.rect_filled(pill_rect, 4.0, Color32::from_rgb(15, 23, 42));
        painter.rect_stroke(
            pill_rect,
            4.0,
            Stroke::new(1.0, Color32::from_gray(110)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            pill_rect.center(),
            egui::Align2::CENTER_CENTER,
            tag,
            egui::FontId::proportional(11.0),
            Color32::WHITE,
        );
    }

    let font_size = (r_px * 0.56).clamp(8.5, 13.0);
    for g in 0..plan.group_count {
        let g_cells: Vec<&CellPlacement> = cells.iter().filter(|c| c.series_group == g).collect();
        if g_cells.is_empty() {
            continue;
        }
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for c in &g_cells {
            let p = to_px(c);
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }

        let label = format!("S{}", g + 1);
        let pill_w = (label.len() as f32 * font_size * 0.65 + 10.0).max(20.0);
        let pill_h = font_size + 5.0;

        let cx = ((min_x + max_x) * 0.5).clamp(
            box_rect.left() + pill_w * 0.5 + 3.0,
            box_rect.right() - pill_w * 0.5 - 3.0,
        );
        let cy = ((min_y + max_y) * 0.5).clamp(
            box_rect.top() + pill_h * 0.5 + 3.0,
            box_rect.bottom() - pill_h * 0.5 - 3.0,
        );
        let center = Pos2::new(cx, cy);
        let pill = Rect::from_center_size(center, Vec2::new(pill_w, pill_h));

        painter.rect_filled(
            pill,
            pill_h * 0.5,
            Color32::from_rgba_unmultiplied(10, 12, 16, 225),
        );
        painter.rect_stroke(
            pill,
            pill_h * 0.5,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 110)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(font_size),
            Color32::WHITE,
        );
    }

    let badge_r = (r_px * 0.66).clamp(8.0, 15.0);
    if let Some(idx) = plan.b_minus_cell {
        if let Some(cell) = cells.get(idx) {
            let p = to_px(cell);
            painter.circle_filled(p, badge_r, Color32::from_rgb(37, 99, 235));
            painter.circle_stroke(p, badge_r, Stroke::new(1.8, Color32::WHITE));
            painter.text(
                p,
                egui::Align2::CENTER_CENTER,
                "B-",
                egui::FontId::proportional((badge_r * 0.9).max(9.0)),
                Color32::WHITE,
            );
        }
    }
    if let Some(idx) = plan.b_plus_cell {
        if let Some(cell) = cells.get(idx) {
            let p = to_px(cell);
            painter.circle_filled(p, badge_r, Color32::from_rgb(220, 38, 38));
            painter.circle_stroke(p, badge_r, Stroke::new(1.8, Color32::WHITE));
            painter.text(
                p,
                egui::Align2::CENTER_CENTER,
                "B+",
                egui::FontId::proportional((badge_r * 0.9).max(9.0)),
                Color32::WHITE,
            );
        }
    }
}

pub fn draw_visualizer(
    ui: &mut egui::Ui,
    cfg: &mut LayoutConfig,
    total_cells: usize,
    parallel: usize,
) {
    let cells = compute_cells(*cfg, total_cells, parallel);
    let plan = build_wiring_plan(&cells, *cfg, parallel);

    let canvas_h = cfg.visualizer_height_px.clamp(240.0, 1400.0);
    let canvas_size = Vec2::new(ui.available_width().max(260.0), canvas_h);
    let (response, painter) = ui.allocate_painter(canvas_size, Sense::hover());
    let rect = response.rect;

    painter.rect_filled(rect, 6.0, Color32::from_rgb(20, 22, 27));
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, Color32::from_gray(65)),
        egui::StrokeKind::Inside,
    );

    let pad = 18.0;
    let (box_w, box_h) = shape_bounds_mm(*cfg);
    let scale = ((rect.width() - pad * 2.0) / box_w)
        .min((rect.height() - pad * 2.0) / box_h)
        .max(0.1);

    let box_px = Vec2::new(box_w * scale, box_h * scale);
    let origin = Pos2::new(
        rect.center().x - box_px.x * 0.5,
        rect.center().y - box_px.y * 0.5,
    );
    let box_rect = Rect::from_min_size(origin, box_px);

    draw_box_shape(&painter, *cfg, origin, box_px, scale);

    let r_px = (cfg.cell_diam_mm * 0.5 * scale).max(1.5);

    if cfg.show_wiring {
        draw_busbar_underlay(&painter, &cells, plan.group_count, origin, scale, r_px);
    }

    let pointer = ui.input(|i| i.pointer.hover_pos());
    let mut hovered: Option<&CellPlacement> = None;

    for cell in &cells {
        let center = Pos2::new(origin.x + cell.x_mm * scale, origin.y + cell.y_mm * scale);
        let color = series_color(cell.series_group);

        painter.circle_filled(center, r_px, color);
        painter.circle_stroke(
            center,
            r_px,
            Stroke::new(1.0, Color32::from_rgb(15, 17, 20)),
        );

        if r_px >= 7.5 {
            let pol = group_polarity(cell.series_group).symbol();
            let pol_font = (r_px * 0.85).clamp(11.0, 22.0);
            let pol_pos = Pos2::new(center.x, center.y - r_px * 0.42);
            painter.text(
                pol_pos,
                egui::Align2::CENTER_CENTER,
                pol,
                egui::FontId::proportional(pol_font),
                Color32::from_rgba_unmultiplied(10, 12, 16, 210),
            );
            painter.text(
                Pos2::new(pol_pos.x - 0.8, pol_pos.y - 0.8),
                egui::Align2::CENTER_CENTER,
                pol,
                egui::FontId::proportional(pol_font),
                Color32::WHITE,
            );
        }

        if let Some(pos) = pointer {
            if pos.distance(center) <= r_px {
                hovered = Some(cell);
            }
        }
    }

    if cfg.show_wiring {
        draw_wiring_overlay(&painter, &cells, &plan, box_rect, origin, scale, r_px);
    }

    if let Some(cell) = hovered {
        let center = Pos2::new(origin.x + cell.x_mm * scale, origin.y + cell.y_mm * scale);
        let pol = group_polarity(cell.series_group).symbol();
        painter.circle_stroke(center, r_px + 1.5, Stroke::new(2.0, Color32::WHITE));
        response.on_hover_text(format!(
            "Cell #{} · S{}P{} ({}) · ({:.1}, {:.1}) mm",
            cell.index + 1,
            cell.series_group + 1,
            cell.parallel_slot + 1,
            pol,
            cell.x_mm,
            cell.y_mm
        ));
    }

    let handle_size = Vec2::new(ui.available_width().max(260.0), 12.0);
    let (handle_resp, handle_painter) = ui.allocate_painter(handle_size, Sense::drag());
    if handle_resp.dragged() {
        cfg.visualizer_height_px =
            (cfg.visualizer_height_px + handle_resp.drag_delta().y).clamp(240.0, 1400.0);
    }
    let grip_color = if handle_resp.hovered() || handle_resp.dragged() {
        Color32::from_rgb(125, 211, 252)
    } else {
        Color32::from_gray(90)
    };
    let grip_y = handle_resp.rect.center().y;
    handle_painter.line_segment(
        [
            Pos2::new(handle_resp.rect.center().x - 36.0, grip_y),
            Pos2::new(handle_resp.rect.center().x + 36.0, grip_y),
        ],
        Stroke::new(3.0, grip_color),
    );
    handle_resp.on_hover_text("Drag vertically to resize visualizer");

    ui.add_space(4.0);
    if cells.len() >= total_cells {
        ui.colored_label(
            Color32::from_rgb(102, 187, 106),
            format!("Fit OK: {}/{} cells placed", cells.len(), total_cells),
        );
    } else {
        ui.colored_label(
            Color32::from_rgb(239, 83, 80),
            format!(
                "Overflow: only {}/{} cells fit — adjust side lengths or shape",
                cells.len(),
                total_cells
            ),
        );
    }

    let cell_crossings = plan.cell_crossing_count();
    let strap_crossings = plan.strap_crossing_count();
    let max_strap_mm = plan
        .links
        .iter()
        .map(|l| l.length_mm)
        .fold(0.0_f32, f32::max);
    let chain_ok = plan.is_chain_valid(plan.group_count);

    let audit_color = if !chain_ok || cell_crossings > 0 || strap_crossings > 0 {
        Color32::from_rgb(251, 191, 36)
    } else {
        Color32::from_rgb(148, 163, 184)
    };
    ui.colored_label(
        audit_color,
        format!(
            "Electrical check: {}S groups · chain {} · {} incomplete · {} cell / {} strap crossing(s) · max strap {:.1} mm",
            plan.group_count,
            if chain_ok { "ok" } else { "incomplete" },
            plan.incomplete_groups,
            cell_crossings,
            strap_crossings,
            max_strap_mm
        ),
    );
}
