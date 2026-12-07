//! Integration tests. Structured graphs have known answers; random graphs are
//! cross-checked against slow but obviously-correct brute-force implementations.

use digraph_analysis::cycles::*;
use digraph_analysis::generate::*;
use digraph_analysis::parse::{parse_graph, write_graph, ParseError};
use digraph_analysis::report::{analyze_and_report, ReportOptions};
use digraph_analysis::scc::tarjan_scc;
use digraph_analysis::schedule::*;
use digraph_analysis::{AdjListGraph, DirectedGraph, Edge, EditableGraph, NodeId};
use std::collections::BTreeSet;

// ----------------------------------------------------------------------------
// Brute-force references
// ----------------------------------------------------------------------------

/// All simple cycles, each rotated to start at its smallest node: plain DFS from every
/// start node that only visits larger nodes.
fn brute_cycles<G: DirectedGraph>(g: &G) -> BTreeSet<Vec<NodeId>> {
    fn dfs<G: DirectedGraph>(g: &G, s: NodeId, path: &mut Vec<NodeId>, on: &mut Vec<bool>, out: &mut BTreeSet<Vec<NodeId>>) {
        let v = *path.last().unwrap();
        for &w in g.successors(v) {
            if w == s {
                out.insert(path.clone());
            } else if w > s && !on[w] {
                on[w] = true;
                path.push(w);
                dfs(g, s, path, on, out);
                path.pop();
                on[w] = false;
            }
        }
    }
    let mut out = BTreeSet::new();
    for s in g.nodes() {
        let mut on = vec![false; g.node_count()];
        on[s] = true;
        dfs(g, s, &mut vec![s], &mut on, &mut out);
    }
    out
}

/// Transitive closure by repeated relaxation: reach[u] = nodes reachable via >= 1 edge.
fn brute_reach<G: DirectedGraph>(g: &G) -> Vec<BTreeSet<NodeId>> {
    let n = g.node_count();
    let mut reach: Vec<BTreeSet<NodeId>> = (0..n).map(|u| g.successors(u).iter().copied().collect()).collect();
    loop {
        let mut changed = false;
        for u in 0..n {
            let mut add = BTreeSet::new();
            for &v in &reach[u] {
                add.extend(reach[v].iter().copied());
            }
            for x in add {
                changed |= reach[u].insert(x);
            }
        }
        if !changed {
            return reach;
        }
    }
}

/// Checks every property a refresh schedule must have on the DAG `g`.
fn check_schedule<G: DirectedGraph>(g: &G, s: &RefreshSchedule, reach: &BTreeSet<NodeId>) {
    // exactly the reachable nodes, each once
    let all = s.affected_nodes();
    assert_eq!(all.len(), s.affected(), "node listed twice");
    assert_eq!(all.into_iter().collect::<BTreeSet<_>>(), *reach, "source {}", s.source);
    assert!(s.rounds.iter().all(|r| !r.is_empty()));

    let mut round_of = vec![usize::MAX; g.node_count()];
    round_of[s.source] = 0;
    for (k, r) in s.rounds.iter().enumerate() {
        for &v in r {
            round_of[v] = k + 1;
        }
    }
    // every dependency edge goes to a strictly later round
    for u in std::iter::once(s.source).chain(reach.iter().copied()) {
        for &v in g.successors(u) {
            assert!(round_of[v] > round_of[u], "edge {u}->{v} not respected (source {})", s.source);
        }
    }
    // tightness (longest path): each node has a predecessor in the previous round
    for (k, r) in s.rounds.iter().enumerate() {
        for &v in r {
            let prev = k; // round index k+1 -> previous round k (0 = source)
            let ok = std::iter::once(s.source)
                .chain(reach.iter().copied())
                .any(|u| g.has_edge(u, v) && round_of[u] == prev);
            assert!(ok, "node {v} is scheduled later than necessary (source {})", s.source);
        }
    }
}

// ----------------------------------------------------------------------------
// Parsing
// ----------------------------------------------------------------------------

#[test]
fn parses_the_assignment_example() {
    let p = parse_graph("5 4\n0 1\n1 2\n2 0\n3 3\n").unwrap();
    let g = &p.graph;
    assert_eq!((g.node_count(), g.edge_count()), (5, 4));
    assert_eq!(g.self_loop_nodes(), vec![3]);
    assert_eq!(g.isolated_nodes(), vec![4]);
    let cycles = enumerate_simple_cycles(g, None).cycles;
    assert_eq!(cycles, vec![vec![3], vec![0, 1, 2]]);
}

#[test]
fn parser_tolerates_blank_lines_and_rejects_bad_input() {
    assert!(parse_graph("2 1\n\n0 1\n\n").is_ok());
    assert!(matches!(parse_graph(""), Err(ParseError::MissingHeader)));
    assert!(matches!(parse_graph("x y\n"), Err(ParseError::BadHeader(_))));
    assert!(matches!(parse_graph("2 1\n0\n"), Err(ParseError::BadEdgeLine { .. })));
    assert!(matches!(parse_graph("2 1\n0 5\n"), Err(ParseError::NodeOutOfRange { node: 5, .. })));
    assert!(matches!(parse_graph("2 2\n0 1\n"), Err(ParseError::EdgeCountMismatch { declared: 2, found: 1 })));
    let dup = parse_graph("2 2\n0 1\n0 1\n").unwrap();
    assert_eq!((dup.graph.edge_count(), dup.duplicate_edges), (1, 1));
}

#[test]
fn write_then_parse_round_trips() {
    let g = random_digraph(60, 150, 7, true);
    let mut buf = Vec::new();
    write_graph(&g, &mut buf).unwrap();
    let back = parse_graph(std::str::from_utf8(&buf).unwrap()).unwrap();
    assert_eq!(back.graph, g);
}

// ----------------------------------------------------------------------------
// Structured graphs with known answers
// ----------------------------------------------------------------------------

#[test]
fn acyclic_structures_have_no_cycles() {
    let graphs: Vec<(&str, AdjListGraph)> = vec![
        ("path", path(80)),
        ("complete-dag", complete_dag(50)),
        ("layered", layered_dag(8, 7)),
        ("tree", out_tree(100, 3)),
        ("grid", grid_dag(9, 9)),
        ("skip-chain", skip_chain(60)),
        ("random-dag", random_dag(120, 600, 3)),
    ];
    for (name, g) in graphs {
        assert!(!has_cycle(&g), "{name}");
        assert!(find_cycle(&g).is_none(), "{name}");
        let e = enumerate_simple_cycles(&g, None);
        assert!(e.cycles.is_empty() && !e.truncated, "{name}");
        assert!(choose_edges_to_break(&g, &e.cycles).is_empty(), "{name}");
        assert!(all_schedules(&g).is_ok(), "{name}");
    }
}

#[test]
fn ring_has_exactly_one_cycle() {
    let g = ring(60);
    assert!(has_cycle(&g));
    let e = enumerate_simple_cycles(&g, None);
    assert_eq!(e.cycles, vec![(0..60).collect::<Vec<_>>()]);
    let removed = choose_edges_to_break(&g, &e.cycles);
    assert_eq!(removed.len(), 1);
    assert!(!has_cycle(&AdjListGraph::without_edges(&g, &removed)));
    assert_eq!(all_schedules(&g), Err(NotAcyclic { source: 0 }));
}

#[test]
fn disjoint_rings_count() {
    let g = disjoint_rings(6, 10);
    assert_eq!(g.node_count(), 60);
    let e = enumerate_simple_cycles(&g, None);
    assert_eq!(e.cycles.len(), 6);
    assert_eq!(tarjan_scc(&g).cyclic_components(&g).count(), 6);
    assert_eq!(choose_edges_to_break(&g, &e.cycles).len(), 6);
}

/// Number of simple cycles in the complete digraph on `n` nodes (no self-loops):
/// the sum over cycle lengths k of C(n,k) * (k-1)!.
fn complete_digraph_cycles(n: u64) -> u64 {
    let mut total = 0;
    for k in 2..=n {
        let mut c = 1u64; // C(n,k)
        for i in 0..k {
            c = c * (n - i) / (i + 1);
        }
        let fact: u64 = (1..k).product();
        total += c * fact;
    }
    total
}

#[test]
fn complete_digraph_cycle_count_matches_formula() {
    assert_eq!(complete_digraph_cycles(4), 20); // 6 + 8 + 6
    for n in 2..=7usize {
        let g = complete_digraph(n);
        let e = enumerate_simple_cycles(&g, None);
        assert_eq!(e.cycles.len() as u64, complete_digraph_cycles(n as u64), "n = {n}");
    }
}

#[test]
fn self_loops_and_two_cycles_are_cycles() {
    let g = AdjListGraph::from_edges(4, [(1, 1), (2, 3), (3, 2)]);
    assert_eq!(enumerate_simple_cycles(&g, None).cycles, vec![vec![1], vec![2, 3]]);
    assert!(has_cycle(&AdjListGraph::from_edges(3, [(1, 1)])));
    let removed = choose_edges_to_break(&g, &enumerate_simple_cycles(&g, None).cycles);
    assert_eq!(removed.len(), 2);
}

#[test]
fn cycle_limit_truncates_but_graph_still_becomes_a_dag() {
    let g = complete_digraph(7);
    let total = complete_digraph_cycles(7) as usize; // 2365
    let e = enumerate_simple_cycles(&g, Some(10));
    assert_eq!(e.cycles.len(), 10);
    assert!(e.truncated);
    // a limit equal to the true count is not a truncation; one less is
    let exact = enumerate_simple_cycles(&g, Some(total));
    assert_eq!(exact.cycles.len(), total);
    assert!(!exact.truncated);
    let short = enumerate_simple_cycles(&g, Some(total - 1));
    assert_eq!(short.cycles.len(), total - 1);
    assert!(short.truncated);
    // a truncated list must still lead to a DAG (fallback to DFS back edges)
    let removed = choose_edges_to_break(&g, &e.cycles);
    assert!(!has_cycle(&AdjListGraph::without_edges(&g, &removed)));
}

#[test]
fn schedule_uses_longest_path_not_shortest() {
    // 0->1, 0->2, 1->2: node 2 must wait for node 1 although it is adjacent to 0.
    let g = AdjListGraph::from_edges(3, [(0, 1), (0, 2), (1, 2)]);
    let s = Scheduler::new(&g).schedule_for(0).unwrap();
    assert_eq!(s.rounds, vec![vec![1], vec![2]]);

    // complete DAG: from node 0 every node needs its own round
    let g = complete_dag(50);
    let s = Scheduler::new(&g).schedule_for(0).unwrap();
    assert_eq!(s.depth(), 49);
    assert!(s.rounds.iter().all(|r| r.len() == 1));

    // layered DAG: each layer is one parallel round
    let g = layered_dag(5, 6);
    let s = Scheduler::new(&g).schedule_for(0).unwrap();
    assert_eq!(s.depth(), 4);
    assert!(s.rounds.iter().all(|r| r.len() == 6));

    // path: n-1 rounds of one node; the last node has nothing to refresh
    let g = path(50);
    let all = all_schedules(&g).unwrap();
    assert_eq!(all[0].depth(), 49);
    assert!(all[49].rounds.is_empty());

    // grid: round k of node (0,0) is the anti-diagonal k
    let g = grid_dag(6, 7);
    let s = Scheduler::new(&g).schedule_for(0).unwrap();
    assert_eq!(s.depth(), 5 + 6);
}

#[test]
fn schedule_rejects_cycle_reachable_from_source_only() {
    // 0 -> 1 -> 2 -> 1 (cycle reachable from 0 and 1), node 3 is unrelated and fine.
    let g = AdjListGraph::from_edges(4, [(0, 1), (1, 2), (2, 1)]);
    let mut s = Scheduler::new(&g);
    assert!(s.schedule_for(0).is_err());
    assert!(s.schedule_for(1).is_err()); // source on the cycle itself
    assert!(s.schedule_for(3).unwrap().rounds.is_empty());
    let g = AdjListGraph::from_edges(2, [(0, 0)]);
    assert!(Scheduler::new(&g).schedule_for(0).is_err()); // self-loop
}

// ----------------------------------------------------------------------------
// Randomised cross-checks
// ----------------------------------------------------------------------------

#[test]
fn random_graphs_cycles_match_brute_force() {
    let mut rng = Rng::new(2024);
    for seed in 0..400u64 {
        let n = 2 + rng.below(8); // 2..=9 nodes
        let loops = rng.below(2) == 0;
        let max = if loops { n * n } else { n * (n - 1) };
        let m = rng.below(max.min(3 * n) + 1);
        let g = random_digraph(n, m, seed, loops);
        let expected = brute_cycles(&g);

        let found = enumerate_simple_cycles(&g, None);
        let got: BTreeSet<_> = found.cycles.iter().cloned().collect();
        assert_eq!(got.len(), found.cycles.len(), "duplicate cycle reported (seed {seed})");
        assert_eq!(got, expected, "seed {seed}, n {n}, m {m}");
        assert_eq!(has_cycle(&g), !expected.is_empty(), "seed {seed}");
        assert_eq!(find_cycle(&g).is_some(), !expected.is_empty(), "seed {seed}");

        // a cycle returned by the DFS check is a genuine cycle
        if let Some(c) = find_cycle(&g) {
            assert!(cycle_edges(&c).all(|(u, v)| g.has_edge(u, v)), "seed {seed}");
        }
        // breaking cycles: subset of real edges, at most one per cycle, result acyclic
        let removed = choose_edges_to_break(&g, &found.cycles);
        assert!(removed.iter().all(|&(u, v)| g.has_edge(u, v)));
        assert!(removed.len() <= found.cycles.len());
        assert!(!has_cycle(&AdjListGraph::without_edges(&g, &removed)), "seed {seed}");
    }
}

#[test]
fn random_graphs_cycle_edges_are_edges_and_cycles_are_simple() {
    for seed in 0..30u64 {
        let g = random_digraph(25, 60, seed, true);
        for c in enumerate_simple_cycles(&g, Some(5000)).cycles {
            let distinct: BTreeSet<_> = c.iter().collect();
            assert_eq!(distinct.len(), c.len());
            assert_eq!(c[0], *c.iter().min().unwrap());
            assert!(cycle_edges(&c).all(|(u, v)| g.has_edge(u, v)));
        }
    }
}

#[test]
fn random_dag_schedules_match_brute_force() {
    for seed in 0..60u64 {
        let n = 5 + (seed as usize % 20);
        let m = (n * (n - 1) / 2).min(2 * n + seed as usize % 7);
        let g = random_dag(n, m, seed);
        let reach = brute_reach(&g);
        let all = all_schedules(&g).unwrap();
        assert_eq!(all.len(), n);
        for (x, s) in all.iter().enumerate() {
            assert_eq!(s.source, x);
            check_schedule(&g, s, &reach[x]);
        }
    }
}

#[test]
fn cyclic_random_graph_becomes_schedulable_after_breaking() {
    for seed in 0..40u64 {
        let g = random_digraph(30, 70, seed, true);
        let e = enumerate_simple_cycles(&g, None);
        let removed = choose_edges_to_break(&g, &e.cycles);
        let dag = AdjListGraph::without_edges(&g, &removed);
        let reach = brute_reach(&dag);
        let all = all_schedules(&dag).unwrap();
        for (x, s) in all.iter().enumerate() {
            check_schedule(&dag, s, &reach[x]);
        }
        // reachable_from agrees with the closure too
        for x in dag.nodes() {
            assert_eq!(reachable_from(&dag, x).into_iter().collect::<BTreeSet<_>>(), reach[x]);
        }
    }
}

#[test]
fn scc_partitions_nodes_and_matches_mutual_reachability() {
    for seed in 0..60u64 {
        let g = random_digraph(14, 22, seed, true);
        let reach = brute_reach(&g);
        let sccs = tarjan_scc(&g);
        let total: usize = sccs.components.iter().map(Vec::len).sum();
        assert_eq!(total, g.node_count());
        for u in g.nodes() {
            for v in g.nodes() {
                let mutual = u == v || (reach[u].contains(&v) && reach[v].contains(&u));
                assert_eq!(sccs.comp_of[u] == sccs.comp_of[v], mutual, "seed {seed}: {u} {v}");
            }
        }
    }
}

// ----------------------------------------------------------------------------
// Scale / robustness
// ----------------------------------------------------------------------------

#[test]
fn very_deep_graphs_do_not_overflow_the_stack() {
    let n = 300_000;
    let g = path(n);
    assert!(!has_cycle(&g));
    assert_eq!(tarjan_scc(&g).components.len(), n);
    let r = ring(n);
    assert_eq!(find_cycle(&r).unwrap().len(), n);
    let e = enumerate_simple_cycles(&r, None);
    assert_eq!(e.cycles.len(), 1);
    assert_eq!(e.cycles[0].len(), n);
    let s = Scheduler::new(&g).schedule_for(0).unwrap();
    assert_eq!(s.depth(), n - 1);
}

#[test]
fn large_random_dag_all_schedules() {
    let g = random_dag(400, 1500, 99);
    assert!(!has_cycle(&g));
    let all = all_schedules(&g).unwrap();
    let reach = brute_reach(&g);
    for s in all.iter().step_by(37) {
        check_schedule(&g, s, &reach[s.source]);
    }
}

#[test]
fn generated_graphs_meet_the_assignment_size_floor() {
    // >= 50 nodes and >= 40 edges, with and without cycles
    let gs = [
        path(60),
        ring(60),
        disjoint_rings(6, 10),
        out_tree(60, 2),
        grid_dag(8, 8),
        random_digraph(60, 90, 1, true),
        random_dag(60, 90, 1),
    ];
    for g in &gs {
        assert!(g.node_count() >= 50 && g.edge_count() >= 40);
    }
}

#[test]
fn report_runs_and_is_consistent() {
    let g = random_digraph(50, 80, 5, true);
    let mut buf = Vec::new();
    let r = analyze_and_report(&g, "test", 80, 0, &ReportOptions::default(), &mut buf).unwrap();
    assert_eq!(r.had_cycle, has_cycle(&g));
    assert!(!has_cycle(&r.dag));
    assert_eq!(r.schedules.len(), 50);
    let text = String::from_utf8(buf).unwrap();
    assert!(text.contains("PART 2: CYCLE DETECTION") && text.contains("PART 3: REFRESH SCHEDULES"));
    let _: &[Edge] = &r.removed_edges;
    let mut e2 = AdjListGraph::new(3);
    assert!(e2.add_edge(0, 1) && !e2.add_edge(0, 1) && e2.remove_edge(0, 1) && !e2.remove_edge(0, 1));
}
