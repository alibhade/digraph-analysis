# Digraph Analysis – directed-graph dependency analysis in Rust

Represents directed graphs ("digraphs") and runs the two dependency analyses from the
assignment on them:

1. **Cycle detection** – a depth-first check whether the graph is a DAG, and a listing of
   *all* simple directed cycles (self-loops included).
2. **Refresh schedules** – for every node `x`, all nodes reachable from `x`, grouped into
   *rounds* that can be refreshed in parallel when `x` changes.

The project uses **only the Rust standard library** (no external crates), so it builds
offline. It was developed and tested with `rustc`/`cargo` 1.97 (edition 2021).

## Repository layout

```
.
├── Cargo.toml / Cargo.lock
├── src/                 library modules + binaries (main.rs, bin/gen_graphs.rs)
├── tests/               integration tests (analysis_tests.rs)
├── data/
│   ├── provided/        the two input graphs supplied with the assignment
│   └── generated/       14 seeded sample graphs (structured + random)
├── output/
│   ├── provided/        full reports for the provided graphs
│   └── generated/       reports for the generated graphs
├── docs/
│   ├── REPORT.md        design-decisions report
│   ├── PART3_EVALUATION.md  verbatim evaluation output
│   └── report/          LaTeX source + PDF of the report
└── scripts/             generate_graphs.sh, run_all.sh
```

## Build and run

From the project folder (the one containing `Cargo.toml`):

```bash
cargo build --release

cargo run --release -- data/provided/graph1_simple_50.txt
cargo run --release -- data/provided/graph2_complex_300.txt
```

The graph is read from the path given as the command-line argument (nothing is hard-coded);
the two provided graphs are in `data/provided/` and the generated ones in `data/generated/`
(e.g. `data/generated/struct_ring_60.txt`). The report is written to standard output
(redirect it to a file; `scripts/run_all.sh` writes every report into `output/` for you); the run time is printed to standard
error so the report itself is identical from run to run.

Options (after the file name):

| option | meaning |
|---|---|
| `--max-cycles N` | stop listing after `N` simple cycles (default 1,000,000; `0` = no limit). Some graphs have exponentially many cycles; a truncated run says so. |
| `--summary-only` | print the schedule summary instead of one schedule per node |

Exit status: `0` on success, `1` for an unreadable/malformed file (with a message on stderr),
`2` for bad command-line arguments.

### Everything at once

```bash
./scripts/generate_graphs.sh   # re-creates data/generated/*.txt (deterministic, seeded)
./scripts/run_all.sh           # builds, then writes every report to output/
cargo test --release   # 20 tests (also fine without --release)
```

### Generating graphs

`gen_graphs` writes a graph in the input format to standard output:

```bash
cargo run --release --bin gen_graphs -- ring 60 > ring60.txt
cargo run --release --bin gen_graphs -- random 60 110 3 > r.txt      # N M SEED
```

| kind | parameters | structure |
|---|---|---|
| `path` | N | chain `0→1→…` (DAG) |
| `ring` | N | one cycle of length N |
| `rings` | COUNT LEN | COUNT disjoint cycles |
| `tree` | N BRANCHING | out-tree |
| `grid` | ROWS COLS | edges right and down (DAG) |
| `layered` | LAYERS WIDTH | complete bipartite links between consecutive layers (DAG) |
| `skip-chain` | N | `i→i+1` and `i→i+2` (paths of many lengths) |
| `complete-dag` | N | `i→j` for all `i<j` |
| `complete` | N | `i→j` for all `i≠j` (most cycles possible) |
| `random` | N M SEED | `M` distinct random edges, no self-loops |
| `random-loops` | N M SEED | same, self-loops allowed |
| `random-dag` | N M SEED | random acyclic graph, node numbers shuffled |

`data/generated/` holds 14 such graphs (all ≥ 50 nodes and ≥ 40 edges, with isolated nodes,
cycles and self-loops among them) and `output/generated/` their reports.

## Input format

```
N M        number of nodes, number of edges
u v        M lines, directed edge u -> v   (nodes are 0 .. N-1)
```

All `N` nodes exist even when they appear in no edge (isolated nodes). Self-loops (`u u`) and
edges in both directions are legal. Blank lines are ignored. A repeated edge is merged and
counted in the report. The parser rejects a missing/garbled header, a line that is not
`u v`, a node outside `0..N`, and a number of edge lines different from `M`.

## What the program does for the provided graphs

Both provided graphs contain cycles, and a refresh order only exists for a DAG, so the
program does the following in this order:

1. Report whether the graph is a DAG (DFS) and **list every simple cycle**.
2. **Break the cycles**: delete edges until none is left, never more than one deleted edge per
   cycle (greedy: repeatedly delete the edge that lies on the most still-unbroken cycles).
   The deleted edges are printed. The result is not necessarily the smallest possible set
   (that problem is NP-hard), but it is always acyclic; this is re-checked.
3. **Compute the refresh schedule of every node on the resulting acyclic graph.**

The assignment sheet's sentence "[State the expected behaviour for the refresh schedule …]"
was an unfilled placeholder; this report-then-break-one-edge-per-cycle behaviour is the
example given in that placeholder.

## Schedule semantics

An edge `u → v` means *`v` depends on `u`*: if `u` changes, `v` must be recomputed. For a
node `x`, the nodes to refresh are exactly those reachable from `x`. They are grouped into
rounds:

* nodes in one round never depend on each other, so they can be refreshed **in parallel**;
* round `k+1` runs after round `k`;
* a node's round is the length of the **longest** path from `x` to it, not the shortest. With
  `x→a`, `x→b`, `b→a` a breadth-first depth would put `a` beside `b`, although `a` needs `b`'s
  new value first. Longest-path layers are the fewest rounds that respect every dependency
  (a unit test covers exactly this case).

The report starts with a short summary, then has three parts: graph facts, cycle detection
(every cycle, and which cycles each deleted edge breaks), and one schedule table per node.
Example from `output/provided/graph1_simple_50.out.txt`:

```
Node 3 changes -> refresh 16 nodes in 11 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 6                                          |
  |    2 |     1 | 9                                          |
  |    3 |     2 | 13, 15                                     |
  ...
```

## Design

| module | contents |
|---|---|
| `graph.rs` | trait `DirectedGraph` (sizes + `successors(u) -> &[NodeId]`; defaults for `has_edge`, `edge_list`, `predecessor_lists`, `self_loop_nodes`, `isolated_nodes`), trait `EditableGraph` (`add_edge`, `remove_edge`), and `AdjListGraph` (sorted adjacency lists; duplicates impossible) |
| `parse.rs` | `parse_graph`, `read_graph_file`, `write_graph`, and a `ParseError` enum |
| `scc.rs` | iterative Tarjan SCC, also restricted to a node subset |
| `cycles.rs` | `find_cycle` / `has_cycle` / `dfs_back_edges` (DFS), `enumerate_simple_cycles` (Johnson), `choose_edges_to_break` |
| `schedule.rs` | `Scheduler::schedule_for(x)` and `all_schedules` (Kahn layering on the reachable sub-DAG), `reachable_from` |
| `generate.rs` | structured generators and seeded random generators (own SplitMix64 PRNG) |
| `report.rs` | the printed report; `main.rs` is only argument handling |

Every algorithm is generic over `G: DirectedGraph`, so another representation only needs to
implement the trait. Types: `NodeId = usize`, `Edge = (NodeId, NodeId)`, `Cycle = Vec<NodeId>`
(nodes in order, first node not repeated; a self-loop is the one-element cycle).

Efficiency:

* **All traversals are iterative** (explicit stacks), so graphs with very long paths cannot
  overflow the call stack (a test uses a 300,000-node ring).
* Cycle check: one DFS, O(V + E). Strongly connected components: O(V + E).
* All simple cycles: Johnson's algorithm run inside each strongly connected component,
  O((V + E)(C + 1)) for `C` cycles. The count can be exponential, hence `--max-cycles`.
* Schedule of one node: O(reachable nodes + their edges). The scratch arrays are reused for
  all nodes, so no O(V) allocation per node. All nodes: O(V · (V + E)) worst case.
* Cycles are reported starting at their smallest node and sorted by length, then
  lexicographically, so output is deterministic.

## Tests (`tests/analysis_tests.rs`, 20 tests)

* The example from the assignment sheet, parser errors, write/parse round trip.
* Structured graphs with known answers: no cycles in path / tree / grid / layered /
  complete-DAG / skip-chain / random DAGs; one cycle in a ring; `k` cycles in `k` disjoint
  rings; the closed-form cycle count `Σ C(n,k)(k-1)!` of the complete digraph (n = 2…7).
* Randomised cross-checks (hundreds of seeded graphs): the cycle set equals a brute-force
  enumeration; `has_cycle` agrees; deleted edges are real edges, at most one per cycle, and
  leave a DAG; strongly connected components equal mutual reachability; every schedule
  covers exactly the brute-force reachable set, respects every edge, and is tight (each node
  has a predecessor in the previous round).
* `--max-cycles` semantics (a limit equal to the true count is not a truncation) and a
  stress test with 300,000-node paths and rings.

Besides the Rust tests, both reports for the provided graphs were checked against a separate
Python implementation (brute-force cycles, Kahn longest-path layers): identical.

## Results on the provided graphs

Full reports (every cycle, every edge deleted, the schedule of every node) are in
`output/provided/`, and are collected in `docs/PART3_EVALUATION.md`.

| | graph1_simple_50 | graph2_complex_300 |
|---|---|---|
| nodes / edges | 50 / 65 | 300 / 492 |
| self-loops | 1 (node 40) | 4 (nodes 40, 77, 171, 172) |
| isolated nodes | 2 (48, 49) | 9 |
| node pairs linked both ways | 1 | 6 |
| cyclic strongly connected components | 4 | 13 (largest has 27 nodes) |
| **simple cycles** | **5** | **26** (lengths 1 … 27) |
| edges deleted to get a DAG | 4 | 19 |
| nodes with nothing to refresh | 11 | 72 |
| largest refresh set | node 2 → 32 nodes | node 1 → 171 nodes |
| longest chain (rounds) | node 0 → 11 | node 263 → 26 |
| widest round | 4 nodes | 25 nodes |

The five cycles of graph 1: `40→40`, `22→26→22`, `10→12→18→10`, `10→14→18→10`,
`30→33→36→38→30`; the edges `18→10`, `22→26`, `30→33` and the self-loop `40→40` are deleted
(deleting `18→10` breaks two cycles at once).
