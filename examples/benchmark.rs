use openrsxl_native::streaming::{read_only, WriteOnlyWorkbook};
use openrsxl_native::{Result, Workbook};
use std::{env, time::Instant};
fn main() -> Result<()> {
    let a: Vec<_> = env::args().collect();
    let mode = a.get(1).map(String::as_str).unwrap_or("write");
    let path = a.get(2).map(String::as_str).unwrap_or("bench.xlsx");
    let rows: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(100_000);
    let t = Instant::now();
    match mode {
        "write" => {
            let mut w = Workbook::new();
            for r in 0..rows {
                w.active_mut().append((0..10).map(|c| r * 10 + c))?;
            }
            w.save(path)?;
        }
        "stream" => {
            let mut w = WriteOnlyWorkbook::new("Sheet")?;
            for r in 0..rows {
                w.append((0..10).map(|c| r * 10 + c))?;
            }
            w.save(path)?;
        }
        "read" => {
            let mut count = 0;
            read_only(path, "Sheet", |_, _, _| {
                count += 1;
                Ok(())
            })?;
            println!("cells={count}");
        }
        _ => {
            return Err(openrsxl_native::Error::Unsupported(
                "mode: write, stream, read".into(),
            ))
        }
    }
    println!("seconds={:.6}", t.elapsed().as_secs_f64());
    Ok(())
}
