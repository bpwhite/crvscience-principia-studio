# Principia Studio (`principia-studio` v1.2.0)

Native safe-Rust (`#![forbid(unsafe_code)]`) multithreaded computational mathematics workstation with a full **Desktop GUI Menu System** (`File`, `Domains`, `View`, `Compute`, `Help`), interactive **7-Domain Launcher Hub** (`H`, bypassable via `--skip-hub`), **`Ctrl+K` Fuzzy Command Palette**, **`B` Multithreaded Scaling Benchmark Modal**, **`Z` Zen Full-Canvas Mode**, 2D/3D `eframe` (`egui 0.31`) rendering, headless `clap` (`4.5`) CLI, SVG / Wavefront `.obj` / JSON exporters, and bundled SQLite WAL 4-slot workset persistence (`F5` / `F9` + SHA-256 `.pworkset.json` envelopes).

- **Website**: [CRV Science Network](https://crvscience.com) · [CRV Science Public Apps](https://crvscience.com/apps)
- **User Guide**: [docs/USER_GUIDE.md](docs/USER_GUIDE.md)
- **Scientific Methods**: [docs/SCIENTIFIC_METHODS.md](docs/SCIENTIFIC_METHODS.md)
- **Validation Telemetry**: [validation/principia_studio_validation_summary.json](validation/principia_studio_validation_summary.json)
- **License**: GNU General Public License v3.0 or later (`GPL-3.0-or-later`, see [LICENSE](LICENSE))

![Principia Studio Workbench](validation/headless_screenshot.png)

---

## Quick Start

```bash
# 1. Run full unit, integration, and headless algorithm verification suites across all 7 domains / 22 modules
cargo test --release

# 2. Launch GUI into the 7-Domain Launcher Hub (or pass --skip-hub to open canvas directly)
cargo run --release
cargo run --release -- --skip-hub
cargo run --release -- gui --module g3 --threads 8 --skip-hub

# 3. Inspect all 22 CLI module codes and 2D/3D visualization modes
cargo run --release -- cli list

# 4. Run headless multithreaded modules and export 2D/3D visualizations
cargo run --release -- cli run --module n1 --threads 8 --n 1000000000000 --span 200000 --export-svg n1_ulam.svg
cargo run --release -- cli run --module g3 --threads 8 --preset 0 --export-obj trefoil_3_1.obj
cargo run --release -- cli run --module p1 --preset 0 --export-svg p1_pythagorean.svg
cargo run --release -- cli run --module p2 --preset 2 --export-obj p2_dandelin.obj
cargo run --release -- cli run --module p3 --preset 0 --export-obj p3_cavalieri.obj

# 5. Benchmark thread-pool scaling from 1..N cores (with optional JSON/CSV export)
cargo run --release -- cli bench --module n4 --max-threads 16 --export-csv n4_scaling.csv --export-json n4_scaling.json

# 6. Export reproducible 7-domain / 22-module digest, 88-preset sweep, 1T vs NT bit-exact determinism audit, 6-series mathematical convergence audit, 10-theorem cross-domain invariants audit, or 7-domain algorithmic complexity & Big-O scaling audit (JSON/CSV)
cargo run --release -- cli digest --threads 8 --export-json principia_digest.json --export-csv principia_digest.csv
cargo run --release -- cli sweep --threads 8 --export-json principia_sweep_88.json --export-csv principia_sweep_88.csv
cargo run --release -- cli determinism --threads 4 --export-json principia_determinism.json --export-csv principia_determinism.csv
cargo run --release -- cli convergence --threads 4 --export-json principia_convergence.json --export-csv principia_convergence.csv
cargo run --release -- cli invariants --threads 4 --export-json principia_invariants.json --export-csv principia_invariants.csv
cargo run --release -- cli complexity --threads 4 --export-json principia_complexity.json --export-csv principia_complexity.csv
```

---

## GUI Menu System & Hotkeys (`v1.2.0`)

- **Persistent Top Menu Bar**:
  - `File`: Toggle Domain Launcher Hub (`H`), Reset Module Defaults, Save/Load SQLite Workset Slots `1..4` (`F5`/`F9`), Export `.SVG` / `.OBJ` / `.JSON` / `.pworkset.json`, Quit.
  - `Domains`: Cascading submenus across all 7 mathematical domains and 22 modules (`[2D]` / `[3D]`).
  - `View`: Switch `3D Viewport` (`3`) / `2D Plot` (`2`), `Zen Full-Canvas Mode` (`Z`), show/hide Left Navigator & Right Inspector docks, `Calm Auto-Orbit` (`O`), `Reset 3D Camera` (`R`).
  - `Compute`: Re-Run Parallel Compute (`Space`), `Ctrl+K` Fuzzy Command Palette (`Up`/`Down`/`Enter` keyboard navigation across all 22 modules, modal audits & JSON/CSV exports), Worker Thread Pool presets (`1..32`), `Multithreaded Scaling Benchmark` (`B`, with `Parallel Efficiency %` + CSV/JSON exports), `Cross-Domain Theorem & Invariant Audit` (`I`, 10-theorem soundness table + CSV/JSON exports), `7-Domain Algorithmic Complexity Profiler` (`C`, empirical Big-O log-log power-law regression table + CSV/JSON exports).
  - `Help`: `F1` Keyboard Shortcuts & CLI Quick Reference modal, Copy CLI Command, About Principia Studio `v1.2.0`.

---

## Interactive Controls & CLI Subcommands

| Shortcut | Action |
|---|---|
| `Ctrl+K` / `Cmd+K` | Fuzzy Command Palette across all 22 modules |
| `H` | Toggle 7-Domain Launcher Hub |
| `Z` | Toggle Zen Full-Canvas Mode |
| `2` / `3` | Switch between 2D Scientific Plot & 3D Viewport |
| `O` / `R` | Toggle Calm Auto-Orbit / Reset 3D Camera |
| `Space` | Re-run parallel Rayon compute |
| `B` | Run 1..N thread scaling benchmark modal |
| `I` | Run 10-theorem Cross-Domain Invariant & Soundness Audit modal |
| `C` | Run 7-domain Algorithmic Complexity & Big-O Scaling Profiler modal |
| `F5` / `F9` | Quick-Save / Quick-Load SQLite WAL Workset Slot 1 |
| `F1` / `Esc` | Open Shortcuts Guide / Close active modal |

| CLI Command | Description |
|---|---|
| `cli list` | List all 7 domains and 22 modules (`n1`..`p3`) with 2D/3D mode indicators |
| `cli run --module <code>` | Execute module with `--threads`, `--preset`, `--n`, `--span`, `--param`, `--expr`, and `--export-svg`/`--export-obj`/`--export-json` |
| `cli bench --module <code>` | Measure wall-clock speedup, parallel efficiency (%), per-thread Karp-Flatt serial fraction `e(p)`, Amdahl's Law serial fraction `s` / theoretical max speedup, and Gustafson's Law scaled speedup `S_G(p)` from `1` up to `--max-threads` Rayon workers (`--export-json`, `--export-csv`) |
| `cli digest` | Emit reproducible SHA-256 cross-domain verification & benchmark digest (`--threads`, `--export-json`, `--export-csv`) across all 22 modules and 12 Domain 7 `P1`–`P3` geometric proof invariants |
| `cli sweep` | Run full 88-configuration (`22 modules × 4 presets`) verification sweep with deterministic SHA-256 provenance and JSON/CSV export (`--threads`, `--export-json`, `--export-csv`) |
| `cli determinism` | Verify bit-exact multithreaded determinism (`1` thread vs `--threads`) across all 22 modules with SHA-256 provenance and JSON/CSV export (`--threads`, `--export-json`, `--export-csv`) |
| `cli convergence` | Run 6-series Cross-Domain Mathematical Convergence & Order-of-Accuracy Audit (Archimedes `O(n^-2)` `pi`, Geometric Series contraction, PNT `pi(x)` vs `Li(x)`, Chudnovsky `pi` digit rate, Krylov CG exact termination, Delaunay scaling) with SHA-256 provenance & JSON/CSV export |
| `cli invariants` | Run 10-theorem Cross-Domain Mathematical Invariant & Soundness Audit across all 7 domains (Carmichael pseudoprime rejection, prime factorization & BSGS DLP, Gentzen LK soundness/completeness, Ramsey `R(3,3)=6` SAT/UNSAT, symbolic FTC round-trip, Jacobi SVD orthogonality/reconstruction, TSP BnB & Primal Simplex optimality, OEIS `A000105`/`A000315`/`A000088` counts, Kauffman/Jones chirality & amphichirality, and all 12 Domain 7 `P1`–`P3` proof invariants) with SHA-256 provenance & JSON/CSV export |
| `cli complexity` | Run 7-Domain Algorithmic Complexity & Empirical Big-O Scaling Law Profiler (`N1` Segmented Sieve `O(N log log N)`, `F2` Ramsey CDCL `O(n^3)` clauses, `S1` Symbolic AST differentiation `O(d)`, `D3` Jacobi SVD `O(n^3)`, `C1` Exact TSP BnB vs 2-Opt SA, `G1` Bowyer-Watson Delaunay/Voronoi `O(n)`, and `P2` Archimedes polygon exhaustion `O(n^-2)`) with OLS log-log power-law exponents (`alpha`, `R^2`), deterministic SHA-256 provenance & JSON/CSV export (verified by `36/36` `--release` tests) |
| `gui [--module <code>] [--skip-hub]` | Open desktop workstation directly or inside the 7-Domain Hub |

---

## 7 Domains & 22 Computational Modules

| Domain | Modules | Core Capabilities |
|---|---|---|
| **1. Computational Number Theory** (`src/number_theory.rs`) | `N1`–`N4` | 32 KiB segmented Eratosthenes & Atkin sieves up to `10^12`, Miller-Rabin, Baillie-PSW, AKS witnesses, Brent-Pollard rho, Quadratic Sieve GF(2), BSGS DLP, Collatz/Goldbach/Lucas-Lehmer/Carmichael scans |
| **2. Formal Verification & ATP** (`src/formal_verification.rs`) | `F1`–`F3` | Gentzen LK propositional sequent prover, multithreaded portfolio CDCL SAT solver (`K_5` SAT / `K_6` UNSAT Ramsey & Pythagorean triples), polynomial continued fraction hunter |
| **3. Symbolic Computation & CAS** (`src/symbolic_algebra.rs`) | `S1`–`S3` | Exact AST calculus & Liouvillian/Hermite symbolic integration, `Q[x,y,z]` Buchberger Gröbner bases (`Lex`/`GrLex`/`GRevLex`), bounded equality saturation |
| **4. Numerical Analysis & PDEs** (`src/numerical_pde.rs`) | `D1`–`D3` | Parallel 2D vorticity-streamfunction FDM, P1 FEM Poisson, RK45 Lorenz ensembles, Karatsuba + NTT `BigInt` & binary-splitting Chudnovsky `pi`, CSR Conjugate Gradient & one-sided Jacobi SVD |
| **5. Combinatorics, Graphs & Opt** (`src/combinatorics_opt.rs`) | `C1`–`C3` | Exact Branch-and-Bound vs. 2-Opt Island Annealing TSP, FFD bin packing, Primal Simplex, log-barrier central path, MILP, OEIS polyomino/Latin-square/non-isomorphic graph enumeration |
| **6. Computational Geometry & Topology** (`src/geometry_topology.rs`) | `G1`–`G3` | Bowyer-Watson 2D Delaunay/Voronoi, 3D Convex Hull (`V - E + F = 2`), Vietoris-Rips `Z_2` persistent homology (`beta_0, beta_1, beta_2`), parallel Kauffman bracket Jones polynomial `V_K(t)` & 3D knot meshes |
| **7. Geometric Proofs & Visualizations** (`src/geometric_proofs.rs`) | `P1`–`P3` | Visual geometric proofs (12 presets): Bhāskara Pythagorean dissection, Euclid I.47 windmill shear, geometric series tiling, Nicomachus cubes, Archimedes `pi` exhaustion, Thales & Ptolemy cyclic identities, 3D Dandelin spheres, Poincaré disk Gauss-Bonnet defect, Archimedes `1:2:3` Cavalieri slice proof, Platonic Euler/Descartes `4pi` defect, Viviani 2D/3D simplex, and Pappus torus |

---

## Citation & CRV Science Apps Hub

- **CRV Science Apps Hub**: <https://crvscience.com/apps>
- **Companion Preprint (`APP-PREPRINT-25`)**: *Principia Studio: Multithreaded Safe-Rust Computational Mathematics Explorer Across Seven Domains and Twenty-Two Algorithmic Modules* — <https://crvscience.com/apps/preprints/principia-studio-computational-math>
- **Concept DOI**: [10.5281/zenodo.24460709](https://doi.org/10.5281/zenodo.24460709) · **Version `v1.2.0` DOI**: [10.5281/zenodo.24464041](https://doi.org/10.5281/zenodo.24464041)
- **Repository**: <https://github.com/bpwhite/crvscience-principia-studio>
- **Citation Metadata**: [CITATION.cff](CITATION.cff)

```bibtex
@article{white2026principiastudio,
  author  = {White, Bryan P.},
  title   = {Principia Studio: Multithreaded Safe-Rust Computational Mathematics Explorer Across Seven Domains and Twenty-Two Algorithmic Modules},
  journal = {CRV Science Apps Preprints},
  year    = {2026},
  doi     = {10.5281/zenodo.24464041},
  url     = {https://crvscience.com/apps/preprints/principia-studio-computational-math},
  note    = {Preprint ID: APP-PREPRINT-25; Concept DOI: 10.5281/zenodo.24460709; Software version 1.2.0}
}
```
