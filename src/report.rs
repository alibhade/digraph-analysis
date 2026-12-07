//! The report printed by the command-line program: runs both analyses and writes the
//! results in a readable, deterministic form.

use crate::cycles::{
    choose_edges_to_break, cycle_edges, enumerate_simple_cycles, find_cycle, format_cycle, has_cycle,
};
use crate::graph::{AdjListGraph, DirectedGraph, Edge, NodeId};
use crate::scc::tarjan_scc;
use crate::schedule::{RefreshSchedule, Scheduler};
use std::collections::BTreeMap;
use std::io::{self, Write};

#[derive(Clone, Debug)]
pub struct ReportOptions {
    /// Stop enumerating after this many simple cycles (`None` = no limit).
    pub max_cycles: Option<usize>,
    /// Print only the schedule summary, not one schedule per node.
    pub summary_only: bool,
}

impl Default for ReportOptions {
    fn default() -> Self {
        ReportOptions {
            max_cycles: Some(1_000_000),
            summary_only: false,
        }
    }
}

/// Machine-readable results of a run (used by tests).
#[derive(Debug)]
pub struct AnalysisResult {
    pub had_cycle: bool,
    pub cycle_count: usize,
    pub cycles_truncated: bool,
    pub removed_edges: Vec<Edge>,
    pub dag: AdjListGraph,
    pub schedules: Vec<RefreshSchedule>,
}

fn list(nodes: &[NodeId]) -> String {
    nodes.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
}

fn comma_list(nodes: &[NodeId]) -> String {
    nodes.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn rule<W: Write>(out: &mut W, title: &str) -> io::Result<()> {
    writeln!(out, "\n{}\n{title}\n{}", "=".repeat(72), "=".repeat(72))
}

/// Widest the "nodes to refresh" column of a schedule table may get before wrapping.
const MAX_NODE_COL: usize = 56;

/// Splits a round's node list into lines of at most `width` characters.
fn wrap_nodes(nodes: &[NodeId], width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for (i, n) in nodes.iter().enumerate() {
        let piece = if i + 1 < nodes.len() { format!("{n},") } else { n.to_string() };
        if !cur.is_empty() && cur.len() + 1 + piece.len() > width {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(&piece);
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Prints one node's refresh schedule as a small table: one row per step.
fn write_schedule_table<W: Write>(out: &mut W, s: &RefreshSchedule) -> io::Result<()> {
    if s.rounds.is_empty() {
        return writeln!(out, "Node {} changes -> nothing depends on it, nothing to refresh\n", s.source);
    }
    writeln!(
        out,
        "Node {} changes -> refresh {} in {}",
        s.source,
        plural(s.affected(), "node", "nodes"),
        plural(s.depth(), "step", "steps")
    )?;
    let header = "Nodes to refresh (same step = in parallel)";
    let content_w = s
        .rounds
        .iter()
        .map(|r| comma_list(r).len())
        .max()
        .unwrap_or(0)
        .min(MAX_NODE_COL);
    let w = content_w.max(header.len());
    let border = format!("  +------+-------+-{}-+", "-".repeat(w));
    writeln!(out, "{border}")?;
    writeln!(out, "  | Step | Count | {header:<w$} |")?;
    writeln!(out, "{border}")?;
    for (k, round) in s.rounds.iter().enumerate() {
        for (i, line) in wrap_nodes(round, w).iter().enumerate() {
            if i == 0 {
                writeln!(out, "  | {:>4} | {:>5} | {line:<w$} |", k + 1, round.len())?;
            } else {
                writeln!(out, "  | {:>4} | {:>5} | {line:<w$} |", "", "")?;
            }
        }
    }
    writeln!(out, "{border}\n")
}

/// Runs the full analysis of `g` and writes the report to `out`.
pub fn analyze_and_report<G: DirectedGraph, W: Write>(
    g: &G,
    name: &str,
    declared_edges: usize,
    duplicate_edges: usize,
    opts: &ReportOptions,
    out: &mut W,
) -> io::Result<AnalysisResult> {
    // ---- Compute everything first, so a summary can be printed at the top ----
    let loops = g.self_loop_nodes();
    let isolated = g.isolated_nodes();
    let both_ways = g
        .edge_list()
        .into_iter()
        .filter(|&(u, v)| u < v && g.has_edge(v, u))
        .count();

    let first = find_cycle(g);
    let cyclic = has_cycle(g);
    debug_assert_eq!(cyclic, first.is_some());
    let sccs = tarjan_scc(g);
    let mut cyclic_sizes: Vec<usize> = sccs.cyclic_components(g).map(|c| c.len()).collect();
    cyclic_sizes.sort_unstable_by(|a, b| b.cmp(a));
    let found = enumerate_simple_cycles(g, opts.max_cycles);

    let removed = choose_edges_to_break(g, &found.cycles);
    let dag = AdjListGraph::without_edges(g, &removed);
    let acyclic_now = !has_cycle(&dag);
    assert!(acyclic_now, "internal error: cycle breaking left a cycle");

    let mut scheduler = Scheduler::new(&dag);
    let schedules: Vec<RefreshSchedule> = dag
        .nodes()
        .map(|x| {
            scheduler
                .schedule_for(x)
                .expect("the graph was made acyclic, so schedules exist")
        })
        .collect();
    let no_dep = schedules.iter().filter(|s| s.rounds.is_empty()).count();
    let largest = schedules.iter().max_by_key(|s| (s.affected(), std::cmp::Reverse(s.source)));
    let deepest = schedules.iter().max_by_key(|s| (s.depth(), std::cmp::Reverse(s.source)));
    let widest = schedules
        .iter()
        .flat_map(|s| s.rounds.iter().map(move |r| (r.len(), std::cmp::Reverse(s.source))))
        .max();
    let total: usize = schedules.iter().map(|s| s.affected()).sum();

    // ---- Title and summary -------------------------------------------------
    writeln!(out, "{}", "=".repeat(72))?;
    writeln!(out, "DIGRAPH ANALYSIS: {name}")?;
    writeln!(out, "{}", "=".repeat(72))?;
    writeln!(out, "\nSUMMARY")?;
    writeln!(out, "-------")?;
    writeln!(
        out,
        "  Graph        : {} nodes, {} edges ({}, {})",
        g.node_count(),
        g.edge_count(),
        plural(loops.len(), "self-loop", "self-loops"),
        plural(isolated.len(), "isolated node", "isolated nodes")
    )?;
    if cyclic {
        writeln!(
            out,
            "  Cycles       : YES - {} simple {} found{}",
            found.cycles.len(),
            if found.cycles.len() == 1 { "cycle" } else { "cycles" },
            if found.truncated { " (listing stopped at the limit)" } else { "" }
        )?;
        writeln!(
            out,
            "  Fix          : deleted {} to make the graph acyclic (see Part 2)",
            plural(removed.len(), "edge", "edges")
        )?;
    } else {
        writeln!(out, "  Cycles       : NO - the graph is acyclic (a DAG)")?;
    }
    writeln!(
        out,
        "  Schedules    : one per node ({} in total); {} have no dependents",
        schedules.len(),
        no_dep
    )?;
    if let Some(s) = largest {
        writeln!(out, "  Biggest      : a change to node {} triggers {}", s.source, plural(s.affected(), "refresh", "refreshes"))?;
    }
    if let Some(s) = deepest {
        writeln!(out, "  Longest      : a change to node {} takes {} in a row", s.source, plural(s.depth(), "step", "steps"))?;
    }
    writeln!(out, "\nContents: Part 1 graph facts | Part 2 cycle detection | Part 3 refresh schedules")?;

    // ---- Part 1: graph facts -----------------------------------------------
    rule(out, "PART 1: THE GRAPH")?;
    writeln!(out, "Nodes                : {}", g.node_count())?;
    writeln!(
        out,
        "Edges                : {} (header declared {}; {} duplicate edge line(s) merged)",
        g.edge_count(),
        declared_edges,
        duplicate_edges
    )?;
    writeln!(out, "Self-loops           : {} [{}]", loops.len(), list(&loops))?;
    writeln!(out, "Isolated nodes       : {} [{}]", isolated.len(), list(&isolated))?;
    writeln!(out, "Two-way node pairs   : {} (edges present in both directions)", both_ways)?;

    // ---- Part 2: cycles ----------------------------------------------------
    rule(out, "PART 2: CYCLE DETECTION")?;
    match &first {
        Some(c) => writeln!(
            out,
            "Depth-first check    : the graph CONTAINS a cycle (not a DAG), e.g. {}",
            format_cycle(c)
        )?,
        None => writeln!(out, "Depth-first check    : no cycle found - the graph is a DAG")?,
    }
    writeln!(
        out,
        "Strongly connected components containing a cycle: {} (sizes {:?})",
        cyclic_sizes.len(),
        cyclic_sizes
    )?;
    writeln!(
        out,
        "Simple cycles found  : {}{}",
        found.cycles.len(),
        if found.truncated { "  (STOPPED at the --max-cycles limit; there are more)" } else { "" }
    )?;
    let mut by_len: BTreeMap<usize, usize> = BTreeMap::new();
    for c in &found.cycles {
        *by_len.entry(c.len()).or_default() += 1;
    }
    if !by_len.is_empty() {
        let parts: Vec<String> = by_len.iter().map(|(l, k)| format!("{k} of length {l}")).collect();
        writeln!(out, "Cycle lengths        : {}", parts.join(", "))?;
    }

    if !found.cycles.is_empty() {
        writeln!(out, "\nAll simple cycles (each listed starting from its smallest node):")?;
        for (i, c) in found.cycles.iter().enumerate() {
            writeln!(out, "  cycle {:>3} (length {:>2}): {}", i + 1, c.len(), format_cycle(c))?;
        }
    }

    writeln!(out, "\nBreaking the cycles before scheduling:")?;
    if removed.is_empty() {
        writeln!(out, "  nothing to delete, the graph is already acyclic")?;
    } else {
        writeln!(out, "  Policy (greedy): repeatedly delete the edge that lies on the most cycles not")?;
        writeln!(out, "  yet broken, so at most one edge is deleted per cycle. Deleted {}:", plural(removed.len(), "edge", "edges"))?;
        for &(u, v) in &removed {
            let broken: Vec<String> = found
                .cycles
                .iter()
                .enumerate()
                .filter(|(_, c)| cycle_edges(c).any(|e| e == (u, v)))
                .map(|(i, _)| (i + 1).to_string())
                .collect();
            let edge = format!("{u} -> {v}{}", if u == v { " (self-loop)" } else { "" });
            writeln!(
                out,
                "    {edge:<24} breaks {} {}",
                if broken.len() == 1 { "cycle " } else { "cycles" },
                broken.join(", ")
            )?;
        }
    }
    writeln!(
        out,
        "  Remaining graph: {} nodes, {} edges, acyclic = {}",
        dag.node_count(),
        dag.edge_count(),
        acyclic_now
    )?;

    // ---- Part 3: refresh schedules ----------------------------------------
    rule(out, "PART 3: REFRESH SCHEDULES (computed on the acyclic graph from Part 2)")?;
    writeln!(out, "How to read this:")?;
    writeln!(out, "  - Edge u -> v means v depends on u, so v must be refreshed when u changes.")?;
    writeln!(out, "  - For each node, the table lists every node to refresh, step by step.")?;
    writeln!(out, "  - Nodes in the same step do not depend on each other: refresh them in parallel.")?;
    writeln!(out, "  - A step starts only after the previous step has finished.\n")?;

    if !opts.summary_only {
        for s in &schedules {
            write_schedule_table(out, s)?;
        }
    }

    // ---- Schedule statistics -----------------------------------------------
    writeln!(out, "Schedule statistics:")?;
    writeln!(out, "  nodes with no dependents       : {no_dep}")?;
    if let Some(s) = largest {
        writeln!(out, "  largest refresh set            : node {} refreshes {} node(s)", s.source, s.affected())?;
    }
    if let Some(s) = deepest {
        writeln!(out, "  longest dependency chain       : node {} needs {} sequential step(s)", s.source, s.depth())?;
    }
    if let Some((w, std::cmp::Reverse(src))) = widest {
        writeln!(out, "  widest parallel step           : {w} nodes at once (change of node {src})")?;
    }
    writeln!(
        out,
        "  total (node -> dependent) pairs: {total}  (= edges of the transitive closure)"
    )?;

    Ok(AnalysisResult {
        had_cycle: cyclic,
        cycle_count: found.cycles.len(),
        cycles_truncated: found.truncated,
        removed_edges: removed,
        dag,
        schedules,
    })
}
