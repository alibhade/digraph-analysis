//! Writes a generated graph to stdout in the input format.
//!
//!     cargo run --release --bin gen_graphs -- <kind> [numbers...] > file.txt
//!
//! Determined structure:
//!   path N | ring N | rings COUNT LEN | complete-dag N | complete N
//!   layered LAYERS WIDTH | tree N BRANCHING | grid ROWS COLS | skip-chain N
//! Random (seeded, reproducible):
//!   random N M SEED          digraph, cycles and two-way edges possible
//!   random-loops N M SEED    same, self-loops allowed too
//!   random-dag N M SEED      acyclic, node numbers shuffled

use digraph_analysis::generate::*;
use digraph_analysis::parse::write_graph;
use std::io::{self, BufWriter};
use std::process::ExitCode;

const USAGE: &str = "\
usage: gen_graphs <kind> [numbers...]
  path N | ring N | rings COUNT LEN | complete-dag N | complete N
  layered LAYERS WIDTH | tree N BRANCHING | grid ROWS COLS | skip-chain N
  random N M SEED | random-loops N M SEED | random-dag N M SEED";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((kind, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let nums: Result<Vec<u64>, _> = rest.iter().map(|s| s.parse::<u64>()).collect();
    let Ok(nums) = nums else {
        eprintln!("all parameters after the kind must be non-negative integers\n{USAGE}");
        return ExitCode::from(2);
    };
    let n = |i: usize| nums.get(i).map(|&x| x as usize);

    let graph = match (kind.as_str(), nums.len()) {
        ("path", 1) => path(n(0).unwrap()),
        ("ring", 1) => ring(n(0).unwrap()),
        ("rings", 2) => disjoint_rings(n(0).unwrap(), n(1).unwrap()),
        ("complete-dag", 1) => complete_dag(n(0).unwrap()),
        ("complete", 1) => complete_digraph(n(0).unwrap()),
        ("layered", 2) => layered_dag(n(0).unwrap(), n(1).unwrap()),
        ("tree", 2) if nums[1] >= 1 => out_tree(n(0).unwrap(), n(1).unwrap()),
        ("grid", 2) => grid_dag(n(0).unwrap(), n(1).unwrap()),
        ("skip-chain", 1) => skip_chain(n(0).unwrap()),
        ("random", 3) | ("random-loops", 3) | ("random-dag", 3) => {
            let (nodes, edges, seed) = (n(0).unwrap(), n(1).unwrap(), nums[2]);
            let max = match kind.as_str() {
                "random" => nodes * nodes.saturating_sub(1),
                "random-loops" => nodes * nodes,
                _ => nodes * nodes.saturating_sub(1) / 2,
            };
            if edges > max {
                eprintln!("{kind} with {nodes} nodes can have at most {max} edges, got {edges}");
                return ExitCode::from(2);
            }
            match kind.as_str() {
                "random" => random_digraph(nodes, edges, seed, false),
                "random-loops" => random_digraph(nodes, edges, seed, true),
                _ => random_dag(nodes, edges, seed),
            }
        }
        _ => {
            eprintln!("unknown kind or wrong number of parameters\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    if let Err(e) = write_graph(&graph, &mut out) {
        eprintln!("write error: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
