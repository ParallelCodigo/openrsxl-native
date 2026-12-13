# openrsxl-native

Experimental independent Rust library inspired by openpyxl 3.1.5. **0.1.0-alpha.2 is uncompiled source, not a verified release or full API port.** Uses calamine 0.40 and rust_xlsxwriter 0.105, rather than implementing the whole OOXML engine from scratch. No Python runtime required. No measured speed claims.

```rust
use openrsxl_native::{Workbook, CellValue, Result};
use openrsxl_native::styles::{Format, FormatAlign};
fn main() -> Result<()> {
    let mut wb = Workbook::new();
    let ws = wb.active_mut();
    ws.append(["Name", "Score"])?;
    ws.append([CellValue::from("Isaiah"), CellValue::from(95)])?;
    ws.set_style("A1", Format::new().set_bold().set_align(FormatAlign::Center))?;
    ws.set("D1", "Results")?;
    ws.merge_cells("D1:F1")?;
    wb.save("example.xlsx")?;
    Ok(())
}
```

## Capabilities and limitations

| Component | Alpha 2 implementation | Scope |
|---|---|---|
| Workbook, worksheet, cells | Sparse editable cell model | Basic Rust API, not Python-compatible |
| styles | Format, font, fills, borders, alignment, number formats | Native writer types for new documents |
| merged cells | merge_cells / unmerge_cells | Rejects overlapping ranges or destructive merges |
| chart, drawing | add_chart, add_image | Native writer chart and image types; new files |
| formatting | add_conditional_format | Native rule types, deferred validation on save |
| worksheet.data_validation | add_data_validation | Native rule builder, deferred validation |
| pivot.table | add_pivot | Excel builds pivot cache on open; new files |
| streaming | read_only visitor / WriteOnlyWorkbook append | Cached values, single-sheet writer, shared strings may buffer |
| preservation | patch_cells | Existing scalar cells only; raw-copies unrelated ZIP entries |
| benchmarks | examples/benchmark.rs, benchmarks/openpyxl_bench.py | No results yet |

The worksheet APIs use one-based A1 coordinates. Native chart and validation builder configuration follows rust_xlsxwriter rather than exact openpyxl signatures. Features may fail on `save()` if engine validation rejects their configuration. Structural row/sheet changes with feature references are conservatively rejected. Formula evaluation, imported formatting as an editable object model, comments, macros, and general lossless workbook modification are not implemented. Loaded workbooks are values/formulas only and `save()` refuses imported books. `save_values_only()` is deliberately lossy. All save operations refuse to overwrite existing files.

### Preservation-oriented edits

```rust,no_run
use openrsxl_native::preservation::{patch_cells, CellEdit};
patch_cells("input.xlsx", "output.xlsx", &[CellEdit::new("Sheet", "A1", 42)]).unwrap();
```

This separate API replaces only existing explicit scalar-cell elements in ordinary XLSX worksheet XML and raw-copies unrelated ZIP members. It keeps existing style IDs and unrelated drawing/formatting/validation parts. It does not guarantee full document semantics: cached formulas, shared string usage counts, pivot caches and external references are not updated. Open in Excel and recalculate/refresh as appropriate. Complex formula targets, sheets with shared/array formula definitions, signed/macro packages, unusual paths and rich inline text are rejected. Do not use on untrusted or extremely large files; archive-wide resource hardening and broad Excel interoperability testing remain incomplete.

### Streaming and benchmarking

```rust,no_run
use openrsxl_native::streaming::{WriteOnlyWorkbook, read_only};
let mut w = WriteOnlyWorkbook::new("Sheet").unwrap();
w.append([1, 2, 3]).unwrap();
w.save("stream.xlsx").unwrap();
read_only("stream.xlsx", "Sheet", |row, col, value| {
    println!("{row}:{col} {value:?}"); Ok(())
}).unwrap();
```

Build the release benchmark once, use unique output files and run each workload repeatedly on the same machine. Linux `/usr/bin/time -v` reports peak RSS. Record median wall time, RSS, file size, row count and software versions. For example:

```sh
cargo build --release --example benchmark
/usr/bin/time -v target/release/examples/benchmark stream rust.xlsx 100000
/usr/bin/time -v python benchmarks/openpyxl_bench.py stream python.xlsx 100000
```

Test and package before release: `cargo test --all-targets`, `cargo package`, `cargo publish --dry-run`. The provided CI covers Linux, macOS and Windows. A manual GitHub Actions publication workflow runs tests and packaging before publication and requires a repository secret named `CARGO_REGISTRY_TOKEN` (set in GitHub, never commit it). The authoring environment lacks Cargo and network access; tests and benchmarks were not run. No public repository or registry release was confirmed.

MIT-licensed independent implementation inspired by [openpyxl](https://openpyxl.pages.heptapod.net/openpyxl/). Uses [calamine](https://github.com/tafia/calamine) and [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) for I/O; no upstream openpyxl source files are bundled.
