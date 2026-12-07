//! Directed-graph ("digraph") dependency analyses.
//!
//! Module overview
//! ---------------
//! * [`graph`]: the [`graph::DirectedGraph`] / [`graph::EditableGraph`] traits and the
//!   adjacency-list implementation [`graph::AdjListGraph`].
//! * [`parse`]: reading / writing the `N M` + edge-list text format.
//! * [`scc`]: iterative Tarjan strongly-connected components.
//! * [`cycles`]: cycle detection (DFS), enumeration of *all* simple cycles
//!   (Johnson's algorithm) and cycle breaking.
//! * [`schedule`]: per-node reachability and parallel refresh schedules on a DAG.
//! * [`generate`]: structured and random graph generators (std-only PRNG).
//! * [`report`]: the human-readable report printed by the command line program.
//!
//! Every algorithm is generic over `G: DirectedGraph`, so it can be reused with any
//! graph representation that can hand out a node's successors as a slice.
//! All traversals are iterative (explicit stacks), so very deep graphs cannot
//! overflow the call stack.

pub mod cycles;
pub mod generate;
pub mod graph;
pub mod parse;
pub mod report;
pub mod scc;
pub mod schedule;

pub use graph::{AdjListGraph, Cycle, DirectedGraph, Edge, EditableGraph, NodeId};
