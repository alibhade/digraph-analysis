//! Command-line program: reads a digraph file, reports its cycles, breaks them, and
//! prints a parallel refresh schedule for every node.
//!
//!     cargo run --release -- graph1_simple_50.txt
//!     cargo run --release -- graph2_complex_300.txt [--max-cycles N] [--summary-only]

use digraph_analysis::parse::read_graph_file;
use digraph_analysis::report::{analyze_and_report, ReportOptions};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "\
usage: digraph_analysis <graph-file> [--max-cycles N] [--summary-only]

  <graph-file>      text file: first line 'N M', then M lines 'u v' (edge u -> v)
  --max-cycles N    stop listing after N simple cycles (default 1000000, 0 = no limit)
  --summary-only    print the schedule summary instead of one schedule per node";

fn parse_args(args: &[String]) -> Result<(String, ReportOptions), String> {
    let mut path = None;
    let mut opts = ReportOptions::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--max-cycles" => {
                let v = it.next().ok_or("--max-cycles needs a number")?;
                let n: usize = v.parse().map_err(|_| format!("bad number for --max-cycles: {v}"))?;
                opts.max_cycles = if n == 0 { None } else { Some(n) };
            }
            "--summary-only" => opts.summary_only = true,
            "-h" | "--help" => return Err(String::new()),
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            s => {
                if path.replace(s.to_string()).is_some() {
                    return Err("only one graph file may be given".to_string());
                }
            }
        }
    }
    let path = path.ok_or("missing graph file")?;
    Ok((path, opts))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (path, opts) = match parse_args(&args) {
        Ok(x) => x,
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("error: {msg}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    let parsed = match read_graph_file(&path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error reading {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let name = Path::new(&path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());

    let start = Instant::now();
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let result = analyze_and_report(
        &parsed.graph,
        &name,
        parsed.declared_edges,
        parsed.duplicate_edges,
        &opts,
        &mut out,
    );
    let flushed = out.flush();
    if let Err(e) = result.and(flushed) {
        eprintln!("error writing output: {e}");
        return ExitCode::FAILURE;
    }
    // Timing goes to stderr so the report on stdout is identical from run to run.
    eprintln!("analysis time: {:.3?}", start.elapsed());
    ExitCode::SUCCESS
}
