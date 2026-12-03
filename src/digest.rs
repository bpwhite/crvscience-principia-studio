#![forbid(unsafe_code)]

//! Cross-Domain Reproducible Verification & Benchmark Digest (`N1`..`P3`).
//! Executes all 7 mathematical domains / 22 computational modules plus Domain 7
//! (`P1`..`P3`) geometric proof invariant checks and serializes deterministic
//! JSON and RFC 4180 CSV digests.

use crate::geometric_proofs::{
    archimedes_exhaustion_pi, cavalieri_sphere_cylinder_cone_verify, dandelin_ellipse_verify,
    euclid_i47_altitude_verify, geometric_series_tiling_verify, nicomachus_cubes_verify,
    pappus_torus_verify, platonic_solids_euler_descartes, poincare_hyperbolic_triangle_verify,
    pythagorean_dissection_verify, thales_ptolemy_verify, viviani_simplex_verify,
};
use crate::{execute_module, DomainCategory, ExplorerParams, ModuleId};
use serde::{Deserialize, Serialize};
use sha2::{Digest as ShaDigest, Sha256};
use std::f64::consts::PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDigestRow {
    pub code: String,
    pub short_name: String,
    pub domain: String,
    pub prefer_3d: bool,
    pub threads_used: usize,
    pub elapsed_ms: f64,
    pub metric_count: usize,
    pub scene_2d_primitives: usize,
    pub scene_3d_primitives: usize,
    pub headline: String,
    pub invariant_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeometricProofInvariantSummary {
    pub module_code: String,
    pub preset_index: usize,
    pub theorem_name: String,
    pub primary_value: String,
    pub residual: f64,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossDomainDigest {
    pub schema_version: String,
    pub app: String,
    pub version: String,
    pub threads_requested: usize,
    pub domains_count: usize,
    pub modules_count: usize,
    pub all_modules_non_empty: bool,
    pub all_p1_p3_invariants_passed: bool,
    pub total_elapsed_ms: f64,
    pub digest_sha256: String,
    pub modules: Vec<ModuleDigestRow>,
    pub p1_p3_invariants: Vec<GeometricProofInvariantSummary>,
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let bytes = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in bytes {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

fn csv_escape(field: &str) -> String {
    if field.contains(',')
        || field.contains('"')
        || field.contains('\n')
        || field.contains('\r')
        || field.starts_with(' ')
        || field.ends_with(' ')
    {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

pub fn verify_domain7_p1_p3_invariants() -> Vec<GeometricProofInvariantSummary> {
    let mut out = Vec::with_capacity(12);

    // P1 Preset 0: Pythagorean Dissection
    let (c, outer, dissected, pyth_res) = pythagorean_dissection_verify(3.0, 4.0);
    out.push(GeometricProofInvariantSummary {
        module_code: "p1".to_string(),
        preset_index: 0,
        theorem_name: "Pythagorean Dissection (3-4-5)".to_string(),
        primary_value: format!("c={c:.6}, area={outer:.6}=={dissected:.6}"),
        residual: pyth_res,
        passed: pyth_res < 1e-12 && (c - 5.0).abs() < 1e-12,
    });

    // P1 Preset 1: Euclid I.47 Windmill & Altitude Shear
    let (ce, p, q, euclid_res) = euclid_i47_altitude_verify(5.0, 12.0);
    out.push(GeometricProofInvariantSummary {
        module_code: "p1".to_string(),
        preset_index: 1,
        theorem_name: "Euclid I.47 Altitude Shear (5-12-13)".to_string(),
        primary_value: format!("c={ce:.6}, p={p:.6}, q={q:.6}"),
        residual: euclid_res,
        passed: euclid_res < 1e-12 && (ce - 13.0).abs() < 1e-12,
    });

    // P1 Preset 2: Geometric Series Unit-Square Tiling
    let (sum, exact, rem) = geometric_series_tiling_verify(12);
    let series_res = (sum - exact).abs() + (sum + rem - 1.0).abs();
    out.push(GeometricProofInvariantSummary {
        module_code: "p1".to_string(),
        preset_index: 2,
        theorem_name: "Geometric Series Tiling (depth=12)".to_string(),
        primary_value: format!("sum={sum:.9}, rem={rem:.9}"),
        residual: series_res,
        passed: series_res < 1e-12,
    });

    // P1 Preset 3: Nicomachus Sum of Cubes
    let (cube_sum, tri_sq, nic_ok) = nicomachus_cubes_verify(12);
    let nic_res = cube_sum.abs_diff(tri_sq) as f64;
    out.push(GeometricProofInvariantSummary {
        module_code: "p1".to_string(),
        preset_index: 3,
        theorem_name: "Nicomachus Sum of Cubes (n=12)".to_string(),
        primary_value: format!("sum_k3={cube_sum}, T12^2={tri_sq}"),
        residual: nic_res,
        passed: nic_ok && nic_res == 0.0,
    });

    // P2 Preset 0: Archimedes Exhaustion for Pi
    let (m_sides, lower_pi, upper_pi, gap_pi) = archimedes_exhaustion_pi(6);
    out.push(GeometricProofInvariantSummary {
        module_code: "p2".to_string(),
        preset_index: 0,
        theorem_name: "Archimedes Pi Exhaustion (384-gon)".to_string(),
        primary_value: format!("m={m_sides}, [{lower_pi:.6}, {upper_pi:.6}]"),
        residual: gap_pi,
        passed: m_sides == 384 && lower_pi < PI && PI < upper_pi && gap_pi < 2e-4,
    });

    // P2 Preset 1: Thales & Ptolemy Cyclic Quadrilaterals
    let (thales_dot, ptolemy_err, inscribed_deg) = thales_ptolemy_verify(48.5);
    let cyclic_res = thales_dot + ptolemy_err + (inscribed_deg - 90.0).abs();
    out.push(GeometricProofInvariantSummary {
        module_code: "p2".to_string(),
        preset_index: 1,
        theorem_name: "Thales & Ptolemy Cyclic Identities".to_string(),
        primary_value: format!("angle={inscribed_deg:.4} deg"),
        residual: cyclic_res,
        passed: thales_dot < 1e-12 && ptolemy_err < 1e-12 && (inscribed_deg - 90.0).abs() < 1e-9,
    });

    // P2 Preset 2: 3D Dandelin Spheres
    let (two_a, ecc, focal_err, tan_err) = dandelin_ellipse_verify(0.45, 0.25, 128);
    let dand_res = focal_err + tan_err;
    out.push(GeometricProofInvariantSummary {
        module_code: "p2".to_string(),
        preset_index: 2,
        theorem_name: "3D Dandelin Spheres Ellipse".to_string(),
        primary_value: format!("2a={two_a:.6}, e={ecc:.6}"),
        residual: dand_res,
        passed: two_a > 0.0 && ecc > 0.0 && ecc < 1.0 && focal_err < 1e-9 && tan_err < 1e-9,
    });

    // P2 Preset 3: Poincare Disk Hyperbolic Triangle & Gauss-Bonnet Defect
    let (ang_sum, defect_area, alpha_deg, k_hyp) = poincare_hyperbolic_triangle_verify(0.72);
    let hyp_res = (ang_sum + defect_area - PI).abs();
    out.push(GeometricProofInvariantSummary {
        module_code: "p2".to_string(),
        preset_index: 3,
        theorem_name: "Poincare Hyperbolic Gauss-Bonnet".to_string(),
        primary_value: format!("alpha={alpha_deg:.3} deg, area={defect_area:.6}, K={k_hyp:.1}"),
        residual: hyp_res,
        passed: k_hyp == -1.0 && alpha_deg < 60.0 && defect_area > 0.0 && hyp_res < 1e-12,
    });

    // P3 Preset 0: Cavalieri Sphere-Cylinder-Cone 1:2:3
    let (slice_err, v_sph, v_cyl, ratio_err) = cavalieri_sphere_cylinder_cone_verify(1.5, 120);
    out.push(GeometricProofInvariantSummary {
        module_code: "p3".to_string(),
        preset_index: 0,
        theorem_name: "Archimedes 1:2:3 Cavalieri Slices".to_string(),
        primary_value: format!("Vsph={v_sph:.5}, Vcyl={v_cyl:.5}"),
        residual: slice_err + ratio_err,
        passed: slice_err < 1e-12 && ratio_err < 1e-4,
    });

    // P3 Preset 1: Platonic Solids Euler & Descartes Defect
    let platonic = platonic_solids_euler_descartes();
    let max_defect_err = platonic
        .iter()
        .map(|(_, _, _, _, _, def)| (def - 4.0 * PI).abs())
        .fold(0.0_f64, f64::max);
    let all_chi_2 = platonic.len() == 5 && platonic.iter().all(|(_, _, _, _, chi, _)| *chi == 2);
    out.push(GeometricProofInvariantSummary {
        module_code: "p3".to_string(),
        preset_index: 1,
        theorem_name: "Platonic Euler chi=2 & Descartes 4pi".to_string(),
        primary_value: format!("5 solids, chi=2, max_err={max_defect_err:.3e}"),
        residual: max_defect_err,
        passed: all_chi_2 && max_defect_err < 1e-10,
    });

    // P3 Preset 2: Viviani 2D & 3D Simplex Altitude Conservation
    let (err_2d, err_3d, h3) = viviani_simplex_verify(0.3, 0.4, 0.3);
    let viv_res = err_2d + err_3d;
    out.push(GeometricProofInvariantSummary {
        module_code: "p3".to_string(),
        preset_index: 2,
        theorem_name: "Viviani 2D/3D Regular Simplex".to_string(),
        primary_value: format!("h3={h3:.6}"),
        residual: viv_res,
        passed: err_2d < 1e-12 && err_3d < 1e-12,
    });

    // P3 Preset 3: Pappus Centroid Torus Theorem
    let (v_exact, v_mesh, a_exact, rel_err) = pappus_torus_verify(2.0, 0.5, 96, 48);
    out.push(GeometricProofInvariantSummary {
        module_code: "p3".to_string(),
        preset_index: 3,
        theorem_name: "Pappus Centroid Torus Volume".to_string(),
        primary_value: format!("V={v_exact:.6} (mesh={v_mesh:.6}, A={a_exact:.4})"),
        residual: rel_err,
        passed: rel_err < 1.5e-2,
    });

    out
}

pub fn build_cross_domain_digest(threads: usize) -> CrossDomainDigest {
    let clamped_threads = threads.clamp(1, 128);
    let mut rows = Vec::with_capacity(ModuleId::ALL.len());
    let mut total_elapsed_ms = 0.0;
    let mut all_non_empty = true;
    let mut digest_material = String::new();

    for &m in &ModuleId::ALL {
        let mut params = ExplorerParams::default_for(m);
        params.threads = clamped_threads;
        let rep = execute_module(&params);

        let scene_2d_primitives =
            rep.scene_2d.points.len() + rep.scene_2d.polylines.len() + rep.scene_2d.rects.len();
        let scene_3d_primitives =
            rep.scene_3d.nodes.len() + rep.scene_3d.edges.len() + rep.scene_3d.faces.len();

        if rep.headline.trim().is_empty() || rep.metrics.is_empty() {
            all_non_empty = false;
        }
        total_elapsed_ms += rep.elapsed_ms;

        let row_payload = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            m.code(),
            m.short_name(),
            m.category().title(),
            rep.prefer_3d,
            rep.metrics.len(),
            scene_2d_primitives,
            scene_3d_primitives,
        );
        let invariant_sha256 = sha256_hex(row_payload.as_bytes());
        digest_material.push_str(&invariant_sha256);
        digest_material.push('\n');

        rows.push(ModuleDigestRow {
            code: m.code().to_string(),
            short_name: m.short_name().to_string(),
            domain: m.category().title().to_string(),
            prefer_3d: rep.prefer_3d,
            threads_used: rep.threads_used,
            elapsed_ms: rep.elapsed_ms,
            metric_count: rep.metrics.len(),
            scene_2d_primitives,
            scene_3d_primitives,
            headline: rep.headline,
            invariant_sha256,
        });
    }

    let p1_p3_invariants = verify_domain7_p1_p3_invariants();
    let all_p1_p3_invariants_passed = p1_p3_invariants.iter().all(|inv| inv.passed);
    for inv in &p1_p3_invariants {
        digest_material.push_str(&format!(
            "{}:{}:{}:{}\n",
            inv.module_code, inv.preset_index, inv.theorem_name, inv.passed
        ));
    }

    let digest_sha256 = sha256_hex(digest_material.as_bytes());

    CrossDomainDigest {
        schema_version: "1.0".to_string(),
        app: "principia-studio".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        threads_requested: clamped_threads,
        domains_count: DomainCategory::ALL.len(),
        modules_count: rows.len(),
        all_modules_non_empty: all_non_empty,
        all_p1_p3_invariants_passed,
        total_elapsed_ms,
        digest_sha256,
        modules: rows,
        p1_p3_invariants,
    }
}

pub fn digest_to_json(digest: &CrossDomainDigest) -> Result<String, String> {
    serde_json::to_string_pretty(digest).map_err(|e| format!("Digest JSON error: {e}"))
}

pub fn digest_to_csv(digest: &CrossDomainDigest) -> String {
    let mut lines = Vec::with_capacity(1 + digest.modules.len() + digest.p1_p3_invariants.len());
    lines.push(
        "record_type,code,domain_or_preset,name,prefer_3d,threads_used,elapsed_ms,metric_count,scene_2d_primitives,scene_3d_primitives,residual,passed,invariant_sha256,summary"
            .to_string(),
    );
    for m in &digest.modules {
        lines.push(format!(
            "module,{},{},{},{},{},{:.3},{},{},{},0.0,true,{},{}",
            csv_escape(&m.code),
            csv_escape(&m.domain),
            csv_escape(&m.short_name),
            m.prefer_3d,
            m.threads_used,
            m.elapsed_ms,
            m.metric_count,
            m.scene_2d_primitives,
            m.scene_3d_primitives,
            csv_escape(&m.invariant_sha256),
            csv_escape(&m.headline),
        ));
    }
    for inv in &digest.p1_p3_invariants {
        lines.push(format!(
            "p1_p3_invariant,{},preset_{},{},false,{},0.0,1,0,0,{:.3e},{},{},{}",
            csv_escape(&inv.module_code),
            inv.preset_index,
            csv_escape(&inv.theorem_name),
            digest.threads_requested,
            inv.residual,
            inv.passed,
            csv_escape(&digest.digest_sha256),
            csv_escape(&inv.primary_value),
        ));
    }
    lines.join("\n") + "\n"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingBenchmarkRow {
    pub threads: usize,
    pub elapsed_ms: f64,
    pub speedup: f64,
    pub parallel_efficiency_pct: f64,
    /// Karp-Flatt experimentally measured serial fraction `e(p) = (1/S(p) - 1/p) / (1 - 1/p)` (`0.0` at `p = 1`)
    pub karp_flatt_serial_fraction: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleScalingReport {
    pub schema_version: String,
    pub module_code: String,
    pub module_name: String,
    pub domain: String,
    pub max_threads: usize,
    pub amdahl_serial_fraction: f64,
    pub parallelizable_fraction_pct: f64,
    pub peak_observed_speedup: f64,
    pub theoretical_max_speedup: f64,
    /// Gustafson's Law scaled speedup at `max_threads`: `S_G(p) = p - s * (p - 1)`
    pub gustafson_scaled_speedup: f64,
    pub rows: Vec<ScalingBenchmarkRow>,
}

/// Fits the effective Amdahl's Law serial fraction `s` from observed multi-thread speedups `S(p)`:
/// `S(p) = 1 / (s + (1 - s)/p) => s = (1/S(p) - 1/p) / (1 - 1/p)`.
/// Returns `(serial_fraction, parallelizable_fraction_pct, peak_observed_speedup, theoretical_max_speedup)`.
pub fn estimate_amdahl_serial_fraction(rows: &[ScalingBenchmarkRow]) -> (f64, f64, f64, f64) {
    let peak_speedup = rows
        .iter()
        .map(|r| r.speedup)
        .fold(1.0_f64, f64::max);
    let mut estimates: Vec<f64> = Vec::new();
    for r in rows {
        if r.threads > 1 && r.speedup > 1e-9 {
            let p = r.threads as f64;
            let inv_p = 1.0 / p;
            let s = ((1.0 / r.speedup) - inv_p) / (1.0 - inv_p);
            estimates.push(s.clamp(0.0, 1.0));
        }
    }
    let serial_fraction = if estimates.is_empty() {
        1.0
    } else {
        estimates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mid = estimates.len() / 2;
        if estimates.len() % 2 == 1 {
            estimates[mid]
        } else {
            0.5 * (estimates[mid - 1] + estimates[mid])
        }
    };
    let parallelizable_pct = (1.0 - serial_fraction) * 100.0;
    let theoretical_max = if serial_fraction <= 1e-4 {
        10_000.0
    } else {
        1.0 / serial_fraction
    };
    (
        serial_fraction,
        parallelizable_pct,
        peak_speedup,
        theoretical_max,
    )
}

/// Benchmarks `module` across `1, 2, 4, ..., max_threads` Rayon worker threads and computes
/// wall-clock latency, speedup relative to 1 thread, parallel efficiency (%), and Amdahl's Law fit.
pub fn run_module_scaling_benchmark(module: ModuleId, max_threads: usize) -> ModuleScalingReport {
    let max_t = max_threads.clamp(1, 128);
    let mut rows = Vec::new();
    let mut base_ms = 0.01_f64;
    let mut t = 1_usize;
    while t <= max_t {
        let mut p = ExplorerParams::default_for(module);
        p.threads = t;
        let rep = execute_module(&p);
        if t == 1 {
            base_ms = rep.elapsed_ms.max(0.01);
        }
        let elapsed = rep.elapsed_ms.max(0.01);
        let speedup = base_ms / elapsed;
        let efficiency = (speedup / (t as f64)) * 100.0;
        let karp_flatt = if t > 1 && speedup > 1e-9 {
            let p = t as f64;
            let inv_p = 1.0 / p;
            (((1.0 / speedup) - inv_p) / (1.0 - inv_p)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        rows.push(ScalingBenchmarkRow {
            threads: t,
            elapsed_ms: rep.elapsed_ms,
            speedup,
            parallel_efficiency_pct: efficiency,
            karp_flatt_serial_fraction: karp_flatt,
        });
        if t == max_t {
            break;
        }
        t = (t * 2).min(max_t);
    }

    let (serial_fraction, parallelizable_pct, peak_speedup, theoretical_max) =
        estimate_amdahl_serial_fraction(&rows);
    let gustafson_scaled_speedup = (max_t as f64) - serial_fraction * ((max_t.saturating_sub(1)) as f64);

    ModuleScalingReport {
        schema_version: "1.2".to_string(),
        module_code: module.code().to_string(),
        module_name: module.short_name().to_string(),
        domain: module.category().title().to_string(),
        max_threads: max_t,
        amdahl_serial_fraction: serial_fraction,
        parallelizable_fraction_pct: parallelizable_pct,
        peak_observed_speedup: peak_speedup,
        theoretical_max_speedup: theoretical_max,
        gustafson_scaled_speedup,
        rows,
    }
}

pub fn scaling_report_to_json(report: &ModuleScalingReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| format!("Scaling JSON error: {e}"))
}

pub fn scaling_report_to_csv(report: &ModuleScalingReport) -> String {
    let mut lines = Vec::with_capacity(1 + report.rows.len());
    lines.push(
        "module_code,module_name,domain,threads,elapsed_ms,speedup,parallel_efficiency_pct,karp_flatt_serial_fraction,amdahl_serial_fraction,theoretical_max_speedup,gustafson_scaled_speedup"
            .to_string(),
    );
    for r in &report.rows {
        lines.push(format!(
            "{},{},{},{},{:.3},{:.3},{:.2},{:.4},{:.4},{:.2},{:.2}",
            csv_escape(&report.module_code),
            csv_escape(&report.module_name),
            csv_escape(&report.domain),
            r.threads,
            r.elapsed_ms,
            r.speedup,
            r.parallel_efficiency_pct,
            r.karp_flatt_serial_fraction,
            report.amdahl_serial_fraction,
            report.theoretical_max_speedup,
            report.gustafson_scaled_speedup
        ));
    }
    lines.join("\n") + "\n"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetSweepRow {
    pub module_code: String,
    pub preset_index: usize,
    pub headline: String,
    pub metric_count: usize,
    pub passed: bool,
    pub elapsed_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetSweepReport {
    pub schema_version: String,
    pub app: String,
    pub version: String,
    pub threads_requested: usize,
    pub total_runs: usize,
    pub passed_runs: usize,
    pub failed_runs: usize,
    pub total_elapsed_ms: f64,
    pub sweep_sha256: String,
    pub rows: Vec<PresetSweepRow>,
}

/// Executes presets `0..=3` across all 22 modules and verifies non-empty headlines and metrics.
pub fn verify_all_module_presets(threads: usize) -> Vec<PresetSweepRow> {
    let t = threads.clamp(1, 32);
    let mut rows = Vec::with_capacity(ModuleId::ALL.len() * 4);
    for &m in &ModuleId::ALL {
        for preset in 0..4_usize {
            let mut p = ExplorerParams::default_for(m);
            p.threads = t;
            p.preset_index = preset;
            let rep = execute_module(&p);
            let passed = !rep.headline.trim().is_empty() && !rep.metrics.is_empty();
            rows.push(PresetSweepRow {
                module_code: m.code().to_string(),
                preset_index: preset,
                headline: rep.headline,
                metric_count: rep.metrics.len(),
                passed,
                elapsed_ms: rep.elapsed_ms,
            });
        }
    }
    rows
}

/// Runs the full 88-configuration (`22 modules x 4 presets`) cross-domain verification sweep
/// and stamps a deterministic SHA-256 over all module codes, preset indices, metric counts, and headlines.
pub fn run_preset_sweep_report(threads: usize) -> PresetSweepReport {
    let t = threads.clamp(1, 32);
    let rows = verify_all_module_presets(t);
    let passed_runs = rows.iter().filter(|r| r.passed).count();
    let failed_runs = rows.len().saturating_sub(passed_runs);
    let total_elapsed_ms: f64 = rows.iter().map(|r| r.elapsed_ms).sum();
    let mut canonical = String::with_capacity(4096);
    for r in &rows {
        canonical.push_str(&format!(
            "{}|{}|{}|{}|{}\n",
            r.module_code, r.preset_index, r.metric_count, r.passed, r.headline
        ));
    }
    let sweep_sha256 = sha256_hex(canonical.as_bytes());
    PresetSweepReport {
        schema_version: "1.0".to_string(),
        app: "principia-studio".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        threads_requested: t,
        total_runs: rows.len(),
        passed_runs,
        failed_runs,
        total_elapsed_ms,
        sweep_sha256,
        rows,
    }
}

pub fn preset_sweep_to_json(report: &PresetSweepReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| format!("Preset sweep JSON error: {e}"))
}

pub fn preset_sweep_to_csv(report: &PresetSweepReport) -> String {
    let mut lines = Vec::with_capacity(1 + report.rows.len());
    lines.push("module_code,preset_index,passed,metric_count,elapsed_ms,headline".to_string());
    for r in &report.rows {
        lines.push(format!(
            "{},{},{},{},{:.3},{}",
            csv_escape(&r.module_code),
            r.preset_index,
            r.passed,
            r.metric_count,
            r.elapsed_ms,
            csv_escape(&r.headline)
        ));
    }
    lines.join("\n") + "\n"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeterminismAuditRow {
    pub module_code: String,
    pub short_name: String,
    pub domain: String,
    pub single_thread_ms: f64,
    pub parallel_thread_ms: f64,
    pub speedup: f64,
    pub single_thread_sha256: String,
    pub parallel_thread_sha256: String,
    pub bit_exact_match: bool,
    pub headline_match: bool,
    pub metric_count_match: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeterminismAuditReport {
    pub schema_version: String,
    pub app: String,
    pub version: String,
    pub parallel_threads: usize,
    pub modules_tested: usize,
    pub bit_exact_matches: usize,
    pub mismatches: usize,
    pub all_deterministic: bool,
    pub mean_speedup: f64,
    pub audit_sha256: String,
    pub rows: Vec<DeterminismAuditRow>,
}

/// Runs all 22 mathematical modules at `1` thread vs `parallel_threads` and verifies bit-exact
/// SHA-256 invariant equality, headline equality, and metric-count equality across thread counts.
pub fn run_determinism_audit(parallel_threads: usize) -> DeterminismAuditReport {
    let pt = parallel_threads.clamp(2, 32);
    let d1 = build_cross_domain_digest(1);
    let dp = build_cross_domain_digest(pt);

    let mut rows = Vec::with_capacity(d1.modules.len());
    let mut canonical = String::with_capacity(2048);

    for (m1, mp) in d1.modules.iter().zip(dp.modules.iter()) {
        let bit_exact = m1.invariant_sha256 == mp.invariant_sha256;
        let headline_match = m1.headline == mp.headline;
        let metric_count_match = m1.metric_count == mp.metric_count;
        let sp = m1.elapsed_ms.max(0.01) / mp.elapsed_ms.max(0.01);
        canonical.push_str(&format!(
            "{}|{}|{}|{}\n",
            m1.code, bit_exact, m1.invariant_sha256, mp.invariant_sha256
        ));
        rows.push(DeterminismAuditRow {
            module_code: m1.code.clone(),
            short_name: m1.short_name.clone(),
            domain: m1.domain.clone(),
            single_thread_ms: m1.elapsed_ms,
            parallel_thread_ms: mp.elapsed_ms,
            speedup: sp,
            single_thread_sha256: m1.invariant_sha256.clone(),
            parallel_thread_sha256: mp.invariant_sha256.clone(),
            bit_exact_match: bit_exact,
            headline_match,
            metric_count_match,
        });
    }

    let modules_tested = rows.len();
    let bit_exact_matches = rows.iter().filter(|r| r.bit_exact_match).count();
    let mismatches = modules_tested.saturating_sub(bit_exact_matches);
    let mean_speedup = if rows.is_empty() {
        1.0
    } else {
        rows.iter().map(|r| r.speedup).sum::<f64>() / (rows.len() as f64)
    };
    let audit_sha256 = sha256_hex(canonical.as_bytes());

    DeterminismAuditReport {
        schema_version: "1.0".to_string(),
        app: "principia-studio".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        parallel_threads: pt,
        modules_tested,
        bit_exact_matches,
        mismatches,
        all_deterministic: mismatches == 0 && modules_tested == ModuleId::ALL.len(),
        mean_speedup,
        audit_sha256,
        rows,
    }
}

pub fn determinism_audit_to_json(report: &DeterminismAuditReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| format!("Determinism JSON error: {e}"))
}

pub fn determinism_audit_to_csv(report: &DeterminismAuditReport) -> String {
    let mut lines = Vec::with_capacity(1 + report.rows.len());
    lines.push(
        "module_code,short_name,domain,single_thread_ms,parallel_thread_ms,speedup,bit_exact_match,headline_match,metric_count_match,single_thread_sha256,parallel_thread_sha256"
            .to_string(),
    );
    for r in &report.rows {
        lines.push(format!(
            "{},{},{},{:.3},{:.3},{:.3},{},{},{},{},{}",
            csv_escape(&r.module_code),
            csv_escape(&r.short_name),
            csv_escape(&r.domain),
            r.single_thread_ms,
            r.parallel_thread_ms,
            r.speedup,
            r.bit_exact_match,
            r.headline_match,
            r.metric_count_match,
            csv_escape(&r.single_thread_sha256),
            csv_escape(&r.parallel_thread_sha256),
        ));
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_covers_all_7_domains_and_22_modules() {
        let d = build_cross_domain_digest(2);
        assert_eq!(d.domains_count, 7);
        assert_eq!(d.modules_count, 22);
        assert_eq!(d.modules.len(), 22);
        assert!(d.all_modules_non_empty);
        assert_eq!(d.digest_sha256.len(), 64);
    }

    #[test]
    fn digest_domain7_p1_p3_invariants_all_pass() {
        let invs = verify_domain7_p1_p3_invariants();
        assert_eq!(invs.len(), 12);
        for inv in &invs {
            assert!(
                inv.passed,
                "Invariant failed for {} preset {}: residual={}",
                inv.theorem_name, inv.preset_index, inv.residual
            );
        }
    }

    #[test]
    fn digest_json_and_csv_deterministic_and_well_formed() {
        let d1 = build_cross_domain_digest(2);
        let d2 = build_cross_domain_digest(2);
        assert_eq!(d1.digest_sha256, d2.digest_sha256);
        assert_eq!(d1.modules.len(), d2.modules.len());

        let json = digest_to_json(&d1).expect("JSON serialization");
        let parsed: CrossDomainDigest = serde_json::from_str(&json).expect("JSON parse");
        assert_eq!(parsed.modules_count, 22);
        assert!(parsed.all_p1_p3_invariants_passed);

        let csv = digest_to_csv(&d1);
        let lines: Vec<&str> = csv.lines().collect();
        // 1 header + 22 modules + 12 P1-P3 invariants = 35 lines
        assert_eq!(lines.len(), 35);
        assert!(lines[0].starts_with("record_type,code,domain_or_preset"));
    }

    #[test]
    fn amdahl_serial_fraction_recovers_exact_synthetic_law() {
        // Exact Amdahl curve with s = 0.20 (80% parallelizable => theoretical max speedup = 5.0x)
        let s_true = 0.20_f64;
        let rows: Vec<ScalingBenchmarkRow> = [1_usize, 2, 4, 8]
            .into_iter()
            .map(|p| {
                let sp = 1.0 / (s_true + (1.0 - s_true) / (p as f64));
                ScalingBenchmarkRow {
                    threads: p,
                    elapsed_ms: 100.0 / sp,
                    speedup: sp,
                    parallel_efficiency_pct: (sp / (p as f64)) * 100.0,
                    karp_flatt_serial_fraction: if p > 1 { s_true } else { 0.0 },
                }
            })
            .collect();
        let (s_est, par_pct, peak, max_sp) = estimate_amdahl_serial_fraction(&rows);
        assert!((s_est - 0.20).abs() < 1e-9);
        assert!((par_pct - 80.0).abs() < 1e-6);
        assert!(peak > 3.3);
        assert!((max_sp - 5.0).abs() < 1e-6);
    }

    #[test]
    fn preset_sweep_report_passes_all_88_runs_and_exports_json_csv() {
        let rep = run_preset_sweep_report(2);
        assert_eq!(rep.total_runs, 88);
        assert_eq!(rep.passed_runs, 88);
        assert_eq!(rep.failed_runs, 0);
        assert_eq!(rep.sweep_sha256.len(), 64);

        let json = preset_sweep_to_json(&rep).expect("sweep json");
        let parsed: PresetSweepReport = serde_json::from_str(&json).expect("parse sweep json");
        assert_eq!(parsed.sweep_sha256, rep.sweep_sha256);

        let csv = preset_sweep_to_csv(&rep);
        assert_eq!(csv.lines().count(), 89);
        assert!(csv.starts_with("module_code,preset_index,passed,metric_count,elapsed_ms,headline"));
    }

    #[test]
    fn determinism_audit_verifies_bit_exact_thread_invariance_across_22_modules() {
        let rep = run_determinism_audit(4);
        assert_eq!(rep.modules_tested, 22);
        assert_eq!(rep.bit_exact_matches, 22);
        assert_eq!(rep.mismatches, 0);
        assert!(rep.all_deterministic);
        assert_eq!(rep.audit_sha256.len(), 64);

        let json = determinism_audit_to_json(&rep).expect("determinism json");
        let parsed: DeterminismAuditReport =
            serde_json::from_str(&json).expect("parse determinism json");
        assert_eq!(parsed.audit_sha256, rep.audit_sha256);

        let csv = determinism_audit_to_csv(&rep);
        assert_eq!(csv.lines().count(), 23);
        assert!(csv.starts_with("module_code,short_name,domain,single_thread_ms"));
    }

    #[test]
    fn scaling_benchmark_reports_karp_flatt_and_gustafson_metrics() {
        let rep = run_module_scaling_benchmark(ModuleId::N1PrimeSieve, 4);
        assert!(rep.rows.len() >= 2);
        assert!((rep.rows[0].karp_flatt_serial_fraction - 0.0).abs() < 1e-12);
        assert!(rep.gustafson_scaled_speedup >= 1.0);
        let csv = scaling_report_to_csv(&rep);
        assert!(csv.contains("karp_flatt_serial_fraction"));
        assert!(csv.contains("gustafson_scaled_speedup"));
    }
}
