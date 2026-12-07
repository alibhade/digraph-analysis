//! Graph generators: graphs of determined structure and seeded random graphs.
//!
//! The random generators use a small SplitMix64 generator, so the same seed always
//! produces the same graph and no external crate is needed.

use crate::graph::{AdjListGraph, Edge, EditableGraph, NodeId};
use std::collections::HashSet;

/// SplitMix64 pseudo-random number generator.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform-ish value in `0..bound` (`bound > 0`).
    pub fn below(&mut self, bound: usize) -> usize {
        ((self.next_u64() as u128 * bound as u128) >> 64) as usize
    }

    /// Fisher–Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

// ---------------------------------------------------------------------------
// Determined structure
// ---------------------------------------------------------------------------

/// Directed path `0 → 1 → … → n-1` (a DAG).
pub fn path(n: usize) -> AdjListGraph {
    AdjListGraph::from_edges(n, (1..n).map(|i| (i - 1, i)))
}

/// Directed ring `0 → 1 → … → n-1 → 0`: exactly one cycle, of length `n`.
pub fn ring(n: usize) -> AdjListGraph {
    AdjListGraph::from_edges(n, (0..n).map(|i| (i, (i + 1) % n)))
}

/// `count` disjoint rings of `len` nodes each: `count` cycles, no other edges.
pub fn disjoint_rings(count: usize, len: usize) -> AdjListGraph {
    let mut g = AdjListGraph::new(count * len);
    for r in 0..count {
        for i in 0..len {
            g.add_edge(r * len + i, r * len + (i + 1) % len);
        }
    }
    g
}

/// Edge `i → j` for every `i < j`: a DAG with the most edges and very many paths.
pub fn complete_dag(n: usize) -> AdjListGraph {
    let mut g = AdjListGraph::new(n);
    for i in 0..n {
        for j in i + 1..n {
            g.add_edge(i, j);
        }
    }
    g
}

/// Edge `i → j` for every `i != j`: the digraph with the most simple cycles.
pub fn complete_digraph(n: usize) -> AdjListGraph {
    let mut g = AdjListGraph::new(n);
    for i in 0..n {
        for j in 0..n {
            if i != j {
                g.add_edge(i, j);
            }
        }
    }
    g
}

/// `layers` layers of `width` nodes; every node points to every node of the next layer.
pub fn layered_dag(layers: usize, width: usize) -> AdjListGraph {
    let mut g = AdjListGraph::new(layers * width);
    for l in 0..layers.saturating_sub(1) {
        for a in 0..width {
            for b in 0..width {
                g.add_edge(l * width + a, (l + 1) * width + b);
            }
        }
    }
    g
}

/// Out-tree: node `i ≥ 1` has the single parent `(i-1)/branching` (edges point parent → child).
pub fn out_tree(n: usize, branching: usize) -> AdjListGraph {
    assert!(branching >= 1);
    AdjListGraph::from_edges(n, (1..n).map(|i| ((i - 1) / branching, i)))
}

/// `rows × cols` grid; edges point right and down (a DAG with many equal-length paths).
pub fn grid_dag(rows: usize, cols: usize) -> AdjListGraph {
    let mut g = AdjListGraph::new(rows * cols);
    for r in 0..rows {
        for c in 0..cols {
            let u = r * cols + c;
            if c + 1 < cols {
                g.add_edge(u, u + 1);
            }
            if r + 1 < rows {
                g.add_edge(u, u + cols);
            }
        }
    }
    g
}

/// Path plus shortcuts `i → i+2`: paths of many different lengths between two nodes.
pub fn skip_chain(n: usize) -> AdjListGraph {
    let mut g = path(n);
    for i in 0..n.saturating_sub(2) {
        g.add_edge(i, i + 2);
    }
    g
}

// ---------------------------------------------------------------------------
// Random graphs
// ---------------------------------------------------------------------------

/// Picks `m` distinct values out of the `total` possible slots `0..total`.
fn sample_distinct(total: usize, m: usize, rng: &mut Rng) -> Vec<usize> {
    assert!(m <= total, "cannot place {m} distinct edges in {total} slots");
    if m * 2 > total {
        let mut all: Vec<usize> = (0..total).collect();
        rng.shuffle(&mut all);
        all.truncate(m);
        all
    } else {
        let mut chosen = HashSet::with_capacity(m);
        let mut out = Vec::with_capacity(m);
        while out.len() < m {
            let x = rng.below(total);
            if chosen.insert(x) {
                out.push(x);
            }
        }
        out
    }
}

/// Random digraph with exactly `m` distinct edges chosen uniformly at random.
/// It may contain cycles, edges in both directions, isolated nodes, and (if
/// `self_loops`) self-loops.
pub fn random_digraph(n: usize, m: usize, seed: u64, self_loops: bool) -> AdjListGraph {
    let mut rng = Rng::new(seed);
    let mut g = AdjListGraph::new(n);
    if self_loops {
        for slot in sample_distinct(n * n, m, &mut rng) {
            g.add_edge(slot / n, slot % n);
        }
    } else {
        // slot = u*(n-1) + k, with k indexing the targets other than u
        for slot in sample_distinct(n * n.saturating_sub(1), m, &mut rng) {
            let (u, k) = (slot / (n - 1), slot % (n - 1));
            g.add_edge(u, if k >= u { k + 1 } else { k });
        }
    }
    g
}

/// Random DAG with exactly `m` edges: a random order of the nodes is drawn and edges
/// only go forward in that order, so node numbers do not reveal a topological order.
pub fn random_dag(n: usize, m: usize, seed: u64) -> AdjListGraph {
    let mut rng = Rng::new(seed);
    let mut order: Vec<NodeId> = (0..n).collect();
    rng.shuffle(&mut order);
    let pairs = n * n.saturating_sub(1) / 2;
    let mut g = AdjListGraph::new(n);
    for slot in sample_distinct(pairs, m, &mut rng) {
        let (i, j) = pair_from_slot(slot, n);
        g.add_edge(order[i], order[j]);
    }
    g
}

/// Maps `slot ∈ 0..n(n-1)/2` to the pair `(i, j)` with `i < j`.
fn pair_from_slot(mut slot: usize, n: usize) -> Edge {
    let mut i = 0;
    loop {
        let row = n - 1 - i;
        if slot < row {
            return (i, i + 1 + slot);
        }
        slot -= row;
        i += 1;
    }
}
