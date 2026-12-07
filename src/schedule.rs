//! Analysis 2 – reachability and refresh schedules on a DAG.
//!
//! Convention: an edge `u → v` means "`v` depends on `u`" (when `u` changes, `v` has
//! to be recomputed). If node `x` changes, the nodes that must be refreshed are
//! exactly the nodes reachable from `x`.
//!
//! The *schedule* groups those nodes into **rounds**. Every node of a round only
//! depends on `x` and on nodes of earlier rounds, so all nodes of one round can be
//! refreshed in parallel, and the rounds run one after another.
//!
//! A node's round is the length of the **longest** path from `x` to it, not the
//! shortest. (With `x→a`, `x→b`, `b→a`, a breadth-first depth would put `a` next to
//! `b`, but `a` needs `b`'s new value first. Longest-path layers are the fewest rounds
//! that respect all dependencies.) They are produced by Kahn's algorithm run on the
//! sub-DAG reachable from `x`, one layer at a time: O(reachable nodes + their edges).

use crate::graph::{DirectedGraph, NodeId};
use std::fmt;

/// What to refresh, and in which order, when `source` changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshSchedule {
    pub source: NodeId,
    /// `rounds[0]` is refreshed first. Nodes inside a round are sorted and independent
    /// of each other. The source itself is not listed (it has already changed).
    pub rounds: Vec<Vec<NodeId>>,
}

impl RefreshSchedule {
    /// Number of nodes that must be refreshed.
    pub fn affected(&self) -> usize {
        self.rounds.iter().map(Vec::len).sum()
    }
    /// Number of sequential rounds.
    pub fn depth(&self) -> usize {
        self.rounds.len()
    }
    /// All affected nodes, ascending.
    pub fn affected_nodes(&self) -> Vec<NodeId> {
        let mut all: Vec<NodeId> = self.rounds.iter().flatten().copied().collect();
        all.sort_unstable();
        all
    }
}

/// Returned when a cycle is reachable from the source, so no order exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAcyclic {
    pub source: NodeId,
}

impl fmt::Display for NotAcyclic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a cycle is reachable from node {}: break the cycles first", self.source)
    }
}

impl std::error::Error for NotAcyclic {}

/// Reusable scratch space, so computing the schedule of every node does not
/// reallocate O(V) arrays for each node.
pub struct Scheduler<'a, G: DirectedGraph> {
    g: &'a G,
    seen_epoch: Vec<usize>,
    epoch: usize,
    indegree: Vec<usize>,
}

impl<'a, G: DirectedGraph> Scheduler<'a, G> {
    pub fn new(g: &'a G) -> Self {
        let n = g.node_count();
        Scheduler {
            g,
            seen_epoch: vec![0; n],
            epoch: 0,
            indegree: vec![0; n],
        }
    }

    /// Schedule for a change of `source`. Fails if a cycle is reachable from `source`.
    pub fn schedule_for(&mut self, source: NodeId) -> Result<RefreshSchedule, NotAcyclic> {
        let g = self.g;
        self.epoch += 1;
        let epoch = self.epoch;

        // 1. Breadth-first search for the reachable set (source first).
        let mut order = vec![source];
        self.seen_epoch[source] = epoch;
        self.indegree[source] = 0;
        let mut head = 0;
        while head < order.len() {
            let u = order[head];
            head += 1;
            for &w in g.successors(u) {
                if self.seen_epoch[w] != epoch {
                    self.seen_epoch[w] = epoch;
                    self.indegree[w] = 0;
                    order.push(w);
                }
            }
        }

        // 2. In-degrees inside the reachable sub-graph.
        for &u in &order {
            for &w in g.successors(u) {
                self.indegree[w] += 1;
            }
        }
        if self.indegree[source] != 0 {
            return Err(NotAcyclic { source }); // a cycle leads back to the source
        }

        // 3. Kahn's algorithm, one layer per round.
        let mut layers: Vec<Vec<NodeId>> = vec![vec![source]];
        let mut processed = 1usize;
        loop {
            let mut next = Vec::new();
            for &u in layers.last().unwrap() {
                for &w in g.successors(u) {
                    self.indegree[w] -= 1;
                    if self.indegree[w] == 0 {
                        next.push(w);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            next.sort_unstable();
            processed += next.len();
            layers.push(next);
        }
        if processed != order.len() {
            return Err(NotAcyclic { source }); // some reachable node sits on a cycle
        }
        layers.remove(0); // the source itself
        Ok(RefreshSchedule { source, rounds: layers })
    }
}

/// Schedules for every node `0..n`, in node order.
pub fn all_schedules<G: DirectedGraph>(g: &G) -> Result<Vec<RefreshSchedule>, NotAcyclic> {
    let mut sched = Scheduler::new(g);
    g.nodes().map(|x| sched.schedule_for(x)).collect()
}

/// All nodes reachable from `source` through at least one edge, ascending.
/// Works on any digraph (cyclic or not); `source` itself is included only if it lies
/// on a cycle.
pub fn reachable_from<G: DirectedGraph>(g: &G, source: NodeId) -> Vec<NodeId> {
    let mut seen = vec![false; g.node_count()];
    let mut work = vec![source];
    let mut out = Vec::new();
    while let Some(u) = work.pop() {
        for &w in g.successors(u) {
            if !seen[w] {
                seen[w] = true;
                out.push(w);
                work.push(w);
            }
        }
    }
    out.sort_unstable();
    out
}
