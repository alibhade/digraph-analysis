//! Graph abstractions: the traits every analysis is written against, and the
//! concrete adjacency-list graph used by the program.

use std::ops::Range;

/// Nodes are dense integers `0..node_count()`.
pub type NodeId = usize;
/// A directed edge `(source, target)`. `source == target` is a self-loop.
pub type Edge = (NodeId, NodeId);
/// A simple directed cycle written as the nodes visited in order, *without*
/// repeating the first node at the end: `[a, b, c]` means `a→b→c→a`.
/// A self-loop on `a` is the one-element cycle `[a]`.
pub type Cycle = Vec<NodeId>;

/// Read-only view of a directed graph.
///
/// The only things an implementation must provide are the sizes and the successor
/// list of a node as a slice; everything else has a default implementation.
/// Parallel edges are not represented (an edge either exists or not), and
/// self-loops and edges in both directions are allowed.
pub trait DirectedGraph {
    fn node_count(&self) -> usize;
    fn edge_count(&self) -> usize;
    /// Targets of the edges leaving `u`.
    fn successors(&self, u: NodeId) -> &[NodeId];

    /// All node ids, `0..node_count()`.
    fn nodes(&self) -> Range<NodeId> {
        0..self.node_count()
    }

    fn out_degree(&self, u: NodeId) -> usize {
        self.successors(u).len()
    }

    fn has_edge(&self, u: NodeId, v: NodeId) -> bool {
        self.successors(u).contains(&v)
    }

    /// Every edge, grouped by source node.
    fn edge_list(&self) -> Vec<Edge> {
        let mut out = Vec::with_capacity(self.edge_count());
        for u in self.nodes() {
            out.extend(self.successors(u).iter().map(|&v| (u, v)));
        }
        out
    }

    /// Reverse adjacency: `result[v]` lists every `u` with an edge `u → v`.
    fn predecessor_lists(&self) -> Vec<Vec<NodeId>> {
        let mut preds = vec![Vec::new(); self.node_count()];
        for u in self.nodes() {
            for &v in self.successors(u) {
                preds[v].push(u);
            }
        }
        preds
    }

    /// Nodes that carry a self-loop.
    fn self_loop_nodes(&self) -> Vec<NodeId> {
        self.nodes().filter(|&u| self.has_edge(u, u)).collect()
    }

    /// Nodes with neither incoming nor outgoing edges.
    fn isolated_nodes(&self) -> Vec<NodeId> {
        let mut touched = vec![false; self.node_count()];
        for u in self.nodes() {
            for &v in self.successors(u) {
                touched[u] = true;
                touched[v] = true;
            }
        }
        self.nodes().filter(|&u| !touched[u]).collect()
    }
}

/// A graph whose edge set can be changed.
pub trait EditableGraph: DirectedGraph {
    /// Adds `u → v`; returns `false` if the edge was already present.
    fn add_edge(&mut self, u: NodeId, v: NodeId) -> bool;
    /// Removes `u → v`; returns `false` if the edge was not present.
    fn remove_edge(&mut self, u: NodeId, v: NodeId) -> bool;
}

/// Adjacency lists; each list is kept sorted, so `has_edge` is a binary search and
/// all output is deterministic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdjListGraph {
    adj: Vec<Vec<NodeId>>,
    edges: usize,
}

impl AdjListGraph {
    /// A graph with `n` nodes (all of them present, even if isolated) and no edges.
    pub fn new(n: usize) -> Self {
        AdjListGraph {
            adj: vec![Vec::new(); n],
            edges: 0,
        }
    }

    /// Builds a graph with `n` nodes from an edge iterator. Duplicate edges are
    /// merged. Panics if an endpoint is `>= n`.
    pub fn from_edges<I: IntoIterator<Item = Edge>>(n: usize, edges: I) -> Self {
        let mut g = AdjListGraph::new(n);
        for (u, v) in edges {
            g.add_edge(u, v);
        }
        g
    }

    /// Copy of `g` with the given edges deleted (edges that do not exist are ignored).
    pub fn without_edges<G: DirectedGraph>(g: &G, removed: &[Edge]) -> Self {
        let mut skip = removed.to_vec();
        skip.sort_unstable();
        let mut out = AdjListGraph::new(g.node_count());
        for u in g.nodes() {
            for &v in g.successors(u) {
                if skip.binary_search(&(u, v)).is_err() {
                    // successor lists of `g` are not required to be sorted, so go
                    // through add_edge to keep ours sorted.
                    out.add_edge(u, v);
                }
            }
        }
        out
    }
}

impl DirectedGraph for AdjListGraph {
    fn node_count(&self) -> usize {
        self.adj.len()
    }
    fn edge_count(&self) -> usize {
        self.edges
    }
    fn successors(&self, u: NodeId) -> &[NodeId] {
        &self.adj[u]
    }
    fn has_edge(&self, u: NodeId, v: NodeId) -> bool {
        self.adj[u].binary_search(&v).is_ok()
    }
}

impl EditableGraph for AdjListGraph {
    fn add_edge(&mut self, u: NodeId, v: NodeId) -> bool {
        let n = self.adj.len();
        assert!(u < n && v < n, "edge ({u}, {v}) out of range for {n} nodes");
        match self.adj[u].binary_search(&v) {
            Ok(_) => false,
            Err(pos) => {
                self.adj[u].insert(pos, v);
                self.edges += 1;
                true
            }
        }
    }

    fn remove_edge(&mut self, u: NodeId, v: NodeId) -> bool {
        match self.adj[u].binary_search(&v) {
            Ok(pos) => {
                self.adj[u].remove(pos);
                self.edges -= 1;
                true
            }
            Err(_) => false,
        }
    }
}
