#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PackConfig {
    pub series: u16,
    pub parallel: u16,
    pub cell_ah: f64,
    pub cell_nom_v: f64,
    pub cell_full_v: f64,
    pub cell_cut_v: f64,
    pub cell_cont_a: f64,
    pub usable_ratio: f64,
    pub wh_per_km: f64,
    pub controller_batt_a: f64,
    pub controller_phase_a: f64,
    pub sag_drop_pct: f64,
}

impl Default for PackConfig {
    fn default() -> Self {
        Self {
            series: 14,
            parallel: 4,
            cell_ah: 5.0,
            cell_nom_v: 3.6,
            cell_full_v: 4.2,
            cell_cut_v: 2.8,
            cell_cont_a: 10.0,
            usable_ratio: 0.88,
            wh_per_km: 35.0,
            controller_batt_a: 35.0,
            controller_phase_a: 90.0,
            sag_drop_pct: 10.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PackReport {
    pub total_cells: usize,
    pub nominal_v: f64,
    pub full_v: f64,
    pub cutoff_v: f64,
    pub capacity_ah: f64,
    pub total_wh: f64,
    pub usable_wh: f64,
    pub safe_cell_pack_a: f64,
    pub sag_v: f64,
    pub est_batt_kw: f64,
    pub est_range_km: f64,
    pub over_cell_rating: bool,
}

pub fn calculate_pack(cfg: PackConfig) -> PackReport {
    let s = f64::from(cfg.series.max(1));
    let p = f64::from(cfg.parallel.max(1));

    let total_cells = usize::from(cfg.series) * usize::from(cfg.parallel);
    let nominal_v = s * cfg.cell_nom_v;
    let full_v = s * cfg.cell_full_v;
    let cutoff_v = s * cfg.cell_cut_v;
    let capacity_ah = p * cfg.cell_ah;
    let total_wh = nominal_v * capacity_ah;
    let usable_wh = total_wh * cfg.usable_ratio.clamp(0.0, 1.0);

    let raw_pack_a = p * cfg.cell_cont_a;
    let safe_cell_pack_a = raw_pack_a * 0.85;

    let sag_factor = (1.0 - cfg.sag_drop_pct / 100.0).clamp(0.5, 1.0);
    let sag_v = nominal_v * sag_factor;
    let est_batt_kw = (sag_v * cfg.controller_batt_a) / 1000.0;

    let est_range_km = if cfg.wh_per_km > 0.1 {
        usable_wh / cfg.wh_per_km
    } else {
        0.0
    };

    PackReport {
        total_cells,
        nominal_v,
        full_v,
        cutoff_v,
        capacity_ah,
        total_wh,
        usable_wh,
        safe_cell_pack_a,
        sag_v,
        est_batt_kw,
        est_range_km,
        over_cell_rating: cfg.controller_batt_a > safe_cell_pack_a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_math_matches_expected_values() {
        let cfg = PackConfig {
            series: 14,
            parallel: 4,
            cell_ah: 5.0,
            cell_nom_v: 3.6,
            controller_batt_a: 30.0,
            sag_drop_pct: 10.0,
            wh_per_km: 30.0,
            ..PackConfig::default()
        };
        let r = calculate_pack(cfg);
        assert_eq!(r.total_cells, 56);
        assert!((r.nominal_v - 50.4).abs() < 1e-6);
        assert!((r.capacity_ah - 20.0).abs() < 1e-6);
        assert!((r.total_wh - 1008.0).abs() < 1e-6);
        assert!(!r.over_cell_rating);
    }
}
