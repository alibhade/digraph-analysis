//! Analysis 1 – directed cycles.
//!
//! * [`has_cycle`] / [`find_cycle`]: one depth-first traversal with white/gray/black
//!   marking, O(V + E).
//! * [`enumerate_simple_cycles`]: *all* simple cycles using Johnson's algorithm,
//!   O((V + E)(C + 1)) for C cycles, run separately inside every strongly connected
//!   component. Self-loops are reported as one-node cycles.
//! * [`choose_edges_to_break`]: picks edges to delete so that the graph becomes a DAG
//!   (at most one deleted edge per reported cycle).
//!
//! All routines are iterative.

use crate::graph::{AdjListGraph, Cycle, DirectedGraph, Edge, EditableGraph, NodeId};
use crate::scc::{tarjan_scc, tarjan_scc_restricted};
use std::cmp::Reverse;
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Depth-first detection
// ---------------------------------------------------------------------------

const WHITE: u8 = 0; // not visited
const GRAY: u8 = 1; // on the current DFS path
const BLACK: u8 = 2; // finished

/// One DFS over the whole graph. Returns every *back edge* (an edge into a node that
/// is still on the DFS path, self-loops included) and the first cycle closed by one.
/// With `first_only` the scan stops at the first back edge.
fn dfs_scan<G: DirectedGraph>(g: &G, first_only: bool) -> (Vec<Edge>, Option<Cycle>) {
    let n = g.node_count();
    let mut color = vec![WHITE; n];
    let mut pos = vec![0usize; n]; // position on `path` while GRAY
    let mut path: Vec<NodeId> = Vec::new();
    let mut next: Vec<usize> = Vec::new(); // next successor index, parallel to `path`
    let mut back_edges = Vec::new();
    let mut first_cycle: Option<Cycle> = None;

    for root in 0..n {
        if color[root] != WHITE {
            continue;
        }
        color[root] = GRAY;
        pos[root] = 0;
        path.push(root);
        next.push(0);
        while let Some(&v) = path.last() {
            let i = *next.last().unwrap();
            let succ = g.successors(v);
            if i < succ.len() {
                *next.last_mut().unwrap() += 1;
                let w = succ[i];
                match color[w] {
                    WHITE => {
                        color[w] = GRAY;
                        pos[w] = path.len();
                        path.push(w);
                        next.push(0);
                    }
                    GRAY => {
                        if first_cycle.is_none() {
                            first_cycle = Some(path[pos[w]..].to_vec());
                        }
                        back_edges.push((v, w));
                        if first_only {
                            return (back_edges, first_cycle);
                        }
                    }
                    _ => {}
                }
            } else {
                color[v] = BLACK;
                path.pop();
                next.pop();
            }
        }
    }
    (back_edges, first_cycle)
}

/// Some directed cycle of `g`, or `None` if `g` is a DAG. O(V + E).
pub fn find_cycle<G: DirectedGraph>(g: &G) -> Option<Cycle> {
    dfs_scan(g, true).1
}

/// `true` iff `g` contains a directed cycle (a self-loop counts). O(V + E).
pub fn has_cycle<G: DirectedGraph>(g: &G) -> bool {
    find_cycle(g).is_some()
}

/// All DFS back edges. Deleting them always leaves a DAG (but not necessarily the
/// fewest possible edges).
pub fn dfs_back_edges<G: DirectedGraph>(g: &G) -> Vec<Edge> {
    dfs_scan(g, false).0
}

// ---------------------------------------------------------------------------
// All simple cycles (Johnson)
// ---------------------------------------------------------------------------

/// Outcome of [`enumerate_simple_cycles`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CycleEnumeration {
    /// Every simple cycle found, each starting at its smallest node, sorted by
    /// length and then lexicographically.
    pub cycles: Vec<Cycle>,
    /// `true` if the search stopped early because `max_cycles` was reached.
    pub truncated: bool,
}

/// Enumerates the simple cycles of `g` (each exactly once, rotated to start at its
/// smallest node). `max_cycles` bounds the output because some graphs have
/// exponentially many cycles; `None` means unlimited.
///
/// This is Johnson's algorithm: inside every strongly connected component, repeatedly
/// take the smallest node `s` that still lies on a cycle among the nodes `>= s`, list
/// all cycles through `s`, then discard `s`. The SCC step is only repeated for starts
/// that produce at least one cycle, which gives the O((V + E)(C + 1)) bound.
pub fn enumerate_simple_cycles<G: DirectedGraph>(g: &G, max_cycles: Option<usize>) -> CycleEnumeration {
    let limit = max_cycles.unwrap_or(usize::MAX);
    let mut cycles: Vec<Cycle> = Vec::new();
    let mut truncated = false;

    // Self-loops are the one-node cycles; the search below ignores them.
    for u in g.nodes() {
        if g.has_edge(u, u) {
            if cycles.len() >= limit {
                truncated = true;
                break;
            }
            cycles.push(vec![u]);
        }
    }

    if !truncated {
        let sccs = tarjan_scc(g);
        let mut local_id = vec![usize::MAX; g.node_count()];

        for comp in sccs.components.iter().filter(|c| c.len() > 1) {
            // Work on the component alone, renumbered 0..k in ascending node order
            // (so "smallest node" means the same thing locally and globally).
            let k = comp.len();
            for (i, &v) in comp.iter().enumerate() {
                local_id[v] = i;
            }
            let cid = sccs.comp_of[comp[0]];
            let mut local = AdjListGraph::new(k);
            for (i, &u) in comp.iter().enumerate() {
                for &w in g.successors(u) {
                    if w != u && sccs.comp_of[w] == cid {
                        local.add_edge(i, local_id[w]);
                    }
                }
            }

            let mut in_sub = vec![false; k];
            let mut blocked = vec![false; k];
            let mut blist: Vec<Vec<NodeId>> = vec![Vec::new(); k];
            let mut found_local: Vec<Cycle> = Vec::new();
            let remaining = limit - cycles.len();
            let mut stopped = false;
            let mut lo = 0;
            while lo < k {
                // Smallest start node that is on a cycle within the nodes >= lo.
                let sub = tarjan_scc_restricted(&local, |v| v >= lo);
                let Some(start_comp) = sub
                    .components
                    .iter()
                    .filter(|c| c.len() > 1)
                    .min_by_key(|c| c[0])
                else {
                    break;
                };
                let s = start_comp[0];
                for &v in start_comp {
                    in_sub[v] = true;
                    blocked[v] = false;
                    blist[v].clear();
                }
                stopped = johnson_circuits(&local, s, &in_sub, &mut blocked, &mut blist, &mut found_local, remaining);
                for &v in start_comp {
                    in_sub[v] = false;
                }
                if stopped {
                    break;
                }
                lo = s + 1;
            }
            cycles.extend(
                found_local
                    .into_iter()
                    .map(|c| c.into_iter().map(|l| comp[l]).collect::<Vec<_>>()),
            );
            if stopped {
                truncated = true;
                break;
            }
        }
    }

    cycles.sort_unstable_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    CycleEnumeration { cycles, truncated }
}

struct Frame {
    v: NodeId,
    next: usize,
    found: bool,
}

/// Johnson's `CIRCUIT(s)` for the subgraph marked by `in_sub`, written without
/// recursion. Returns `true` if it stopped because `limit` cycles were collected.
fn johnson_circuits<G: DirectedGraph>(
    g: &G,
    s: NodeId,
    in_sub: &[bool],
    blocked: &mut [bool],
    blist: &mut [Vec<NodeId>],
    cycles: &mut Vec<Cycle>,
    limit: usize,
) -> bool {
    let mut path: Vec<NodeId> = vec![s];
    let mut frames = vec![Frame { v: s, next: 0, found: false }];
    blocked[s] = true;
    let mut unblock_stack: Vec<NodeId> = Vec::new();

    while let Some(top) = frames.last_mut() {
        let v = top.v;
        let succ = g.successors(v);
        if top.next < succ.len() {
            let w = succ[top.next];
            top.next += 1;
            if w == v || !in_sub[w] {
                continue; // self-loops are handled separately
            }
            if w == s {
                if cycles.len() >= limit {
                    return true;
                }
                cycles.push(path.clone());
                top.found = true;
            } else if !blocked[w] {
                blocked[w] = true;
                path.push(w);
                frames.push(Frame { v: w, next: 0, found: false });
            }
        } else {
            let done = frames.pop().unwrap();
            path.pop();
            if done.found {
                // unblock(v), iteratively
                unblock_stack.push(v);
                while let Some(x) = unblock_stack.pop() {
                    if blocked[x] {
                        blocked[x] = false;
                        unblock_stack.append(&mut blist[x]);
                    }
                }
            } else {
                for &w in succ {
                    if w != v && in_sub[w] && !blist[w].contains(&v) {
                        blist[w].push(v);
                    }
                }
            }
            if let Some(parent) = frames.last_mut() {
                parent.found |= done.found;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Breaking cycles
// ---------------------------------------------------------------------------

/// The edges of a cycle, including the closing edge.
pub fn cycle_edges(c: &[NodeId]) -> impl Iterator<Item = Edge> + '_ {
    (0..c.len()).map(move |i| (c[i], c[(i + 1) % c.len()]))
}

/// Chooses edges whose deletion makes `g` acyclic.
///
/// Greedy hitting set over the listed cycles: repeatedly delete the edge that lies on
/// the largest number of still-unbroken cycles (ties: smallest edge). Each deleted
/// edge breaks at least one cycle, so at most one edge is deleted per cycle.
/// If `cycles` is incomplete (the enumeration was truncated), any cycles left over
/// are removed by deleting DFS back edges, so the result always yields a DAG.
/// The returned edges are sorted.
pub fn choose_edges_to_break<G: DirectedGraph>(g: &G, cycles: &[Cycle]) -> Vec<Edge> {
    let mut by_edge: BTreeMap<Edge, Vec<usize>> = BTreeMap::new();
    for (ci, c) in cycles.iter().enumerate() {
        for e in cycle_edges(c) {
            by_edge.entry(e).or_default().push(ci);
        }
    }
    let mut count: BTreeMap<Edge, usize> = by_edge.iter().map(|(e, v)| (*e, v.len())).collect();
    let mut alive = vec![true; cycles.len()];
    let mut remaining = cycles.len();
    let mut removed: Vec<Edge> = Vec::new();

    while remaining > 0 {
        let (&best, _) = count
            .iter()
            .max_by_key(|(e, c)| (**c, Reverse(**e)))
            .expect("an unbroken cycle has at least one edge");
        removed.push(best);
        for &ci in &by_edge[&best] {
            if alive[ci] {
                alive[ci] = false;
                remaining -= 1;
                for e in cycle_edges(&cycles[ci]) {
                    *count.get_mut(&e).unwrap() -= 1;
                }
            }
        }
    }

    // Safety net for truncated cycle lists.
    loop {
        let rest = AdjListGraph::without_edges(g, &removed);
        let back = dfs_back_edges(&rest);
        if back.is_empty() {
            break;
        }
        removed.extend(back);
    }

    removed.sort_unstable();
    removed.dedup();
    removed
}

/// `u -> v -> w -> u` (the first node is repeated at the end to show the cycle closing).
pub fn format_cycle(c: &[NodeId]) -> String {
    let mut s = String::new();
    for v in c {
        s.push_str(&v.to_string());
        s.push_str(" -> ");
    }
    s.push_str(&c[0].to_string());
    s
}
