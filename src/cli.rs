#![forbid(unsafe_code)]

//! Headless Multithreaded CLI (`clap` v4.5) supporting `list`, `run`, `bench`, `digest`, `--skip-hub`, and SVG/OBJ/JSON/CSV Exports.

use crate::digest::{
    build_cross_domain_digest, complexity_audit_to_csv, complexity_audit_to_json,
    convergence_audit_to_csv, convergence_audit_to_json, determinism_audit_to_csv,
    determinism_audit_to_json, digest_to_csv, digest_to_json, preset_sweep_to_csv,
    preset_sweep_to_json, run_complexity_audit, run_convergence_audit, run_determinism_audit,
    run_module_scaling_benchmark, run_preset_sweep_report, run_theorem_invariants_audit,
    scaling_report_to_csv, scaling_report_to_json, theorem_invariants_to_csv,
    theorem_invariants_to_json,
};
use crate::render3d::{export_report_svg, export_scene3d_obj};
use crate::{execute_module, DomainCategory, ExplorerParams, ModuleId};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "principia-studio",
    version = "1.2.0",
    about = "Multithreaded Safe-Rust Computational Mathematics Explorer (Menu-Driven 2D/3D egui Workstation + Headless CLI)"
)]
pub struct RootCli {
    #[command(subcommand)]
    pub command: Option<TopCommand>,

    /// Worker thread count when launching the GUI directly (`default = hardware concurrency`)
    #[arg(long)]
    pub threads: Option<usize>,

    /// Bypass the interactive 7-Domain Launcher Hub and open the 2D/3D canvas directly
    #[arg(long, default_value_t = false)]
    pub skip_hub: bool,
}

#[derive(Subcommand, Debug)]
pub enum TopCommand {
    /// Launch the interactive 2D/3D egui desktop workstation
    Gui {
        /// Initial module code (`n1`..`p3`)
        #[arg(short, long, default_value = "n1")]
        module: String,
        /// Rayon worker threads
        #[arg(short, long)]
        threads: Option<usize>,
        /// Bypass the Startup Domain Launcher Hub and open the active module directly
        #[arg(long, default_value_t = false)]
        skip_hub: bool,
    },
    /// Execute headless CLI commands (`list`, `run`, `bench`)
    Cli {
        #[command(subcommand)]
        action: CliAction,
    },
}

#[derive(Subcommand, Debug)]
pub enum CliAction {
    /// List all 7 mathematical domains and 22 computational modules
    List,
    /// Run a specific mathematical module and optionally export SVG, Wavefront OBJ, or JSON
    Run {
        /// Module code (`n1`..`n4`, `f1`..`f3`, `s1`..`s3`, `d1`..`d3`, `c1`..`c3`, `g1`..`g3`, `p1`..`p3`)
        #[arg(short, long, default_value = "n1")]
        module: String,
        /// Worker threads (`1..128`)
        #[arg(short, long)]
        threads: Option<usize>,
        /// Preset index (`0..3`)
        #[arg(long, default_value_t = 0)]
        preset: usize,
        /// Primary problem scale parameter `N`
        #[arg(short, long)]
        n: Option<u64>,
        /// Secondary span / step count / grid resolution
        #[arg(long)]
        span: Option<u64>,
        /// Continuous parameter (`dt`, filtration `epsilon`, tube radius, etc.)
        #[arg(long)]
        param: Option<f64>,
        /// Algebraic / logical expression string (for `f1`, `s1`, `s2`, `s3`)
        #[arg(long)]
        expr: Option<String>,
        /// Export rendered 2D/3D visualization to standalone SVG file
        #[arg(long)]
        export_svg: Option<PathBuf>,
        /// Export 3D mesh/ribbon geometry to Wavefront `.obj` file
        #[arg(long)]
        export_obj: Option<PathBuf>,
        /// Export full structured `ComputationReport` JSON
        #[arg(long)]
        export_json: Option<PathBuf>,
    },
    /// Benchmark multithreaded scaling from `1` thread up to `max_threads`
    Bench {
        /// Module code to benchmark (`n1`, `n4`, `d1`, `d2`, `g2`, etc.)
        #[arg(short, long, default_value = "n4")]
        module: String,
        /// Maximum thread count to test
        #[arg(long, default_value_t = 8)]
        max_threads: usize,
        /// Optional JSON output path for scaling benchmark telemetry
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Optional RFC 4180 CSV output path for scaling benchmark telemetry
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
    /// Generate reproducible cross-domain verification & benchmark digest (JSON / CSV)
    Digest {
        /// Worker threads (`1..128`)
        #[arg(short, long)]
        threads: Option<usize>,
        /// Export full cross-domain JSON digest
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Export RFC 4180 CSV digest across 22 modules and 12 P1-P3 proof invariants
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
    /// Run full 88-configuration (22 modules x 4 presets) verification sweep with SHA-256 provenance
    Sweep {
        /// Worker threads (`1..32`)
        #[arg(short, long)]
        threads: Option<usize>,
        /// Export full 88-run preset sweep JSON
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Export RFC 4180 CSV across all 88 module-preset configurations
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
    /// Verify bit-exact multithreaded determinism (1 thread vs N threads) across all 22 modules
    Determinism {
        /// Parallel worker thread count (`2..32`, default `4`)
        #[arg(short, long, default_value_t = 4)]
        threads: usize,
        /// Export full determinism audit JSON
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Export RFC 4180 determinism audit CSV
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
    /// Run 6-series Cross-Domain Mathematical Convergence & Order-of-Accuracy Audit (JSON / CSV)
    Convergence {
        /// Worker threads (`1..32`, default `4`)
        #[arg(short, long, default_value_t = 4)]
        threads: usize,
        /// Export full convergence audit JSON
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Export RFC 4180 convergence audit CSV
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
    /// Run 10-theorem Cross-Domain Mathematical Invariant & Soundness Audit across all 7 domains (JSON / CSV)
    Invariants {
        /// Worker threads (`1..32`, default `4`)
        #[arg(short, long, default_value_t = 4)]
        threads: usize,
        /// Export full theorem-invariants audit JSON
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Export RFC 4180 theorem-invariants audit CSV
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
    /// Run 7-Domain Algorithmic Complexity & Empirical Big-O Scaling Law Profiler (JSON / CSV)
    Complexity {
        /// Worker threads (`1..32`, default `4`)
        #[arg(short, long, default_value_t = 4)]
        threads: usize,
        /// Export full complexity profiler JSON
        #[arg(long)]
        export_json: Option<PathBuf>,
        /// Export RFC 4180 complexity profiler CSV
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
}

pub fn run_cli_action(action: CliAction) -> Result<(), String> {
    match action {
        CliAction::List => {
            println!("Principia Studio v1.2.0 — 22 Multithreaded Mathematical Modules:");
            for cat in DomainCategory::ALL {
                println!("\n  {}", cat.title());
                for m in ModuleId::ALL.iter().copied().filter(|m| m.category() == cat) {
                    let dim = if m.is_3d_primary() { "3D" } else { "2D" };
                    println!(
                        "    [{:>2}] {:<32} ({dim}) — {}",
                        m.code(),
                        m.short_name(),
                        m.subtitle()
                    );
                }
            }
            Ok(())
        }
        CliAction::Run {
            module,
            threads,
            preset,
            n,
            span,
            param,
            expr,
            export_svg,
            export_obj,
            export_json,
        } => {
            let mod_id = ModuleId::from_code(&module).ok_or_else(|| {
                format!(
                    "Unknown module code '{module}'. Run `cli list` to inspect valid codes (`n1`..`p3`)."
                )
            })?;
            let mut params = ExplorerParams::default_for(mod_id);
            if let Some(t) = threads {
                params.threads = t.clamp(1, 128);
            }
            params.preset_index = preset;
            if let Some(nv) = n {
                params.primary_n = nv;
            }
            if let Some(sv) = span {
                params.span = sv;
            }
            if let Some(pv) = param {
                params.secondary_param = pv;
            }
            if let Some(ev) = expr {
                params.expression_input = ev;
            }

            let report = execute_module(&params);
            println!("================================================================================");
            println!("Module   : {}", report.module);
            println!(
                "Threads  : {} Rayon workers | Elapsed: {:.2} ms",
                report.threads_used, report.elapsed_ms
            );
            println!("Headline : {}", report.headline);
            println!("--------------------------------------------------------------------------------");
            for m in &report.metrics {
                println!("  * {:<22} : {:<28} ({})", m.label, m.value, m.detail);
            }
            for line in &report.log_lines {
                println!("  > {line}");
            }

            if let Some(svg_path) = export_svg {
                let svg = export_report_svg(&report, 1280, 800);
                fs::write(&svg_path, svg)
                    .map_err(|e| format!("Failed writing SVG to {:?}: {e}", svg_path))?;
                println!("  [Saved SVG] {:?}", svg_path);
            }
            if let Some(obj_path) = export_obj {
                let obj = export_scene3d_obj(&report.scene_3d);
                fs::write(&obj_path, obj)
                    .map_err(|e| format!("Failed writing OBJ to {:?}: {e}", obj_path))?;
                println!("  [Saved OBJ] {:?}", obj_path);
            }
            if let Some(json_path) = export_json {
                let json = serde_json::to_string_pretty(&report)
                    .map_err(|e| format!("JSON serialization error: {e}"))?;
                fs::write(&json_path, json)
                    .map_err(|e| format!("Failed writing JSON to {:?}: {e}", json_path))?;
                println!("  [Saved JSON] {:?}", json_path);
            }
            Ok(())
        }
        CliAction::Bench {
            module,
            max_threads,
            export_json,
            export_csv,
        } => {
            let mod_id = ModuleId::from_code(&module)
                .ok_or_else(|| format!("Unknown module code '{module}'."))?;
            let report = run_module_scaling_benchmark(mod_id, max_threads);
            println!(
                "Benchmarking Multithreaded Scaling for {} (1..={} threads):",
                mod_id, report.max_threads
            );
            for r in &report.rows {
                println!(
                    "  threads = {:>2} -> {:>8.2} ms  (speedup = {:.2}x | efficiency = {:>5.1}% | Karp-Flatt e = {:.4})",
                    r.threads, r.elapsed_ms, r.speedup, r.parallel_efficiency_pct, r.karp_flatt_serial_fraction
                );
            }
            println!(
                "  Amdahl Fit -> serial s = {:.4} ({:.1}% parallelizable) | peak = {:.2}x | theoretical max = {:.2}x | Gustafson S_G({}) = {:.2}x",
                report.amdahl_serial_fraction,
                report.parallelizable_fraction_pct,
                report.peak_observed_speedup,
                report.theoretical_max_speedup,
                report.max_threads,
                report.gustafson_scaled_speedup
            );
            if let Some(json_path) = export_json {
                let json = scaling_report_to_json(&report)?;
                fs::write(&json_path, json)
                    .map_err(|e| format!("Failed writing scaling JSON to {:?}: {e}", json_path))?;
                println!("  [Saved Scaling JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = scaling_report_to_csv(&report);
                fs::write(&csv_path, csv)
                    .map_err(|e| format!("Failed writing scaling CSV to {:?}: {e}", csv_path))?;
                println!("  [Saved Scaling CSV] {:?}", csv_path);
            }
            Ok(())
        }
        CliAction::Digest {
            threads,
            export_json,
            export_csv,
        } => {
            let t = threads.unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4)
            });
            let digest = build_cross_domain_digest(t);
            println!("================================================================================");
            println!(
                "Principia Studio v{} Cross-Domain Verification Digest ({} Domains / {} Modules)",
                digest.version, digest.domains_count, digest.modules_count
            );
            println!(
                "Threads: {} | Total Elapsed: {:.2} ms | P1-P3 Invariants: {} ({}/{}) | SHA-256: {}",
                digest.threads_requested,
                digest.total_elapsed_ms,
                if digest.all_p1_p3_invariants_passed {
                    "PASS"
                } else {
                    "FAIL"
                },
                digest.p1_p3_invariants.iter().filter(|i| i.passed).count(),
                digest.p1_p3_invariants.len(),
                digest.digest_sha256
            );
            println!("--------------------------------------------------------------------------------");
            for m in &digest.modules {
                println!(
                    "  [{:>2}] {:<32} {:>7.2} ms | {}",
                    m.code, m.short_name, m.elapsed_ms, m.headline
                );
            }
            if let Some(json_path) = export_json {
                let json = digest_to_json(&digest)?;
                fs::write(&json_path, json)
                    .map_err(|e| format!("Failed writing digest JSON to {:?}: {e}", json_path))?;
                println!("  [Saved Digest JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = digest_to_csv(&digest);
                fs::write(&csv_path, csv)
                    .map_err(|e| format!("Failed writing digest CSV to {:?}: {e}", csv_path))?;
                println!("  [Saved Digest CSV] {:?}", csv_path);
            }
            Ok(())
        }
        CliAction::Sweep {
            threads,
            export_json,
            export_csv,
        } => {
            let t = threads.unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4)
            });
            let report = run_preset_sweep_report(t);
            println!(
                "Principia Studio v{} 88-Preset Verification Sweep: {}/{} PASSED ({} failed) | Total {:.2} ms | SHA-256: {}",
                report.version,
                report.passed_runs,
                report.total_runs,
                report.failed_runs,
                report.total_elapsed_ms,
                report.sweep_sha256
            );
            if let Some(json_path) = export_json {
                let json = preset_sweep_to_json(&report)?;
                fs::write(&json_path, json)
                    .map_err(|e| format!("Failed writing sweep JSON to {:?}: {e}", json_path))?;
                println!("  [Saved Sweep JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = preset_sweep_to_csv(&report);
                fs::write(&csv_path, csv)
                    .map_err(|e| format!("Failed writing sweep CSV to {:?}: {e}", csv_path))?;
                println!("  [Saved Sweep CSV] {:?}", csv_path);
            }
            Ok(())
        }
        CliAction::Determinism {
            threads,
            export_json,
            export_csv,
        } => {
            let report = run_determinism_audit(threads);
            println!(
                "Principia Studio v{} Multithreaded Determinism Audit (1T vs {}T): {}/{} BIT-EXACT ({} mismatches) | Mean Speedup {:.2}x | SHA-256: {}",
                report.version,
                report.parallel_threads,
                report.bit_exact_matches,
                report.modules_tested,
                report.mismatches,
                report.mean_speedup,
                report.audit_sha256
            );
            if let Some(json_path) = export_json {
                let json = determinism_audit_to_json(&report)?;
                fs::write(&json_path, json).map_err(|e| {
                    format!("Failed writing determinism JSON to {:?}: {e}", json_path)
                })?;
                println!("  [Saved Determinism JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = determinism_audit_to_csv(&report);
                fs::write(&csv_path, csv).map_err(|e| {
                    format!("Failed writing determinism CSV to {:?}: {e}", csv_path)
                })?;
                println!("  [Saved Determinism CSV] {:?}", csv_path);
            }
            if !report.all_deterministic {
                return Err(format!(
                    "Determinism audit detected {} thread-variance mismatches!",
                    report.mismatches
                ));
            }
            Ok(())
        }
        CliAction::Convergence {
            threads,
            export_json,
            export_csv,
        } => {
            let report = run_convergence_audit(threads);
            println!(
                "Principia Studio v{} Cross-Domain Convergence Audit: {}/{} PASSED | SHA-256: {}",
                report.version, report.series_passed, report.series_tested, report.audit_sha256
            );
            for r in &report.rows {
                println!(
                    "  [{}] {:<14} | {:<18} | theory={} | emp={:.4} | err {:.2e} -> {:.2e}",
                    if r.passed { "PASS" } else { "FAIL" },
                    r.benchmark_id,
                    r.domain,
                    r.theoretical_order,
                    r.empirical_order,
                    r.initial_error,
                    r.final_error
                );
            }
            if let Some(json_path) = export_json {
                let json = convergence_audit_to_json(&report)?;
                fs::write(&json_path, json).map_err(|e| {
                    format!("Failed writing convergence JSON to {:?}: {e}", json_path)
                })?;
                println!("  [Saved Convergence JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = convergence_audit_to_csv(&report);
                fs::write(&csv_path, csv).map_err(|e| {
                    format!("Failed writing convergence CSV to {:?}: {e}", csv_path)
                })?;
                println!("  [Saved Convergence CSV] {:?}", csv_path);
            }
            if !report.all_passed {
                return Err("Convergence audit detected one or more failed accuracy laws!".into());
            }
            Ok(())
        }
        CliAction::Invariants {
            threads,
            export_json,
            export_csv,
        } => {
            let report = run_theorem_invariants_audit(threads);
            println!(
                "Principia Studio v{} Cross-Domain Theorem & Invariant Audit: {}/{} PASSED (max residual {:.2e}) | SHA-256: {}",
                report.version,
                report.theorems_passed,
                report.theorems_tested,
                report.max_residual,
                report.audit_sha256
            );
            for r in &report.rows {
                println!(
                    "  [{}] {:<16} | {:<20} | res={:.2e} | {}",
                    if r.passed { "PASS" } else { "FAIL" },
                    r.invariant_id,
                    r.domain,
                    r.residual,
                    r.detail
                );
            }
            if let Some(json_path) = export_json {
                let json = theorem_invariants_to_json(&report)?;
                fs::write(&json_path, json).map_err(|e| {
                    format!("Failed writing invariants JSON to {:?}: {e}", json_path)
                })?;
                println!("  [Saved Invariants JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = theorem_invariants_to_csv(&report);
                fs::write(&csv_path, csv).map_err(|e| {
                    format!("Failed writing invariants CSV to {:?}: {e}", csv_path)
                })?;
                println!("  [Saved Invariants CSV] {:?}", csv_path);
            }
            if !report.all_passed {
                return Err(
                    "Theorem invariants audit detected one or more failed mathematical invariants!"
                        .into(),
                );
            }
            Ok(())
        }
        CliAction::Complexity {
            threads,
            export_json,
            export_csv,
        } => {
            let report = run_complexity_audit(threads);
            println!(
                "Principia Studio v{} 7-Domain Algorithmic Complexity & Big-O Profiler: {}/{} PASSED ({:.2} ms) | SHA-256: {}",
                report.version,
                report.series_passed,
                report.series_tested,
                report.total_elapsed_ms,
                report.audit_sha256
            );
            for r in &report.rows {
                println!(
                    "  [{}] {:<16} | {:<19} | {:<18} | work_a={:>6.3} (R2={:.4}) | time_a={:>5.2} | {}",
                    if r.passed { "PASS" } else { "FAIL" },
                    r.series_id,
                    r.domain,
                    r.theoretical_class,
                    r.empirical_work_alpha,
                    r.empirical_work_r2,
                    r.empirical_time_alpha,
                    r.detail
                );
            }
            if let Some(json_path) = export_json {
                let json = complexity_audit_to_json(&report)?;
                fs::write(&json_path, json).map_err(|e| {
                    format!("Failed writing complexity JSON to {:?}: {e}", json_path)
                })?;
                println!("  [Saved Complexity JSON] {:?}", json_path);
            }
            if let Some(csv_path) = export_csv {
                let csv = complexity_audit_to_csv(&report);
                fs::write(&csv_path, csv).map_err(|e| {
                    format!("Failed writing complexity CSV to {:?}: {e}", csv_path)
                })?;
                println!("  [Saved Complexity CSV] {:?}", csv_path);
            }
            if !report.all_passed {
                return Err(
                    "Complexity profiler detected one or more failed scaling laws!".into(),
                );
            }
            Ok(())
        }
    }
}
