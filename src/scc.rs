//! Strongly connected components (iterative Tarjan, O(V + E)).

use crate::graph::{DirectedGraph, NodeId};

pub struct Sccs {
    /// `comp_of[v]` = index into `components` of the component containing `v`
    /// (`usize::MAX` for nodes excluded by a restricted search).
    pub comp_of: Vec<usize>,
    /// Each component lists its nodes in ascending order.
    pub components: Vec<Vec<NodeId>>,
}

impl Sccs {
    /// Components that can contain a cycle: more than one node, or a single node
    /// with a self-loop.
    pub fn cyclic_components<'a, G: DirectedGraph>(&'a self, g: &'a G) -> impl Iterator<Item = &'a Vec<NodeId>> {
        self.components
            .iter()
            .filter(move |c| c.len() > 1 || g.has_edge(c[0], c[0]))
    }
}

/// Tarjan's algorithm with an explicit call stack (no recursion).
pub fn tarjan_scc<G: DirectedGraph>(g: &G) -> Sccs {
    tarjan_scc_restricted(g, |_| true)
}

/// Strongly connected components of the subgraph induced by the nodes accepted by
/// `allowed`. Nodes that are not allowed belong to no component (their `comp_of`
/// entry is `usize::MAX`).
pub fn tarjan_scc_restricted<G: DirectedGraph, F: Fn(NodeId) -> bool>(g: &G, allowed: F) -> Sccs {
    const UNVISITED: usize = usize::MAX;
    let n = g.node_count();
    let mut index = vec![UNVISITED; n];
    let mut low = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut comp_of = vec![UNVISITED; n];
    let mut components: Vec<Vec<NodeId>> = Vec::new();

    let mut counter = 0usize;
    let mut stack: Vec<NodeId> = Vec::new(); // Tarjan's node stack
    let mut call: Vec<(NodeId, usize)> = Vec::new(); // (node, next successor index)

    for root in 0..n {
        if !allowed(root) || index[root] != UNVISITED {
            continue;
        }
        index[root] = counter;
        low[root] = counter;
        counter += 1;
        stack.push(root);
        on_stack[root] = true;
        call.push((root, 0));

        while let Some(&(v, i)) = call.last() {
            let succ = g.successors(v);
            if i < succ.len() {
                call.last_mut().unwrap().1 += 1;
                let w = succ[i];
                if !allowed(w) {
                    continue;
                }
                if index[w] == UNVISITED {
                    index[w] = counter;
                    low[w] = counter;
                    counter += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    call.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                call.pop();
                if low[v] == index[v] {
                    let id = components.len();
                    let mut comp = Vec::new();
                    loop {
                        let w = stack.pop().unwrap();
                        on_stack[w] = false;
                        comp_of[w] = id;
                        comp.push(w);
                        if w == v {
                            break;
                        }
                    }
                    comp.sort_unstable();
                    components.push(comp);
                }
                if let Some(&(parent, _)) = call.last() {
                    low[parent] = low[parent].min(low[v]);
                }
            }
        }
    }
    Sccs { comp_of, components }
}
