# Part 3 – Evaluation on the provided graphs

Output of `cargo run --release -- <file>` for the two graphs supplied with Assignment 6, reproduced
verbatim. The same text is in `output/provided/`
(regenerate with `scripts/run_all.sh`).

Behaviour for the refresh schedule: both graphs contain cycles, so the program (1) reports every
simple cycle, (2) deletes edges until no cycle is left, never more than one deleted edge per cycle,
and (3) computes the refresh schedule of every node on the resulting DAG. An edge `u -> v` means
"`v` depends on `u`"; a schedule lists, in steps whose nodes can run in parallel, the nodes to refresh
when the given node changes. Run times were about 0.1 ms (graph 1) and 1 ms (graph 2).

## 1. graph1_simple_50.txt

```text
========================================================================
DIGRAPH ANALYSIS: graph1_simple_50.txt
========================================================================

SUMMARY
-------
  Graph        : 50 nodes, 65 edges (1 self-loop, 2 isolated nodes)
  Cycles       : YES - 5 simple cycles found
  Fix          : deleted 4 edges to make the graph acyclic (see Part 2)
  Schedules    : one per node (50 in total); 11 have no dependents
  Biggest      : a change to node 2 triggers 32 refreshes
  Longest      : a change to node 0 takes 11 steps in a row

Contents: Part 1 graph facts | Part 2 cycle detection | Part 3 refresh schedules

========================================================================
PART 1: THE GRAPH
========================================================================
Nodes                : 50
Edges                : 65 (header declared 65; 0 duplicate edge line(s) merged)
Self-loops           : 1 [40]
Isolated nodes       : 2 [48 49]
Two-way node pairs   : 1 (edges present in both directions)

========================================================================
PART 2: CYCLE DETECTION
========================================================================
Depth-first check    : the graph CONTAINS a cycle (not a DAG), e.g. 12 -> 18 -> 10 -> 12
Strongly connected components containing a cycle: 4 (sizes [4, 4, 2, 1])
Simple cycles found  : 5
Cycle lengths        : 1 of length 1, 1 of length 2, 2 of length 3, 1 of length 4

All simple cycles (each listed starting from its smallest node):
  cycle   1 (length  1): 40 -> 40
  cycle   2 (length  2): 22 -> 26 -> 22
  cycle   3 (length  3): 10 -> 12 -> 18 -> 10
  cycle   4 (length  3): 10 -> 14 -> 18 -> 10
  cycle   5 (length  4): 30 -> 33 -> 36 -> 38 -> 30

Breaking the cycles before scheduling:
  Policy (greedy): repeatedly delete the edge that lies on the most cycles not
  yet broken, so at most one edge is deleted per cycle. Deleted 4 edges:
    18 -> 10                 breaks cycles 3, 4
    22 -> 26                 breaks cycle  2
    30 -> 33                 breaks cycle  5
    40 -> 40 (self-loop)     breaks cycle  1
  Remaining graph: 50 nodes, 61 edges, acyclic = true

========================================================================
PART 3: REFRESH SCHEDULES (computed on the acyclic graph from Part 2)
========================================================================
How to read this:
  - Edge u -> v means v depends on u, so v must be refreshed when u changes.
  - For each node, the table lists every node to refresh, step by step.
  - Nodes in the same step do not depend on each other: refresh them in parallel.
  - A step starts only after the previous step has finished.

Node 0 changes -> refresh 22 nodes in 11 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 5                                          |
  |    2 |     1 | 11                                         |
  |    3 |     1 | 12                                         |
  |    4 |     2 | 18, 19                                     |
  |    5 |     3 | 20, 21, 22                                 |
  |    6 |     3 | 24, 25, 27                                 |
  |    7 |     3 | 28, 29, 31                                 |
  |    8 |     3 | 32, 34, 35                                 |
  |    9 |     2 | 36, 39                                     |
  |   10 |     1 | 38                                         |
  |   11 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 1 changes -> refresh 31 nodes in 11 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 6, 7                                       |
  |    2 |     2 | 8, 9                                       |
  |    3 |     4 | 12, 13, 14, 15                             |
  |    4 |     4 | 16, 17, 18, 19                             |
  |    5 |     3 | 20, 21, 23                                 |
  |    6 |     4 | 24, 25, 26, 27                             |
  |    7 |     4 | 22, 28, 29, 31                             |
  |    8 |     3 | 32, 34, 35                                 |
  |    9 |     2 | 36, 39                                     |
  |   10 |     1 | 38                                         |
  |   11 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 2 changes -> refresh 32 nodes in 11 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 4, 7                                       |
  |    2 |     3 | 8, 9, 10                                   |
  |    3 |     4 | 12, 13, 14, 15                             |
  |    4 |     4 | 16, 17, 18, 19                             |
  |    5 |     3 | 20, 21, 23                                 |
  |    6 |     4 | 24, 25, 26, 27                             |
  |    7 |     4 | 22, 28, 29, 31                             |
  |    8 |     3 | 32, 34, 35                                 |
  |    9 |     2 | 36, 39                                     |
  |   10 |     1 | 38                                         |
  |   11 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 3 changes -> refresh 16 nodes in 11 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 6                                          |
  |    2 |     1 | 9                                          |
  |    3 |     2 | 13, 15                                     |
  |    4 |     2 | 16, 17                                     |
  |    5 |     1 | 23                                         |
  |    6 |     1 | 26                                         |
  |    7 |     2 | 22, 29                                     |
  |    8 |     2 | 34, 35                                     |
  |    9 |     1 | 36                                         |
  |   10 |     1 | 38                                         |
  |   11 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 4 changes -> refresh 25 nodes in 10 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 10                                         |
  |    2 |     2 | 12, 14                                     |
  |    3 |     3 | 17, 18, 19                                 |
  |    4 |     3 | 20, 21, 23                                 |
  |    5 |     4 | 24, 25, 26, 27                             |
  |    6 |     4 | 22, 28, 29, 31                             |
  |    7 |     3 | 32, 34, 35                                 |
  |    8 |     2 | 36, 39                                     |
  |    9 |     1 | 38                                         |
  |   10 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 5 changes -> refresh 21 nodes in 10 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 11                                         |
  |    2 |     1 | 12                                         |
  |    3 |     2 | 18, 19                                     |
  |    4 |     3 | 20, 21, 22                                 |
  |    5 |     3 | 24, 25, 27                                 |
  |    6 |     3 | 28, 29, 31                                 |
  |    7 |     3 | 32, 34, 35                                 |
  |    8 |     2 | 36, 39                                     |
  |    9 |     1 | 38                                         |
  |   10 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 6 changes -> refresh 15 nodes in 10 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 9                                          |
  |    2 |     2 | 13, 15                                     |
  |    3 |     2 | 16, 17                                     |
  |    4 |     1 | 23                                         |
  |    5 |     1 | 26                                         |
  |    6 |     2 | 22, 29                                     |
  |    7 |     2 | 34, 35                                     |
  |    8 |     1 | 36                                         |
  |    9 |     1 | 38                                         |
  |   10 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 7 changes -> refresh 29 nodes in 10 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 8, 9                                       |
  |    2 |     4 | 12, 13, 14, 15                             |
  |    3 |     4 | 16, 17, 18, 19                             |
  |    4 |     3 | 20, 21, 23                                 |
  |    5 |     4 | 24, 25, 26, 27                             |
  |    6 |     4 | 22, 28, 29, 31                             |
  |    7 |     3 | 32, 34, 35                                 |
  |    8 |     2 | 36, 39                                     |
  |    9 |     1 | 38                                         |
  |   10 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 8 changes -> refresh 24 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 12, 14                                     |
  |    2 |     3 | 17, 18, 19                                 |
  |    3 |     3 | 20, 21, 23                                 |
  |    4 |     4 | 24, 25, 26, 27                             |
  |    5 |     4 | 22, 28, 29, 31                             |
  |    6 |     3 | 32, 34, 35                                 |
  |    7 |     2 | 36, 39                                     |
  |    8 |     1 | 38                                         |
  |    9 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 9 changes -> refresh 14 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 13, 15                                     |
  |    2 |     2 | 16, 17                                     |
  |    3 |     1 | 23                                         |
  |    4 |     1 | 26                                         |
  |    5 |     2 | 22, 29                                     |
  |    6 |     2 | 34, 35                                     |
  |    7 |     1 | 36                                         |
  |    8 |     1 | 38                                         |
  |    9 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 10 changes -> refresh 24 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 12, 14                                     |
  |    2 |     3 | 17, 18, 19                                 |
  |    3 |     3 | 20, 21, 23                                 |
  |    4 |     4 | 24, 25, 26, 27                             |
  |    5 |     4 | 22, 28, 29, 31                             |
  |    6 |     3 | 32, 34, 35                                 |
  |    7 |     2 | 36, 39                                     |
  |    8 |     1 | 38                                         |
  |    9 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 11 changes -> refresh 20 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 12                                         |
  |    2 |     2 | 18, 19                                     |
  |    3 |     3 | 20, 21, 22                                 |
  |    4 |     3 | 24, 25, 27                                 |
  |    5 |     3 | 28, 29, 31                                 |
  |    6 |     3 | 32, 34, 35                                 |
  |    7 |     2 | 36, 39                                     |
  |    8 |     1 | 38                                         |
  |    9 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 12 changes -> refresh 19 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 18, 19                                     |
  |    2 |     3 | 20, 21, 22                                 |
  |    3 |     3 | 24, 25, 27                                 |
  |    4 |     3 | 28, 29, 31                                 |
  |    5 |     3 | 32, 34, 35                                 |
  |    6 |     2 | 36, 39                                     |
  |    7 |     1 | 38                                         |
  |    8 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 13 changes -> nothing depends on it, nothing to refresh

Node 14 changes -> refresh 17 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 17, 18                                     |
  |    2 |     2 | 20, 23                                     |
  |    3 |     2 | 25, 26                                     |
  |    4 |     3 | 22, 28, 29                                 |
  |    5 |     3 | 32, 34, 35                                 |
  |    6 |     2 | 36, 39                                     |
  |    7 |     1 | 38                                         |
  |    8 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 15 changes -> refresh 12 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 16, 17                                     |
  |    2 |     1 | 23                                         |
  |    3 |     1 | 26                                         |
  |    4 |     2 | 22, 29                                     |
  |    5 |     2 | 34, 35                                     |
  |    6 |     1 | 36                                         |
  |    7 |     1 | 38                                         |
  |    8 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 16 changes -> refresh 10 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 23                                         |
  |    2 |     1 | 26                                         |
  |    3 |     2 | 22, 29                                     |
  |    4 |     2 | 34, 35                                     |
  |    5 |     1 | 36                                         |
  |    6 |     1 | 38                                         |
  |    7 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 17 changes -> refresh 10 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 23                                         |
  |    2 |     1 | 26                                         |
  |    3 |     2 | 22, 29                                     |
  |    4 |     2 | 34, 35                                     |
  |    5 |     1 | 36                                         |
  |    6 |     1 | 38                                         |
  |    7 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 18 changes -> refresh 12 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 20                                         |
  |    2 |     1 | 25                                         |
  |    3 |     2 | 28, 29                                     |
  |    4 |     3 | 32, 34, 35                                 |
  |    5 |     2 | 36, 39                                     |
  |    6 |     1 | 38                                         |
  |    7 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 19 changes -> refresh 9 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 21, 22                                     |
  |    2 |     2 | 24, 27                                     |
  |    3 |     1 | 31                                         |
  |    4 |     1 | 35                                         |
  |    5 |     1 | 38                                         |
  |    6 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 20 changes -> refresh 11 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 25                                         |
  |    2 |     2 | 28, 29                                     |
  |    3 |     3 | 32, 34, 35                                 |
  |    4 |     2 | 36, 39                                     |
  |    5 |     1 | 38                                         |
  |    6 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 21 changes -> refresh 7 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 24, 27                                     |
  |    2 |     1 | 31                                         |
  |    3 |     1 | 35                                         |
  |    4 |     1 | 38                                         |
  |    5 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 22 changes -> nothing depends on it, nothing to refresh

Node 23 changes -> refresh 9 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 26                                         |
  |    2 |     2 | 22, 29                                     |
  |    3 |     2 | 34, 35                                     |
  |    4 |     1 | 36                                         |
  |    5 |     1 | 38                                         |
  |    6 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 24 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 30                                         |
  +------+-------+--------------------------------------------+

Node 25 changes -> refresh 10 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 28, 29                                     |
  |    2 |     3 | 32, 34, 35                                 |
  |    3 |     2 | 36, 39                                     |
  |    4 |     1 | 38                                         |
  |    5 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 26 changes -> refresh 8 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 22, 29                                     |
  |    2 |     2 | 34, 35                                     |
  |    3 |     1 | 36                                         |
  |    4 |     1 | 38                                         |
  |    5 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 27 changes -> refresh 5 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 31                                         |
  |    2 |     1 | 35                                         |
  |    3 |     1 | 38                                         |
  |    4 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 28 changes -> refresh 7 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 32, 34                                     |
  |    2 |     2 | 36, 39                                     |
  |    3 |     1 | 38                                         |
  |    4 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 29 changes -> refresh 6 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 34, 35                                     |
  |    2 |     1 | 36                                         |
  |    3 |     1 | 38                                         |
  |    4 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 30 changes -> nothing depends on it, nothing to refresh

Node 31 changes -> refresh 4 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 35                                         |
  |    2 |     1 | 38                                         |
  |    3 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 32 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 39                                         |
  +------+-------+--------------------------------------------+

Node 33 changes -> refresh 9 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 36, 37, 39                                 |
  |    2 |     4 | 38, 40, 42, 43                             |
  |    3 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 34 changes -> refresh 4 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 36                                         |
  |    2 |     1 | 38                                         |
  |    3 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 35 changes -> refresh 3 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 38                                         |
  |    2 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 36 changes -> refresh 3 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 38                                         |
  |    2 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 37 changes -> refresh 3 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 40, 42, 43                                 |
  +------+-------+--------------------------------------------+

Node 38 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 30, 41                                     |
  +------+-------+--------------------------------------------+

Node 39 changes -> nothing depends on it, nothing to refresh

Node 40 changes -> nothing depends on it, nothing to refresh

Node 41 changes -> nothing depends on it, nothing to refresh

Node 42 changes -> nothing depends on it, nothing to refresh

Node 43 changes -> nothing depends on it, nothing to refresh

Node 44 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 45                                         |
  |    2 |     1 | 46                                         |
  |    3 |     1 | 47                                         |
  +------+-------+--------------------------------------------+

Node 45 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 46                                         |
  |    2 |     1 | 47                                         |
  +------+-------+--------------------------------------------+

Node 46 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 47                                         |
  +------+-------+--------------------------------------------+

Node 47 changes -> nothing depends on it, nothing to refresh

Node 48 changes -> nothing depends on it, nothing to refresh

Node 49 changes -> nothing depends on it, nothing to refresh

Schedule statistics:
  nodes with no dependents       : 11
  largest refresh set            : node 2 refreshes 32 node(s)
  longest dependency chain       : node 0 needs 11 sequential step(s)
  widest parallel step           : 4 nodes at once (change of node 1)
  total (node -> dependent) pairs: 461  (= edges of the transitive closure)
```

## 2. graph2_complex_300.txt

```text
========================================================================
DIGRAPH ANALYSIS: graph2_complex_300.txt
========================================================================

SUMMARY
-------
  Graph        : 300 nodes, 492 edges (4 self-loops, 9 isolated nodes)
  Cycles       : YES - 26 simple cycles found
  Fix          : deleted 19 edges to make the graph acyclic (see Part 2)
  Schedules    : one per node (300 in total); 72 have no dependents
  Biggest      : a change to node 1 triggers 171 refreshes
  Longest      : a change to node 263 takes 26 steps in a row

Contents: Part 1 graph facts | Part 2 cycle detection | Part 3 refresh schedules

========================================================================
PART 1: THE GRAPH
========================================================================
Nodes                : 300
Edges                : 492 (header declared 492; 0 duplicate edge line(s) merged)
Self-loops           : 4 [40 77 171 172]
Isolated nodes       : 9 [0 215 231 235 248 249 259 290 291]
Two-way node pairs   : 6 (edges present in both directions)

========================================================================
PART 2: CYCLE DETECTION
========================================================================
Depth-first check    : the graph CONTAINS a cycle (not a DAG), e.g. 40 -> 40
Strongly connected components containing a cycle: 13 (sizes [27, 12, 9, 8, 8, 5, 4, 3, 2, 1, 1, 1, 1])
Simple cycles found  : 26
Cycle lengths        : 4 of length 1, 6 of length 2, 4 of length 3, 3 of length 4, 1 of length 5, 2 of length 6, 1 of length 7, 1 of length 8, 1 of length 9, 1 of length 12, 1 of length 23, 1 of length 27

All simple cycles (each listed starting from its smallest node):
  cycle   1 (length  1): 40 -> 40
  cycle   2 (length  1): 77 -> 77
  cycle   3 (length  1): 171 -> 171
  cycle   4 (length  1): 172 -> 172
  cycle   5 (length  2): 122 -> 123 -> 122
  cycle   6 (length  2): 131 -> 132 -> 131
  cycle   7 (length  2): 144 -> 145 -> 144
  cycle   8 (length  2): 147 -> 148 -> 147
  cycle   9 (length  2): 151 -> 152 -> 151
  cycle  10 (length  2): 270 -> 275 -> 270
  cycle  11 (length  3): 132 -> 133 -> 134 -> 132
  cycle  12 (length  3): 141 -> 142 -> 143 -> 141
  cycle  13 (length  3): 148 -> 149 -> 150 -> 148
  cycle  14 (length  3): 166 -> 170 -> 169 -> 166
  cycle  15 (length  4): 137 -> 138 -> 139 -> 140 -> 137
  cycle  16 (length  4): 158 -> 159 -> 160 -> 161 -> 158
  cycle  17 (length  4): 166 -> 167 -> 168 -> 169 -> 166
  cycle  18 (length  5): 158 -> 162 -> 163 -> 164 -> 165 -> 158
  cycle  19 (length  6): 146 -> 147 -> 148 -> 149 -> 150 -> 157 -> 146
  cycle  20 (length  6): 270 -> 271 -> 272 -> 273 -> 274 -> 275 -> 270
  cycle  21 (length  7): 120 -> 121 -> 122 -> 124 -> 125 -> 126 -> 127 -> 120
  cycle  22 (length  8): 120 -> 121 -> 122 -> 123 -> 124 -> 125 -> 126 -> 127 -> 120
  cycle  23 (length  9): 128 -> 129 -> 130 -> 131 -> 132 -> 133 -> 134 -> 135 -> 136 -> 128
  cycle  24 (length 12): 146 -> 147 -> 148 -> 149 -> 150 -> 151 -> 152 -> 153 -> 154 -> 155 -> 156 -> 157 -> 146
  cycle  25 (length 23): 262 -> 263 -> 264 -> 265 -> 266 -> 267 -> 268 -> 269 -> 270 -> 275 -> 276 -> 277 -> 278 -> 279 -> 280 -> 281 -> 282 -> 283 -> 284 -> 285 -> 286 -> 287 -> 288 -> 262
  cycle  26 (length 27): 262 -> 263 -> 264 -> 265 -> 266 -> 267 -> 268 -> 269 -> 270 -> 271 -> 272 -> 273 -> 274 -> 275 -> 276 -> 277 -> 278 -> 279 -> 280 -> 281 -> 282 -> 283 -> 284 -> 285 -> 286 -> 287 -> 288 -> 262

Breaking the cycles before scheduling:
  Policy (greedy): repeatedly delete the edge that lies on the most cycles not
  yet broken, so at most one edge is deleted per cycle. Deleted 19 edges:
    40 -> 40 (self-loop)     breaks cycle  1
    77 -> 77 (self-loop)     breaks cycle  2
    120 -> 121               breaks cycles 21, 22
    122 -> 123               breaks cycles 5, 22
    131 -> 132               breaks cycles 6, 23
    132 -> 133               breaks cycles 11, 23
    137 -> 138               breaks cycle  15
    141 -> 142               breaks cycle  12
    144 -> 145               breaks cycle  7
    147 -> 148               breaks cycles 8, 19, 24
    148 -> 149               breaks cycles 13, 19, 24
    151 -> 152               breaks cycles 9, 24
    158 -> 159               breaks cycle  16
    158 -> 162               breaks cycle  18
    169 -> 166               breaks cycles 14, 17
    171 -> 171 (self-loop)   breaks cycle  3
    172 -> 172 (self-loop)   breaks cycle  4
    262 -> 263               breaks cycles 25, 26
    275 -> 270               breaks cycles 10, 20
  Remaining graph: 300 nodes, 473 edges, acyclic = true

========================================================================
PART 3: REFRESH SCHEDULES (computed on the acyclic graph from Part 2)
========================================================================
How to read this:
  - Edge u -> v means v depends on u, so v must be refreshed when u changes.
  - For each node, the table lists every node to refresh, step by step.
  - Nodes in the same step do not depend on each other: refresh them in parallel.
  - A step starts only after the previous step has finished.

Node 0 changes -> nothing depends on it, nothing to refresh

Node 1 changes -> refresh 171 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 10, 18, 19                                               |
  |    2 |     7 | 20, 21, 22, 25, 27, 28, 29                               |
  |    3 |    11 | 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 120              |
  |    4 |    10 | 40, 41, 42, 43, 44, 45, 46, 47, 48, 49                   |
  |    5 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    6 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    7 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    8 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 2 changes -> refresh 171 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 11, 12, 18                                               |
  |    2 |     8 | 20, 21, 22, 23, 24, 25, 26, 29                           |
  |    3 |    10 | 30, 31, 32, 33, 35, 36, 37, 38, 39, 120                  |
  |    4 |    10 | 40, 41, 42, 43, 44, 45, 46, 47, 48, 49                   |
  |    5 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    6 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    7 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    8 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 3 changes -> refresh 148 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 12, 13, 16                                               |
  |    2 |     5 | 21, 24, 26, 27, 29                                       |
  |    3 |     6 | 30, 32, 37, 38, 39, 54                                   |
  |    4 |     5 | 40, 42, 44, 47, 61                                       |
  |    5 |     6 | 51, 56, 57, 58, 59, 75                                   |
  |    6 |     8 | 60, 62, 63, 64, 65, 67, 68, 69                           |
  |    7 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    8 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 4 changes -> refresh 154 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 10, 11, 12, 15                                           |
  |    2 |     6 | 21, 23, 24, 25, 26, 29                                   |
  |    3 |     8 | 30, 32, 36, 37, 38, 39, 54, 120                          |
  |    4 |     6 | 40, 41, 42, 44, 47, 61                                   |
  |    5 |     7 | 51, 53, 56, 57, 58, 59, 75                               |
  |    6 |     8 | 60, 62, 63, 64, 65, 67, 68, 69                           |
  |    7 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    8 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 5 changes -> refresh 150 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 15, 17, 48                                               |
  |    2 |     5 | 21, 25, 26, 52, 128                                      |
  |    3 |     7 | 32, 36, 37, 38, 39, 120, 129                             |
  |    4 |     5 | 40, 41, 44, 47, 130                                      |
  |    5 |     7 | 51, 53, 56, 57, 58, 59, 131                              |
  |    6 |     8 | 60, 62, 63, 64, 65, 67, 68, 69                           |
  |    7 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    8 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 6 changes -> refresh 158 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 14, 16                                                   |
  |    2 |     2 | 22, 24                                                   |
  |    3 |     4 | 30, 31, 33, 35                                           |
  |    4 |    10 | 40, 41, 42, 43, 44, 45, 46, 47, 48, 49                   |
  |    5 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    6 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    7 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    8 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 7 changes -> refresh 156 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 19, 31                                                   |
  |    2 |     4 | 27, 28, 42, 43                                           |
  |    3 |     6 | 34, 36, 37, 38, 39, 55                                   |
  |    4 |     7 | 40, 41, 44, 45, 47, 48, 66                               |
  |    5 |     9 | 51, 52, 53, 54, 56, 57, 58, 59, 128                      |
  |    6 |    10 | 60, 61, 62, 63, 64, 65, 67, 68, 69, 129                  |
  |    7 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    8 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 8 changes -> refresh 162 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 13, 15, 16, 19                                           |
  |    2 |     6 | 24, 25, 26, 27, 28, 29                                   |
  |    3 |     8 | 30, 32, 34, 36, 37, 38, 39, 120                          |
  |    4 |     7 | 40, 41, 42, 44, 45, 47, 48                               |
  |    5 |     9 | 51, 52, 53, 54, 56, 57, 58, 59, 128                      |
  |    6 |    10 | 60, 61, 62, 63, 64, 65, 67, 68, 69, 129                  |
  |    7 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    8 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 9 changes -> refresh 157 nodes in 17 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 14, 17                                                   |
  |    2 |     2 | 21, 22                                                   |
  |    3 |     5 | 31, 33, 35, 37, 39                                       |
  |    4 |     8 | 41, 42, 43, 45, 46, 47, 48, 49                           |
  |    5 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    6 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    7 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    8 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    9 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |   10 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   11 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   12 |     3 | 166, 180, 260                                            |
  |   13 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   14 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   15 |     1 | 169                                                      |
  |   16 |     1 | 200                                                      |
  |   17 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 10 changes -> refresh 5 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 105                                        |
  |    2 |     4 | 111, 114, 118, 119                         |
  +------+-------+--------------------------------------------+

Node 11 changes -> refresh 136 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 23, 29                                                   |
  |    2 |     5 | 32, 38, 39, 54, 59                                       |
  |    3 |     4 | 40, 47, 61, 69                                           |
  |    4 |     3 | 57, 58, 75                                               |
  |    5 |     7 | 60, 62, 63, 64, 65, 67, 68                               |
  |    6 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    7 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 12 changes -> refresh 140 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 21, 24, 26                                               |
  |    2 |     5 | 30, 32, 37, 38, 39                                       |
  |    3 |     4 | 40, 42, 44, 47                                           |
  |    4 |     5 | 51, 56, 57, 58, 59                                       |
  |    5 |     8 | 60, 62, 63, 64, 65, 67, 68, 69                           |
  |    6 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    7 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 13 changes -> refresh 136 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 27, 29                                                   |
  |    2 |     5 | 32, 38, 39, 54, 59                                       |
  |    3 |     4 | 40, 47, 61, 69                                           |
  |    4 |     3 | 57, 58, 75                                               |
  |    5 |     7 | 60, 62, 63, 64, 65, 67, 68                               |
  |    6 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    7 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 14 changes -> refresh 152 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 22                                                       |
  |    2 |     3 | 31, 33, 35                                               |
  |    3 |     8 | 41, 42, 43, 45, 46, 47, 48, 49                           |
  |    4 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    5 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    6 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    7 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 15 changes -> refresh 139 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 25, 26                                                   |
  |    2 |     4 | 32, 36, 38, 120                                          |
  |    3 |     4 | 40, 41, 44, 47                                           |
  |    4 |     6 | 51, 53, 56, 57, 58, 59                                   |
  |    5 |     8 | 60, 62, 63, 64, 65, 67, 68, 69                           |
  |    6 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    7 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 16 changes -> refresh 127 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 24                                                       |
  |    2 |     1 | 30                                                       |
  |    3 |     3 | 40, 42, 44                                               |
  |    4 |     4 | 51, 56, 58, 59                                           |
  |    5 |     6 | 60, 63, 64, 67, 68, 69                                   |
  |    6 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    7 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 17 changes -> refresh 105 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 21                                                       |
  |    2 |     2 | 37, 39                                                   |
  |    3 |     1 | 64                                                       |
  |    4 |     2 | 70, 74                                                   |
  |    5 |     6 | 80, 82, 83, 84, 85, 88                                   |
  |    6 |    10 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 181                  |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 18 changes -> refresh 165 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     5 | 20, 21, 22, 25, 29                                       |
  |    2 |    10 | 30, 31, 32, 33, 35, 36, 37, 38, 39, 120                  |
  |    3 |    10 | 40, 41, 42, 43, 44, 45, 46, 47, 48, 49                   |
  |    4 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    5 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    6 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    7 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 19 changes -> refresh 150 nodes in 16 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 27, 28                                                   |
  |    2 |     5 | 34, 36, 37, 38, 39                                       |
  |    3 |     6 | 40, 41, 44, 45, 47, 48                                   |
  |    4 |     9 | 51, 52, 53, 54, 56, 57, 58, 59, 128                      |
  |    5 |    10 | 60, 61, 62, 63, 64, 65, 67, 68, 69, 129                  |
  |    6 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    7 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    8 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    9 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |   10 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   11 |     3 | 166, 180, 260                                            |
  |   12 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   13 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   14 |     1 | 169                                                      |
  |   15 |     1 | 200                                                      |
  |   16 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 20 changes -> refresh 148 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 30, 33, 36                                               |
  |    2 |     7 | 40, 41, 42, 44, 46, 47, 48                               |
  |    3 |    10 | 50, 51, 52, 53, 54, 56, 57, 58, 59, 128                  |
  |    4 |    10 | 60, 61, 62, 63, 64, 65, 67, 68, 69, 129                  |
  |    5 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    6 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 21 changes -> refresh 104 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 37, 39                                                   |
  |    2 |     1 | 64                                                       |
  |    3 |     2 | 70, 74                                                   |
  |    4 |     6 | 80, 82, 83, 84, 85, 88                                   |
  |    5 |    10 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 181                  |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 22 changes -> refresh 151 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 31, 33, 35                                               |
  |    2 |     8 | 41, 42, 43, 45, 46, 47, 48, 49                           |
  |    3 |    11 | 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 128              |
  |    4 |    11 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 129              |
  |    5 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    6 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 23 changes -> nothing depends on it, nothing to refresh

Node 24 changes -> refresh 126 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 30                                                       |
  |    2 |     3 | 40, 42, 44                                               |
  |    3 |     4 | 51, 56, 58, 59                                           |
  |    4 |     6 | 60, 63, 64, 67, 68, 69                                   |
  |    5 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    6 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 25 changes -> refresh 128 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 36, 120                                                  |
  |    2 |     3 | 40, 41, 44                                               |
  |    3 |     5 | 51, 53, 56, 58, 59                                       |
  |    4 |     6 | 60, 63, 64, 67, 68, 69                                   |
  |    5 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    6 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 26 changes -> refresh 128 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 32, 38                                                   |
  |    2 |     2 | 40, 47                                                   |
  |    3 |     2 | 57, 58                                                   |
  |    4 |     7 | 60, 62, 63, 64, 65, 67, 68                               |
  |    5 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    6 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 27 changes -> refresh 113 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 38                                                       |
  |    2 |     1 | 47                                                       |
  |    3 |     1 | 57                                                       |
  |    4 |     3 | 62, 64, 65                                               |
  |    5 |     5 | 70, 73, 74, 76, 79                                       |
  |    6 |     8 | 80, 82, 83, 84, 85, 86, 87, 88                           |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 28 changes -> refresh 146 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 34, 36, 37, 39                                           |
  |    2 |     5 | 40, 41, 44, 45, 48                                       |
  |    3 |     9 | 51, 52, 53, 54, 56, 57, 58, 59, 128                      |
  |    4 |    10 | 60, 61, 62, 63, 64, 65, 67, 68, 69, 129                  |
  |    5 |    12 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 130, 146         |
  |    6 |    12 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131, 147         |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 29 changes -> refresh 134 nodes in 15 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     5 | 32, 38, 39, 54, 59                                       |
  |    2 |     4 | 40, 47, 61, 69                                           |
  |    3 |     3 | 57, 58, 75                                               |
  |    4 |     7 | 60, 62, 63, 64, 65, 67, 68                               |
  |    5 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    6 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    7 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    8 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    9 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |   10 |     3 | 166, 180, 260                                            |
  |   11 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   12 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   13 |     1 | 169                                                      |
  |   14 |     1 | 200                                                      |
  |   15 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 30 changes -> refresh 125 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 40, 42, 44                                               |
  |    2 |     4 | 51, 56, 58, 59                                           |
  |    3 |     6 | 60, 63, 64, 67, 68, 69                                   |
  |    4 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    5 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 31 changes -> refresh 129 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 41, 42, 43                                               |
  |    2 |     5 | 51, 53, 55, 56, 58                                       |
  |    3 |     7 | 60, 61, 63, 64, 66, 67, 68                               |
  |    4 |    10 | 70, 71, 72, 74, 75, 76, 77, 78, 79, 146                  |
  |    5 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 32 changes -> refresh 126 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 40, 47                                                   |
  |    2 |     2 | 57, 58                                                   |
  |    3 |     7 | 60, 62, 63, 64, 65, 67, 68                               |
  |    4 |    10 | 70, 71, 72, 73, 74, 76, 77, 78, 79, 146                  |
  |    5 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 33 changes -> refresh 134 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 46, 47, 48                                               |
  |    2 |     7 | 50, 51, 52, 54, 57, 59, 128                              |
  |    3 |     9 | 60, 61, 62, 64, 65, 67, 68, 69, 129                      |
  |    4 |    10 | 70, 71, 73, 74, 75, 76, 77, 78, 79, 130                  |
  |    5 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131              |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 34 changes -> refresh 134 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 44, 45, 48                                               |
  |    2 |     7 | 51, 52, 53, 54, 57, 59, 128                              |
  |    3 |     9 | 60, 61, 62, 64, 65, 67, 68, 69, 129                      |
  |    4 |    10 | 70, 71, 73, 74, 75, 76, 77, 78, 79, 130                  |
  |    5 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 131              |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 35 changes -> refresh 138 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 43, 45, 46, 49                                           |
  |    2 |     8 | 50, 53, 54, 55, 56, 57, 58, 59                           |
  |    3 |    10 | 60, 61, 62, 63, 64, 65, 66, 67, 68, 69                   |
  |    4 |    11 | 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 146              |
  |    5 |    11 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 147              |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 36 changes -> refresh 126 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 40, 41, 44                                               |
  |    2 |     5 | 51, 53, 56, 58, 59                                       |
  |    3 |     6 | 60, 63, 64, 67, 68, 69                                   |
  |    4 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    5 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 37 changes -> refresh 16 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 98                                         |
  |    2 |     2 | 108, 109                                   |
  |    3 |     5 | 110, 114, 115, 116, 118                    |
  |    4 |     1 | 166                                        |
  |    5 |     2 | 167, 170                                   |
  |    6 |     1 | 168                                        |
  |    7 |     1 | 169                                        |
  |    8 |     1 | 200                                        |
  |    9 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 38 changes -> refresh 112 nodes in 14 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 47                                                       |
  |    2 |     1 | 57                                                       |
  |    3 |     3 | 62, 64, 65                                               |
  |    4 |     5 | 70, 73, 74, 76, 79                                       |
  |    5 |     8 | 80, 82, 83, 84, 85, 86, 87, 88                           |
  |    6 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    7 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    8 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    9 |     3 | 166, 180, 260                                            |
  |   10 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   11 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   12 |     1 | 169                                                      |
  |   13 |     1 | 200                                                      |
  |   14 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 39 changes -> refresh 102 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 64                                                       |
  |    2 |     2 | 70, 74                                                   |
  |    3 |     6 | 80, 82, 83, 84, 85, 88                                   |
  |    4 |    10 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 181                  |
  |    5 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 40 changes -> refresh 118 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 58                                                       |
  |    2 |     5 | 60, 63, 64, 67, 68                                       |
  |    3 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    4 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    5 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 41 changes -> refresh 17 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 51, 53, 56                                 |
  |    2 |     1 | 60                                         |
  |    3 |     1 | 77                                         |
  |    4 |     1 | 81                                         |
  |    5 |     2 | 90, 99                                     |
  |    6 |     5 | 100, 102, 103, 108, 158                    |
  |    7 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 42 changes -> refresh 16 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 51, 56                                     |
  |    2 |     1 | 60                                         |
  |    3 |     1 | 77                                         |
  |    4 |     1 | 81                                         |
  |    5 |     2 | 90, 99                                     |
  |    6 |     5 | 100, 102, 103, 108, 158                    |
  |    7 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 43 changes -> refresh 125 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 53, 55, 56, 58                                           |
  |    2 |     7 | 60, 61, 63, 64, 66, 67, 68                               |
  |    3 |    10 | 70, 71, 72, 74, 75, 76, 77, 78, 79, 146                  |
  |    4 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    5 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 44 changes -> refresh 112 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 59                                                       |
  |    2 |     4 | 64, 67, 68, 69                                           |
  |    3 |     5 | 70, 71, 74, 78, 79                                       |
  |    4 |     8 | 80, 82, 83, 84, 85, 86, 88, 89                           |
  |    5 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 45 changes -> refresh 123 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 53, 54, 57                                               |
  |    2 |     7 | 60, 61, 62, 64, 65, 68, 69                               |
  |    3 |     9 | 70, 71, 73, 74, 75, 76, 77, 78, 79                       |
  |    4 |    10 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89                   |
  |    5 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 46 changes -> refresh 124 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 50, 54, 59                                               |
  |    2 |     8 | 60, 61, 62, 64, 65, 67, 68, 69                           |
  |    3 |     9 | 70, 71, 73, 74, 75, 76, 77, 78, 79                       |
  |    4 |    10 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89                   |
  |    5 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 47 changes -> refresh 111 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 57                                                       |
  |    2 |     3 | 62, 64, 65                                               |
  |    3 |     5 | 70, 73, 74, 76, 79                                       |
  |    4 |     8 | 80, 82, 83, 84, 85, 86, 87, 88                           |
  |    5 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    6 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 48 changes -> refresh 107 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 51, 52, 128                                              |
  |    2 |     3 | 60, 62, 129                                              |
  |    3 |     5 | 70, 73, 77, 79, 130                                      |
  |    4 |     7 | 80, 81, 82, 83, 86, 87, 131                              |
  |    5 |     7 | 90, 91, 93, 97, 98, 99, 181                              |
  |    6 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 49 changes -> refresh 104 nodes in 13 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 55                                                       |
  |    2 |     3 | 61, 66, 67                                               |
  |    3 |     6 | 70, 75, 76, 77, 78, 79                                   |
  |    4 |     5 | 80, 81, 82, 83, 86                                       |
  |    5 |     7 | 90, 91, 93, 97, 98, 99, 181                              |
  |    6 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    7 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    8 |     3 | 166, 180, 260                                            |
  |    9 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |   10 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   11 |     1 | 169                                                      |
  |   12 |     1 | 200                                                      |
  |   13 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 50 changes -> refresh 27 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 65, 107                                    |
  |    2 |     3 | 73, 76, 110                                |
  |    3 |     3 | 87, 91, 166                                |
  |    4 |     5 | 99, 104, 105, 167, 170                     |
  |    5 |     7 | 102, 108, 112, 114, 117, 119, 168          |
  |    6 |     4 | 111, 115, 118, 169                         |
  |    7 |     1 | 200                                        |
  |    8 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 51 changes -> refresh 14 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 60                                         |
  |    2 |     1 | 77                                         |
  |    3 |     1 | 81                                         |
  |    4 |     2 | 90, 99                                     |
  |    5 |     5 | 100, 102, 103, 108, 158                    |
  |    6 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 52 changes -> refresh 98 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 62                                                       |
  |    2 |     3 | 70, 73, 79                                               |
  |    3 |     5 | 80, 82, 83, 86, 87                                       |
  |    4 |     7 | 90, 91, 93, 97, 98, 99, 181                              |
  |    5 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 53 changes -> nothing depends on it, nothing to refresh

Node 54 changes -> refresh 118 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     5 | 60, 61, 62, 68, 69                                       |
  |    2 |     9 | 70, 71, 73, 74, 75, 76, 77, 78, 79                       |
  |    3 |    10 | 80, 81, 82, 83, 84, 85, 86, 87, 88, 89                   |
  |    4 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    5 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 55 changes -> refresh 103 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 61, 66, 67                                               |
  |    2 |     6 | 70, 75, 76, 77, 78, 79                                   |
  |    3 |     5 | 80, 81, 82, 83, 86                                       |
  |    4 |     7 | 90, 91, 93, 97, 98, 99, 181                              |
  |    5 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 56 changes -> nothing depends on it, nothing to refresh

Node 57 changes -> refresh 110 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 62, 64, 65                                               |
  |    2 |     5 | 70, 73, 74, 76, 79                                       |
  |    3 |     8 | 80, 82, 83, 84, 85, 86, 87, 88                           |
  |    4 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    5 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 58 changes -> refresh 117 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     5 | 60, 63, 64, 67, 68                                       |
  |    2 |     8 | 70, 71, 72, 74, 77, 78, 79, 146                          |
  |    3 |    10 | 80, 81, 82, 83, 84, 85, 86, 88, 89, 147                  |
  |    4 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    5 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 59 changes -> refresh 111 nodes in 12 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 64, 67, 68, 69                                           |
  |    2 |     5 | 70, 71, 74, 78, 79                                       |
  |    3 |     8 | 80, 82, 83, 84, 85, 86, 88, 89                           |
  |    4 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    5 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    6 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    7 |     3 | 166, 180, 260                                            |
  |    8 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    9 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |   10 |     1 | 169                                                      |
  |   11 |     1 | 200                                                      |
  |   12 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 60 changes -> refresh 13 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 77                                         |
  |    2 |     1 | 81                                         |
  |    3 |     2 | 90, 99                                     |
  |    4 |     5 | 100, 102, 103, 108, 158                    |
  |    5 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 61 changes -> refresh 98 nodes in 11 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     4 | 70, 75, 76, 77                                           |
  |    2 |     5 | 80, 81, 82, 83, 86                                       |
  |    3 |     7 | 90, 91, 93, 97, 98, 99, 181                              |
  |    4 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    5 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    6 |     3 | 166, 180, 260                                            |
  |    7 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    8 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    9 |     1 | 169                                                      |
  |   10 |     1 | 200                                                      |
  |   11 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 62 changes -> refresh 97 nodes in 11 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 70, 73, 79                                               |
  |    2 |     5 | 80, 82, 83, 86, 87                                       |
  |    3 |     7 | 90, 91, 93, 97, 98, 99, 181                              |
  |    4 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    5 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    6 |     3 | 166, 180, 260                                            |
  |    7 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    8 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    9 |     1 | 169                                                      |
  |   10 |     1 | 200                                                      |
  |   11 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 63 changes -> refresh 101 nodes in 11 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 71, 72, 146                                              |
  |    2 |     5 | 80, 81, 88, 89, 147                                      |
  |    3 |    10 | 90, 91, 93, 94, 95, 96, 97, 98, 99, 181                  |
  |    4 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    5 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    6 |     3 | 166, 180, 260                                            |
  |    7 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    8 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    9 |     1 | 169                                                      |
  |   10 |     1 | 200                                                      |
  |   11 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 64 changes -> refresh 101 nodes in 11 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 70, 74                                                   |
  |    2 |     6 | 80, 82, 83, 84, 85, 88                                   |
  |    3 |    10 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 181                  |
  |    4 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    5 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    6 |     3 | 166, 180, 260                                            |
  |    7 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    8 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    9 |     1 | 169                                                      |
  |   10 |     1 | 200                                                      |
  |   11 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 65 changes -> refresh 16 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 73, 76                                     |
  |    2 |     2 | 87, 91                                     |
  |    3 |     3 | 99, 104, 105                               |
  |    4 |     6 | 102, 108, 112, 114, 117, 119               |
  |    5 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 66 changes -> nothing depends on it, nothing to refresh

Node 67 changes -> refresh 18 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 78, 79                                     |
  |    2 |     2 | 83, 86                                     |
  |    3 |     3 | 91, 99, 113                                |
  |    4 |     4 | 102, 104, 105, 108                         |
  |    5 |     7 | 111, 112, 114, 115, 117, 118, 119          |
  +------+-------+--------------------------------------------+

Node 68 changes -> refresh 104 nodes in 11 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 71, 74, 78                                               |
  |    2 |     7 | 80, 82, 84, 85, 86, 88, 89                               |
  |    3 |    11 | 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 181              |
  |    4 |    25 | 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 158,   |
  |      |       | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    5 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    6 |     3 | 166, 180, 260                                            |
  |    7 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    8 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    9 |     1 | 169                                                      |
  |   10 |     1 | 200                                                      |
  |   11 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 69 changes -> refresh 8 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 78                                         |
  |    2 |     1 | 86                                         |
  |    3 |     1 | 99                                         |
  |    4 |     2 | 102, 108                                   |
  |    5 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 70 changes -> refresh 91 nodes in 10 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     3 | 80, 82, 83                                               |
  |    2 |     6 | 90, 91, 93, 97, 98, 181                                  |
  |    3 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    4 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    5 |     3 | 166, 180, 260                                            |
  |    6 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    7 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    8 |     1 | 169                                                      |
  |    9 |     1 | 200                                                      |
  |   10 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 71 changes -> refresh 92 nodes in 10 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 80, 89                                                   |
  |    2 |     8 | 90, 91, 93, 94, 97, 98, 106, 181                         |
  |    3 |    24 | 100, 101, 102, 103, 104, 105, 107, 108, 109, 158, 184,   |
  |      |       | 190, 191, 198, 204, 206, 209, 210, 221, 224, 225, 227,   |
  |      |       | 228, 229                                                 |
  |    4 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    5 |     3 | 166, 180, 260                                            |
  |    6 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    7 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    8 |     1 | 169                                                      |
  |    9 |     1 | 200                                                      |
  |   10 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 72 changes -> refresh 19 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 81, 88                                     |
  |    2 |     4 | 90, 95, 96, 99                             |
  |    3 |     7 | 100, 101, 102, 103, 106, 108, 158          |
  |    4 |     6 | 111, 112, 113, 115, 117, 118               |
  +------+-------+--------------------------------------------+

Node 73 changes -> refresh 7 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 87                                         |
  |    2 |     1 | 99                                         |
  |    3 |     2 | 102, 108                                   |
  |    4 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 74 changes -> refresh 36 nodes in 10 steps
  +------+-------+---------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)  |
  +------+-------+---------------------------------------------+
  |    1 |     4 | 82, 84, 85, 88                              |
  |    2 |     7 | 92, 94, 95, 96, 97, 98, 105                 |
  |    3 |     8 | 100, 101, 102, 106, 107, 108, 109, 119      |
  |    4 |     9 | 110, 111, 112, 113, 114, 115, 116, 117, 118 |
  |    5 |     1 | 166                                         |
  |    6 |     2 | 167, 170                                    |
  |    7 |     1 | 168                                         |
  |    8 |     1 | 169                                         |
  |    9 |     1 | 200                                         |
  |   10 |     2 | 252, 254                                    |
  +------+-------+---------------------------------------------+

Node 75 changes -> refresh 7 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 86                                         |
  |    2 |     1 | 99                                         |
  |    3 |     2 | 102, 108                                   |
  |    4 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 76 changes -> refresh 11 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 91                                         |
  |    2 |     3 | 102, 104, 105                              |
  |    3 |     7 | 111, 112, 114, 115, 117, 118, 119          |
  +------+-------+--------------------------------------------+

Node 77 changes -> refresh 12 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 81                                         |
  |    2 |     2 | 90, 99                                     |
  |    3 |     5 | 100, 102, 103, 108, 158                    |
  |    4 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 78 changes -> refresh 7 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 86                                         |
  |    2 |     1 | 99                                         |
  |    3 |     2 | 102, 108                                   |
  |    4 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 79 changes -> refresh 16 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 83, 86                                     |
  |    2 |     3 | 91, 99, 113                                |
  |    3 |     4 | 102, 104, 105, 108                         |
  |    4 |     7 | 111, 112, 114, 115, 117, 118, 119          |
  +------+-------+--------------------------------------------+

Node 80 changes -> refresh 85 nodes in 9 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     5 | 90, 93, 97, 98, 181                                      |
  |    2 |    22 | 100, 101, 103, 105, 107, 108, 109, 158, 184, 190, 191,   |
  |      |       | 198, 204, 206, 209, 210, 221, 224, 225, 227, 228, 229    |
  |    3 |    16 | 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 240,   |
  |      |       | 245, 246, 255, 256, 258                                  |
  |    4 |     3 | 166, 180, 260                                            |
  |    5 |    20 | 167, 170, 185, 186, 188, 189, 192, 194, 196, 202, 203,   |
  |      |       | 208, 211, 212, 214, 218, 219, 223, 226, 261              |
  |    6 |    15 | 168, 230, 232, 233, 234, 237, 238, 239, 241, 242, 244,   |
  |      |       | 251, 253, 257, 262                                       |
  |    7 |     1 | 169                                                      |
  |    8 |     1 | 200                                                      |
  |    9 |     2 | 252, 254                                                 |
  +------+-------+----------------------------------------------------------+

Node 81 changes -> refresh 11 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 90, 99                                     |
  |    2 |     5 | 100, 102, 103, 108, 158                    |
  |    3 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 82 changes -> refresh 19 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 98, 105                                    |
  |    2 |     4 | 108, 109, 111, 119                         |
  |    3 |     5 | 110, 114, 115, 116, 118                    |
  |    4 |     1 | 166                                        |
  |    5 |     2 | 167, 170                                   |
  |    6 |     1 | 168                                        |
  |    7 |     1 | 169                                        |
  |    8 |     1 | 200                                        |
  |    9 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 83 changes -> refresh 12 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 91, 113                                    |
  |    2 |     3 | 102, 104, 105                              |
  |    3 |     7 | 111, 112, 114, 115, 117, 118, 119          |
  +------+-------+--------------------------------------------+

Node 84 changes -> refresh 9 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     4 | 92, 94, 95, 105                            |
  |    2 |     4 | 102, 114, 118, 119                         |
  |    3 |     1 | 111                                        |
  +------+-------+--------------------------------------------+

Node 85 changes -> refresh 18 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 94, 97, 102                                |
  |    2 |     3 | 101, 107, 111                              |
  |    3 |     4 | 110, 112, 113, 117                         |
  |    4 |     1 | 166                                        |
  |    5 |     2 | 167, 170                                   |
  |    6 |     1 | 168                                        |
  |    7 |     1 | 169                                        |
  |    8 |     1 | 200                                        |
  |    9 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 86 changes -> refresh 6 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 99                                         |
  |    2 |     2 | 102, 108                                   |
  |    3 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 87 changes -> refresh 6 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 99                                         |
  |    2 |     2 | 102, 108                                   |
  |    3 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 88 changes -> refresh 8 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 95, 96                                     |
  |    2 |     3 | 100, 101, 106                              |
  |    3 |     3 | 112, 113, 117                              |
  +------+-------+--------------------------------------------+

Node 89 changes -> refresh 26 nodes in 9 steps
  +------+-------+---------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)  |
  +------+-------+---------------------------------------------+
  |    1 |     4 | 91, 94, 98, 106                             |
  |    2 |     5 | 102, 104, 105, 108, 109                     |
  |    3 |     9 | 110, 111, 112, 114, 115, 116, 117, 118, 119 |
  |    4 |     1 | 166                                         |
  |    5 |     2 | 167, 170                                    |
  |    6 |     1 | 168                                         |
  |    7 |     1 | 169                                         |
  |    8 |     1 | 200                                         |
  |    9 |     2 | 252, 254                                    |
  +------+-------+---------------------------------------------+

Node 90 changes -> refresh 4 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 100, 103, 158                              |
  |    2 |     1 | 113                                        |
  +------+-------+--------------------------------------------+

Node 91 changes -> refresh 10 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 102, 104, 105                              |
  |    2 |     7 | 111, 112, 114, 115, 117, 118, 119          |
  +------+-------+--------------------------------------------+

Node 92 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 102                                        |
  |    2 |     1 | 111                                        |
  +------+-------+--------------------------------------------+

Node 93 changes -> refresh 7 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 105, 108                                   |
  |    2 |     5 | 111, 114, 115, 118, 119                    |
  +------+-------+--------------------------------------------+

Node 94 changes -> nothing depends on it, nothing to refresh

Node 95 changes -> nothing depends on it, nothing to refresh

Node 96 changes -> refresh 6 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 100, 101, 106                              |
  |    2 |     3 | 112, 113, 117                              |
  +------+-------+--------------------------------------------+

Node 97 changes -> refresh 14 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 101, 107                                   |
  |    2 |     4 | 110, 112, 113, 117                         |
  |    3 |     1 | 166                                        |
  |    4 |     2 | 167, 170                                   |
  |    5 |     1 | 168                                        |
  |    6 |     1 | 169                                        |
  |    7 |     1 | 200                                        |
  |    8 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 98 changes -> refresh 15 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 108, 109                                   |
  |    2 |     5 | 110, 114, 115, 116, 118                    |
  |    3 |     1 | 166                                        |
  |    4 |     2 | 167, 170                                   |
  |    5 |     1 | 168                                        |
  |    6 |     1 | 169                                        |
  |    7 |     1 | 200                                        |
  |    8 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 99 changes -> refresh 5 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 102, 108                                   |
  |    2 |     3 | 111, 115, 118                              |
  +------+-------+--------------------------------------------+

Node 100 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 113                                        |
  +------+-------+--------------------------------------------+

Node 101 changes -> refresh 3 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 112, 113, 117                              |
  +------+-------+--------------------------------------------+

Node 102 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 111                                        |
  +------+-------+--------------------------------------------+

Node 103 changes -> nothing depends on it, nothing to refresh

Node 104 changes -> refresh 3 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 112, 115, 117                              |
  +------+-------+--------------------------------------------+

Node 105 changes -> refresh 4 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     4 | 111, 114, 118, 119                         |
  +------+-------+--------------------------------------------+

Node 106 changes -> nothing depends on it, nothing to refresh

Node 107 changes -> refresh 9 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 110                                        |
  |    2 |     1 | 166                                        |
  |    3 |     2 | 167, 170                                   |
  |    4 |     1 | 168                                        |
  |    5 |     1 | 169                                        |
  |    6 |     1 | 200                                        |
  |    7 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 108 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 115, 118                                   |
  +------+-------+--------------------------------------------+

Node 109 changes -> refresh 11 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     3 | 110, 114, 116                              |
  |    2 |     1 | 166                                        |
  |    3 |     2 | 167, 170                                   |
  |    4 |     1 | 168                                        |
  |    5 |     1 | 169                                        |
  |    6 |     1 | 200                                        |
  |    7 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 110 changes -> refresh 8 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 166                                        |
  |    2 |     2 | 167, 170                                   |
  |    3 |     1 | 168                                        |
  |    4 |     1 | 169                                        |
  |    5 |     1 | 200                                        |
  |    6 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 111 changes -> nothing depends on it, nothing to refresh

Node 112 changes -> nothing depends on it, nothing to refresh

Node 113 changes -> nothing depends on it, nothing to refresh

Node 114 changes -> nothing depends on it, nothing to refresh

Node 115 changes -> nothing depends on it, nothing to refresh

Node 116 changes -> nothing depends on it, nothing to refresh

Node 117 changes -> nothing depends on it, nothing to refresh

Node 118 changes -> nothing depends on it, nothing to refresh

Node 119 changes -> nothing depends on it, nothing to refresh

Node 120 changes -> nothing depends on it, nothing to refresh

Node 121 changes -> refresh 6 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 122                                        |
  |    2 |     1 | 124                                        |
  |    3 |     1 | 125                                        |
  |    4 |     1 | 126                                        |
  |    5 |     1 | 127                                        |
  |    6 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 122 changes -> refresh 5 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 124                                        |
  |    2 |     1 | 125                                        |
  |    3 |     1 | 126                                        |
  |    4 |     1 | 127                                        |
  |    5 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 123 changes -> refresh 6 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 122                                        |
  |    2 |     1 | 124                                        |
  |    3 |     1 | 125                                        |
  |    4 |     1 | 126                                        |
  |    5 |     1 | 127                                        |
  |    6 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 124 changes -> refresh 4 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 125                                        |
  |    2 |     1 | 126                                        |
  |    3 |     1 | 127                                        |
  |    4 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 125 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 126                                        |
  |    2 |     1 | 127                                        |
  |    3 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 126 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 127                                        |
  |    2 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 127 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 120                                        |
  +------+-------+--------------------------------------------+

Node 128 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 129                                        |
  |    2 |     1 | 130                                        |
  |    3 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 129 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 130                                        |
  |    2 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 130 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 131 changes -> nothing depends on it, nothing to refresh

Node 132 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 133 changes -> refresh 8 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 134                                        |
  |    2 |     2 | 132, 135                                   |
  |    3 |     1 | 136                                        |
  |    4 |     1 | 128                                        |
  |    5 |     1 | 129                                        |
  |    6 |     1 | 130                                        |
  |    7 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 134 changes -> refresh 7 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 132, 135                                   |
  |    2 |     1 | 136                                        |
  |    3 |     1 | 128                                        |
  |    4 |     1 | 129                                        |
  |    5 |     1 | 130                                        |
  |    6 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 135 changes -> refresh 5 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 136                                        |
  |    2 |     1 | 128                                        |
  |    3 |     1 | 129                                        |
  |    4 |     1 | 130                                        |
  |    5 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 136 changes -> refresh 4 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 128                                        |
  |    2 |     1 | 129                                        |
  |    3 |     1 | 130                                        |
  |    4 |     1 | 131                                        |
  +------+-------+--------------------------------------------+

Node 137 changes -> nothing depends on it, nothing to refresh

Node 138 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 139                                        |
  |    2 |     1 | 140                                        |
  |    3 |     1 | 137                                        |
  +------+-------+--------------------------------------------+

Node 139 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 140                                        |
  |    2 |     1 | 137                                        |
  +------+-------+--------------------------------------------+

Node 140 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 137                                        |
  +------+-------+--------------------------------------------+

Node 141 changes -> nothing depends on it, nothing to refresh

Node 142 changes -> refresh 16 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 143                                        |
  |    2 |     2 | 60, 141                                    |
  |    3 |     1 | 77                                         |
  |    4 |     1 | 81                                         |
  |    5 |     2 | 90, 99                                     |
  |    6 |     5 | 100, 102, 103, 108, 158                    |
  |    7 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 143 changes -> refresh 15 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 60, 141                                    |
  |    2 |     1 | 77                                         |
  |    3 |     1 | 81                                         |
  |    4 |     2 | 90, 99                                     |
  |    5 |     5 | 100, 102, 103, 108, 158                    |
  |    6 |     4 | 111, 113, 115, 118                         |
  +------+-------+--------------------------------------------+

Node 144 changes -> nothing depends on it, nothing to refresh

Node 145 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 144                                        |
  +------+-------+--------------------------------------------+

Node 146 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 147 changes -> nothing depends on it, nothing to refresh

Node 148 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 149 changes -> refresh 9 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 150                                        |
  |    2 |     4 | 148, 151, 157, 183                         |
  |    3 |     3 | 146, 236, 244                              |
  |    4 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 150 changes -> refresh 8 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     4 | 148, 151, 157, 183                         |
  |    2 |     3 | 146, 236, 244                              |
  |    3 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 151 changes -> nothing depends on it, nothing to refresh

Node 152 changes -> refresh 8 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 151, 153                                   |
  |    2 |     1 | 154                                        |
  |    3 |     1 | 155                                        |
  |    4 |     1 | 156                                        |
  |    5 |     1 | 157                                        |
  |    6 |     1 | 146                                        |
  |    7 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 153 changes -> refresh 6 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 154                                        |
  |    2 |     1 | 155                                        |
  |    3 |     1 | 156                                        |
  |    4 |     1 | 157                                        |
  |    5 |     1 | 146                                        |
  |    6 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 154 changes -> refresh 5 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 155                                        |
  |    2 |     1 | 156                                        |
  |    3 |     1 | 157                                        |
  |    4 |     1 | 146                                        |
  |    5 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 155 changes -> refresh 4 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 156                                        |
  |    2 |     1 | 157                                        |
  |    3 |     1 | 146                                        |
  |    4 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 156 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 157                                        |
  |    2 |     1 | 146                                        |
  |    3 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 157 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 146                                        |
  |    2 |     1 | 147                                        |
  +------+-------+--------------------------------------------+

Node 158 changes -> nothing depends on it, nothing to refresh

Node 159 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 160                                        |
  |    2 |     1 | 161                                        |
  |    3 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 160 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 161                                        |
  |    2 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 161 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 162 changes -> refresh 6 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 163, 190                                   |
  |    2 |     2 | 164, 257                                   |
  |    3 |     1 | 165                                        |
  |    4 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 163 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 164                                        |
  |    2 |     1 | 165                                        |
  |    3 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 164 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 165                                        |
  |    2 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 165 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 158                                        |
  +------+-------+--------------------------------------------+

Node 166 changes -> refresh 7 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 167, 170                                   |
  |    2 |     1 | 168                                        |
  |    3 |     1 | 169                                        |
  |    4 |     1 | 200                                        |
  |    5 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 167 changes -> refresh 5 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 168                                        |
  |    2 |     1 | 169                                        |
  |    3 |     1 | 200                                        |
  |    4 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 168 changes -> refresh 4 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 169                                        |
  |    2 |     1 | 200                                        |
  |    3 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 169 changes -> refresh 3 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 200                                        |
  |    2 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 170 changes -> refresh 4 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 169                                        |
  |    2 |     1 | 200                                        |
  |    3 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 171 changes -> nothing depends on it, nothing to refresh

Node 172 changes -> nothing depends on it, nothing to refresh

Node 173 changes -> refresh 8 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 174                                        |
  |    2 |     1 | 175                                        |
  |    3 |     1 | 176                                        |
  |    4 |     1 | 177                                        |
  |    5 |     1 | 178                                        |
  |    6 |     1 | 179                                        |
  |    7 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 174 changes -> refresh 7 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 175                                        |
  |    2 |     1 | 176                                        |
  |    3 |     1 | 177                                        |
  |    4 |     1 | 178                                        |
  |    5 |     1 | 179                                        |
  |    6 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 175 changes -> refresh 6 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 176                                        |
  |    2 |     1 | 177                                        |
  |    3 |     1 | 178                                        |
  |    4 |     1 | 179                                        |
  |    5 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 176 changes -> refresh 5 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 177                                        |
  |    2 |     1 | 178                                        |
  |    3 |     1 | 179                                        |
  |    4 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 177 changes -> refresh 4 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 178                                        |
  |    2 |     1 | 179                                        |
  |    3 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 178 changes -> refresh 3 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 179                                        |
  |    2 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 179 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 120, 137                                   |
  +------+-------+--------------------------------------------+

Node 180 changes -> refresh 33 nodes in 2 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |    18 | 185, 186, 188, 189, 192, 194, 196, 200, 202, 203, 208,   |
  |      |       | 211, 212, 214, 218, 219, 223, 226                        |
  |    2 |    15 | 230, 232, 233, 234, 237, 238, 239, 241, 242, 244, 251,   |
  |      |       | 252, 253, 254, 257                                       |
  +------+-------+----------------------------------------------------------+

Node 181 changes -> refresh 57 nodes in 5 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |    14 | 184, 190, 191, 198, 204, 206, 209, 210, 221, 224, 225,   |
  |      |       | 227, 228, 229                                            |
  |    2 |     6 | 240, 245, 246, 255, 256, 258                             |
  |    3 |     2 | 180, 260                                                 |
  |    4 |    19 | 185, 186, 188, 189, 192, 194, 196, 200, 202, 203, 208,   |
  |      |       | 211, 212, 214, 218, 219, 223, 226, 261                   |
  |    5 |    16 | 230, 232, 233, 234, 237, 238, 239, 241, 242, 244, 251,   |
  |      |       | 252, 253, 254, 257, 262                                  |
  +------+-------+----------------------------------------------------------+

Node 182 changes -> refresh 32 nodes in 5 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |    18 | 188, 189, 191, 192, 197, 198, 199, 202, 204, 207, 209,   |
  |      |       | 213, 220, 222, 226, 227, 228, 229                        |
  |    2 |    11 | 233, 238, 239, 240, 243, 245, 246, 252, 254, 257, 258    |
  |    3 |     1 | 260                                                      |
  |    4 |     1 | 261                                                      |
  |    5 |     1 | 262                                                      |
  +------+-------+----------------------------------------------------------+

Node 183 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 236, 244                                   |
  +------+-------+--------------------------------------------+

Node 184 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 253                                        |
  +------+-------+--------------------------------------------+

Node 185 changes -> nothing depends on it, nothing to refresh

Node 186 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 234, 242                                   |
  +------+-------+--------------------------------------------+

Node 187 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 238                                        |
  +------+-------+--------------------------------------------+

Node 188 changes -> nothing depends on it, nothing to refresh

Node 189 changes -> nothing depends on it, nothing to refresh

Node 190 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 257                                        |
  +------+-------+--------------------------------------------+

Node 191 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 245                                        |
  +------+-------+--------------------------------------------+

Node 192 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 239                                        |
  +------+-------+--------------------------------------------+

Node 193 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 247                                        |
  +------+-------+--------------------------------------------+

Node 194 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 257                                        |
  +------+-------+--------------------------------------------+

Node 195 changes -> refresh 36 nodes in 4 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     2 | 255, 256                                                 |
  |    2 |     1 | 180                                                      |
  |    3 |    18 | 185, 186, 188, 189, 192, 194, 196, 200, 202, 203, 208,   |
  |      |       | 211, 212, 214, 218, 219, 223, 226                        |
  |    4 |    15 | 230, 232, 233, 234, 237, 238, 239, 241, 242, 244, 251,   |
  |      |       | 252, 253, 254, 257                                       |
  +------+-------+----------------------------------------------------------+

Node 196 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 238, 253                                   |
  +------+-------+--------------------------------------------+

Node 197 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 252, 258                                   |
  +------+-------+--------------------------------------------+

Node 198 changes -> nothing depends on it, nothing to refresh

Node 199 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 233                                        |
  +------+-------+--------------------------------------------+

Node 200 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 252, 254                                   |
  +------+-------+--------------------------------------------+

Node 201 changes -> refresh 4 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 240                                        |
  |    2 |     1 | 260                                        |
  |    3 |     1 | 261                                        |
  |    4 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 202 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 233                                        |
  +------+-------+--------------------------------------------+

Node 203 changes -> nothing depends on it, nothing to refresh

Node 204 changes -> refresh 5 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 240, 246                                   |
  |    2 |     1 | 260                                        |
  |    3 |     1 | 261                                        |
  |    4 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 205 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 241                                        |
  +------+-------+--------------------------------------------+

Node 206 changes -> refresh 35 nodes in 4 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 255                                                      |
  |    2 |     1 | 180                                                      |
  |    3 |    18 | 185, 186, 188, 189, 192, 194, 196, 200, 202, 203, 208,   |
  |      |       | 211, 212, 214, 218, 219, 223, 226                        |
  |    4 |    15 | 230, 232, 233, 234, 237, 238, 239, 241, 242, 244, 251,   |
  |      |       | 252, 253, 254, 257                                       |
  +------+-------+----------------------------------------------------------+

Node 207 changes -> nothing depends on it, nothing to refresh

Node 208 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 237                                        |
  +------+-------+--------------------------------------------+

Node 209 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 238, 258                                   |
  +------+-------+--------------------------------------------+

Node 210 changes -> nothing depends on it, nothing to refresh

Node 211 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 244, 257                                   |
  +------+-------+--------------------------------------------+

Node 212 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 238                                        |
  +------+-------+--------------------------------------------+

Node 213 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 239, 257                                   |
  +------+-------+--------------------------------------------+

Node 214 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 232                                        |
  +------+-------+--------------------------------------------+

Node 215 changes -> nothing depends on it, nothing to refresh

Node 216 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 256, 258                                   |
  +------+-------+--------------------------------------------+

Node 217 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 232, 245                                   |
  +------+-------+--------------------------------------------+

Node 218 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 230                                        |
  +------+-------+--------------------------------------------+

Node 219 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 251                                        |
  +------+-------+--------------------------------------------+

Node 220 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 243, 254                                   |
  +------+-------+--------------------------------------------+

Node 221 changes -> nothing depends on it, nothing to refresh

Node 222 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 243                                        |
  +------+-------+--------------------------------------------+

Node 223 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 241                                        |
  +------+-------+--------------------------------------------+

Node 224 changes -> refresh 5 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 240, 246                                   |
  |    2 |     1 | 260                                        |
  |    3 |     1 | 261                                        |
  |    4 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 225 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 256                                        |
  +------+-------+--------------------------------------------+

Node 226 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 238                                        |
  +------+-------+--------------------------------------------+

Node 227 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 252                                        |
  +------+-------+--------------------------------------------+

Node 228 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 258                                        |
  +------+-------+--------------------------------------------+

Node 229 changes -> nothing depends on it, nothing to refresh

Node 230 changes -> nothing depends on it, nothing to refresh

Node 231 changes -> nothing depends on it, nothing to refresh

Node 232 changes -> nothing depends on it, nothing to refresh

Node 233 changes -> nothing depends on it, nothing to refresh

Node 234 changes -> nothing depends on it, nothing to refresh

Node 235 changes -> nothing depends on it, nothing to refresh

Node 236 changes -> nothing depends on it, nothing to refresh

Node 237 changes -> nothing depends on it, nothing to refresh

Node 238 changes -> nothing depends on it, nothing to refresh

Node 239 changes -> nothing depends on it, nothing to refresh

Node 240 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 260                                        |
  |    2 |     1 | 261                                        |
  |    3 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 241 changes -> nothing depends on it, nothing to refresh

Node 242 changes -> nothing depends on it, nothing to refresh

Node 243 changes -> nothing depends on it, nothing to refresh

Node 244 changes -> nothing depends on it, nothing to refresh

Node 245 changes -> nothing depends on it, nothing to refresh

Node 246 changes -> nothing depends on it, nothing to refresh

Node 247 changes -> nothing depends on it, nothing to refresh

Node 248 changes -> nothing depends on it, nothing to refresh

Node 249 changes -> nothing depends on it, nothing to refresh

Node 250 changes -> refresh 25 nodes in 25 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 265                                        |
  |    2 |     1 | 266                                        |
  |    3 |     1 | 267                                        |
  |    4 |     1 | 268                                        |
  |    5 |     1 | 269                                        |
  |    6 |     1 | 270                                        |
  |    7 |     1 | 271                                        |
  |    8 |     1 | 272                                        |
  |    9 |     1 | 273                                        |
  |   10 |     1 | 274                                        |
  |   11 |     1 | 275                                        |
  |   12 |     1 | 276                                        |
  |   13 |     1 | 277                                        |
  |   14 |     1 | 278                                        |
  |   15 |     1 | 279                                        |
  |   16 |     1 | 280                                        |
  |   17 |     1 | 281                                        |
  |   18 |     1 | 282                                        |
  |   19 |     1 | 283                                        |
  |   20 |     1 | 284                                        |
  |   21 |     1 | 285                                        |
  |   22 |     1 | 286                                        |
  |   23 |     1 | 287                                        |
  |   24 |     1 | 288                                        |
  |   25 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 251 changes -> nothing depends on it, nothing to refresh

Node 252 changes -> nothing depends on it, nothing to refresh

Node 253 changes -> nothing depends on it, nothing to refresh

Node 254 changes -> nothing depends on it, nothing to refresh

Node 255 changes -> refresh 34 nodes in 3 steps
  +------+-------+----------------------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel)               |
  +------+-------+----------------------------------------------------------+
  |    1 |     1 | 180                                                      |
  |    2 |    18 | 185, 186, 188, 189, 192, 194, 196, 200, 202, 203, 208,   |
  |      |       | 211, 212, 214, 218, 219, 223, 226                        |
  |    3 |    15 | 230, 232, 233, 234, 237, 238, 239, 241, 242, 244, 251,   |
  |      |       | 252, 253, 254, 257                                       |
  +------+-------+----------------------------------------------------------+

Node 256 changes -> nothing depends on it, nothing to refresh

Node 257 changes -> nothing depends on it, nothing to refresh

Node 258 changes -> nothing depends on it, nothing to refresh

Node 259 changes -> nothing depends on it, nothing to refresh

Node 260 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 261                                        |
  |    2 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 261 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 262 changes -> nothing depends on it, nothing to refresh

Node 263 changes -> refresh 26 nodes in 26 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 264                                        |
  |    2 |     1 | 265                                        |
  |    3 |     1 | 266                                        |
  |    4 |     1 | 267                                        |
  |    5 |     1 | 268                                        |
  |    6 |     1 | 269                                        |
  |    7 |     1 | 270                                        |
  |    8 |     1 | 271                                        |
  |    9 |     1 | 272                                        |
  |   10 |     1 | 273                                        |
  |   11 |     1 | 274                                        |
  |   12 |     1 | 275                                        |
  |   13 |     1 | 276                                        |
  |   14 |     1 | 277                                        |
  |   15 |     1 | 278                                        |
  |   16 |     1 | 279                                        |
  |   17 |     1 | 280                                        |
  |   18 |     1 | 281                                        |
  |   19 |     1 | 282                                        |
  |   20 |     1 | 283                                        |
  |   21 |     1 | 284                                        |
  |   22 |     1 | 285                                        |
  |   23 |     1 | 286                                        |
  |   24 |     1 | 287                                        |
  |   25 |     1 | 288                                        |
  |   26 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 264 changes -> refresh 25 nodes in 25 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 265                                        |
  |    2 |     1 | 266                                        |
  |    3 |     1 | 267                                        |
  |    4 |     1 | 268                                        |
  |    5 |     1 | 269                                        |
  |    6 |     1 | 270                                        |
  |    7 |     1 | 271                                        |
  |    8 |     1 | 272                                        |
  |    9 |     1 | 273                                        |
  |   10 |     1 | 274                                        |
  |   11 |     1 | 275                                        |
  |   12 |     1 | 276                                        |
  |   13 |     1 | 277                                        |
  |   14 |     1 | 278                                        |
  |   15 |     1 | 279                                        |
  |   16 |     1 | 280                                        |
  |   17 |     1 | 281                                        |
  |   18 |     1 | 282                                        |
  |   19 |     1 | 283                                        |
  |   20 |     1 | 284                                        |
  |   21 |     1 | 285                                        |
  |   22 |     1 | 286                                        |
  |   23 |     1 | 287                                        |
  |   24 |     1 | 288                                        |
  |   25 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 265 changes -> refresh 24 nodes in 24 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 266                                        |
  |    2 |     1 | 267                                        |
  |    3 |     1 | 268                                        |
  |    4 |     1 | 269                                        |
  |    5 |     1 | 270                                        |
  |    6 |     1 | 271                                        |
  |    7 |     1 | 272                                        |
  |    8 |     1 | 273                                        |
  |    9 |     1 | 274                                        |
  |   10 |     1 | 275                                        |
  |   11 |     1 | 276                                        |
  |   12 |     1 | 277                                        |
  |   13 |     1 | 278                                        |
  |   14 |     1 | 279                                        |
  |   15 |     1 | 280                                        |
  |   16 |     1 | 281                                        |
  |   17 |     1 | 282                                        |
  |   18 |     1 | 283                                        |
  |   19 |     1 | 284                                        |
  |   20 |     1 | 285                                        |
  |   21 |     1 | 286                                        |
  |   22 |     1 | 287                                        |
  |   23 |     1 | 288                                        |
  |   24 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 266 changes -> refresh 23 nodes in 23 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 267                                        |
  |    2 |     1 | 268                                        |
  |    3 |     1 | 269                                        |
  |    4 |     1 | 270                                        |
  |    5 |     1 | 271                                        |
  |    6 |     1 | 272                                        |
  |    7 |     1 | 273                                        |
  |    8 |     1 | 274                                        |
  |    9 |     1 | 275                                        |
  |   10 |     1 | 276                                        |
  |   11 |     1 | 277                                        |
  |   12 |     1 | 278                                        |
  |   13 |     1 | 279                                        |
  |   14 |     1 | 280                                        |
  |   15 |     1 | 281                                        |
  |   16 |     1 | 282                                        |
  |   17 |     1 | 283                                        |
  |   18 |     1 | 284                                        |
  |   19 |     1 | 285                                        |
  |   20 |     1 | 286                                        |
  |   21 |     1 | 287                                        |
  |   22 |     1 | 288                                        |
  |   23 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 267 changes -> refresh 22 nodes in 22 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 268                                        |
  |    2 |     1 | 269                                        |
  |    3 |     1 | 270                                        |
  |    4 |     1 | 271                                        |
  |    5 |     1 | 272                                        |
  |    6 |     1 | 273                                        |
  |    7 |     1 | 274                                        |
  |    8 |     1 | 275                                        |
  |    9 |     1 | 276                                        |
  |   10 |     1 | 277                                        |
  |   11 |     1 | 278                                        |
  |   12 |     1 | 279                                        |
  |   13 |     1 | 280                                        |
  |   14 |     1 | 281                                        |
  |   15 |     1 | 282                                        |
  |   16 |     1 | 283                                        |
  |   17 |     1 | 284                                        |
  |   18 |     1 | 285                                        |
  |   19 |     1 | 286                                        |
  |   20 |     1 | 287                                        |
  |   21 |     1 | 288                                        |
  |   22 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 268 changes -> refresh 21 nodes in 21 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 269                                        |
  |    2 |     1 | 270                                        |
  |    3 |     1 | 271                                        |
  |    4 |     1 | 272                                        |
  |    5 |     1 | 273                                        |
  |    6 |     1 | 274                                        |
  |    7 |     1 | 275                                        |
  |    8 |     1 | 276                                        |
  |    9 |     1 | 277                                        |
  |   10 |     1 | 278                                        |
  |   11 |     1 | 279                                        |
  |   12 |     1 | 280                                        |
  |   13 |     1 | 281                                        |
  |   14 |     1 | 282                                        |
  |   15 |     1 | 283                                        |
  |   16 |     1 | 284                                        |
  |   17 |     1 | 285                                        |
  |   18 |     1 | 286                                        |
  |   19 |     1 | 287                                        |
  |   20 |     1 | 288                                        |
  |   21 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 269 changes -> refresh 20 nodes in 20 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 270                                        |
  |    2 |     1 | 271                                        |
  |    3 |     1 | 272                                        |
  |    4 |     1 | 273                                        |
  |    5 |     1 | 274                                        |
  |    6 |     1 | 275                                        |
  |    7 |     1 | 276                                        |
  |    8 |     1 | 277                                        |
  |    9 |     1 | 278                                        |
  |   10 |     1 | 279                                        |
  |   11 |     1 | 280                                        |
  |   12 |     1 | 281                                        |
  |   13 |     1 | 282                                        |
  |   14 |     1 | 283                                        |
  |   15 |     1 | 284                                        |
  |   16 |     1 | 285                                        |
  |   17 |     1 | 286                                        |
  |   18 |     1 | 287                                        |
  |   19 |     1 | 288                                        |
  |   20 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 270 changes -> refresh 19 nodes in 19 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 271                                        |
  |    2 |     1 | 272                                        |
  |    3 |     1 | 273                                        |
  |    4 |     1 | 274                                        |
  |    5 |     1 | 275                                        |
  |    6 |     1 | 276                                        |
  |    7 |     1 | 277                                        |
  |    8 |     1 | 278                                        |
  |    9 |     1 | 279                                        |
  |   10 |     1 | 280                                        |
  |   11 |     1 | 281                                        |
  |   12 |     1 | 282                                        |
  |   13 |     1 | 283                                        |
  |   14 |     1 | 284                                        |
  |   15 |     1 | 285                                        |
  |   16 |     1 | 286                                        |
  |   17 |     1 | 287                                        |
  |   18 |     1 | 288                                        |
  |   19 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 271 changes -> refresh 18 nodes in 18 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 272                                        |
  |    2 |     1 | 273                                        |
  |    3 |     1 | 274                                        |
  |    4 |     1 | 275                                        |
  |    5 |     1 | 276                                        |
  |    6 |     1 | 277                                        |
  |    7 |     1 | 278                                        |
  |    8 |     1 | 279                                        |
  |    9 |     1 | 280                                        |
  |   10 |     1 | 281                                        |
  |   11 |     1 | 282                                        |
  |   12 |     1 | 283                                        |
  |   13 |     1 | 284                                        |
  |   14 |     1 | 285                                        |
  |   15 |     1 | 286                                        |
  |   16 |     1 | 287                                        |
  |   17 |     1 | 288                                        |
  |   18 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 272 changes -> refresh 17 nodes in 17 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 273                                        |
  |    2 |     1 | 274                                        |
  |    3 |     1 | 275                                        |
  |    4 |     1 | 276                                        |
  |    5 |     1 | 277                                        |
  |    6 |     1 | 278                                        |
  |    7 |     1 | 279                                        |
  |    8 |     1 | 280                                        |
  |    9 |     1 | 281                                        |
  |   10 |     1 | 282                                        |
  |   11 |     1 | 283                                        |
  |   12 |     1 | 284                                        |
  |   13 |     1 | 285                                        |
  |   14 |     1 | 286                                        |
  |   15 |     1 | 287                                        |
  |   16 |     1 | 288                                        |
  |   17 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 273 changes -> refresh 16 nodes in 16 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 274                                        |
  |    2 |     1 | 275                                        |
  |    3 |     1 | 276                                        |
  |    4 |     1 | 277                                        |
  |    5 |     1 | 278                                        |
  |    6 |     1 | 279                                        |
  |    7 |     1 | 280                                        |
  |    8 |     1 | 281                                        |
  |    9 |     1 | 282                                        |
  |   10 |     1 | 283                                        |
  |   11 |     1 | 284                                        |
  |   12 |     1 | 285                                        |
  |   13 |     1 | 286                                        |
  |   14 |     1 | 287                                        |
  |   15 |     1 | 288                                        |
  |   16 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 274 changes -> refresh 15 nodes in 15 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 275                                        |
  |    2 |     1 | 276                                        |
  |    3 |     1 | 277                                        |
  |    4 |     1 | 278                                        |
  |    5 |     1 | 279                                        |
  |    6 |     1 | 280                                        |
  |    7 |     1 | 281                                        |
  |    8 |     1 | 282                                        |
  |    9 |     1 | 283                                        |
  |   10 |     1 | 284                                        |
  |   11 |     1 | 285                                        |
  |   12 |     1 | 286                                        |
  |   13 |     1 | 287                                        |
  |   14 |     1 | 288                                        |
  |   15 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 275 changes -> refresh 14 nodes in 14 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 276                                        |
  |    2 |     1 | 277                                        |
  |    3 |     1 | 278                                        |
  |    4 |     1 | 279                                        |
  |    5 |     1 | 280                                        |
  |    6 |     1 | 281                                        |
  |    7 |     1 | 282                                        |
  |    8 |     1 | 283                                        |
  |    9 |     1 | 284                                        |
  |   10 |     1 | 285                                        |
  |   11 |     1 | 286                                        |
  |   12 |     1 | 287                                        |
  |   13 |     1 | 288                                        |
  |   14 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 276 changes -> refresh 13 nodes in 13 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 277                                        |
  |    2 |     1 | 278                                        |
  |    3 |     1 | 279                                        |
  |    4 |     1 | 280                                        |
  |    5 |     1 | 281                                        |
  |    6 |     1 | 282                                        |
  |    7 |     1 | 283                                        |
  |    8 |     1 | 284                                        |
  |    9 |     1 | 285                                        |
  |   10 |     1 | 286                                        |
  |   11 |     1 | 287                                        |
  |   12 |     1 | 288                                        |
  |   13 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 277 changes -> refresh 12 nodes in 12 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 278                                        |
  |    2 |     1 | 279                                        |
  |    3 |     1 | 280                                        |
  |    4 |     1 | 281                                        |
  |    5 |     1 | 282                                        |
  |    6 |     1 | 283                                        |
  |    7 |     1 | 284                                        |
  |    8 |     1 | 285                                        |
  |    9 |     1 | 286                                        |
  |   10 |     1 | 287                                        |
  |   11 |     1 | 288                                        |
  |   12 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 278 changes -> refresh 11 nodes in 11 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 279                                        |
  |    2 |     1 | 280                                        |
  |    3 |     1 | 281                                        |
  |    4 |     1 | 282                                        |
  |    5 |     1 | 283                                        |
  |    6 |     1 | 284                                        |
  |    7 |     1 | 285                                        |
  |    8 |     1 | 286                                        |
  |    9 |     1 | 287                                        |
  |   10 |     1 | 288                                        |
  |   11 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 279 changes -> refresh 10 nodes in 10 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 280                                        |
  |    2 |     1 | 281                                        |
  |    3 |     1 | 282                                        |
  |    4 |     1 | 283                                        |
  |    5 |     1 | 284                                        |
  |    6 |     1 | 285                                        |
  |    7 |     1 | 286                                        |
  |    8 |     1 | 287                                        |
  |    9 |     1 | 288                                        |
  |   10 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 280 changes -> refresh 9 nodes in 9 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 281                                        |
  |    2 |     1 | 282                                        |
  |    3 |     1 | 283                                        |
  |    4 |     1 | 284                                        |
  |    5 |     1 | 285                                        |
  |    6 |     1 | 286                                        |
  |    7 |     1 | 287                                        |
  |    8 |     1 | 288                                        |
  |    9 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 281 changes -> refresh 8 nodes in 8 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 282                                        |
  |    2 |     1 | 283                                        |
  |    3 |     1 | 284                                        |
  |    4 |     1 | 285                                        |
  |    5 |     1 | 286                                        |
  |    6 |     1 | 287                                        |
  |    7 |     1 | 288                                        |
  |    8 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 282 changes -> refresh 7 nodes in 7 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 283                                        |
  |    2 |     1 | 284                                        |
  |    3 |     1 | 285                                        |
  |    4 |     1 | 286                                        |
  |    5 |     1 | 287                                        |
  |    6 |     1 | 288                                        |
  |    7 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 283 changes -> refresh 6 nodes in 6 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 284                                        |
  |    2 |     1 | 285                                        |
  |    3 |     1 | 286                                        |
  |    4 |     1 | 287                                        |
  |    5 |     1 | 288                                        |
  |    6 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 284 changes -> refresh 5 nodes in 5 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 285                                        |
  |    2 |     1 | 286                                        |
  |    3 |     1 | 287                                        |
  |    4 |     1 | 288                                        |
  |    5 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 285 changes -> refresh 4 nodes in 4 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 286                                        |
  |    2 |     1 | 287                                        |
  |    3 |     1 | 288                                        |
  |    4 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 286 changes -> refresh 3 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 287                                        |
  |    2 |     1 | 288                                        |
  |    3 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 287 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 288                                        |
  |    2 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 288 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 262                                        |
  +------+-------+--------------------------------------------+

Node 289 changes -> refresh 2 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 100                                        |
  |    2 |     1 | 113                                        |
  +------+-------+--------------------------------------------+

Node 290 changes -> nothing depends on it, nothing to refresh

Node 291 changes -> nothing depends on it, nothing to refresh

Node 292 changes -> refresh 7 nodes in 3 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 293, 294                                   |
  |    2 |     3 | 295, 296, 297                              |
  |    3 |     2 | 298, 299                                   |
  +------+-------+--------------------------------------------+

Node 293 changes -> refresh 1 node in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     1 | 295                                        |
  +------+-------+--------------------------------------------+

Node 294 changes -> refresh 4 nodes in 2 steps
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 296, 297                                   |
  |    2 |     2 | 298, 299                                   |
  +------+-------+--------------------------------------------+

Node 295 changes -> nothing depends on it, nothing to refresh

Node 296 changes -> nothing depends on it, nothing to refresh

Node 297 changes -> refresh 2 nodes in 1 step
  +------+-------+--------------------------------------------+
  | Step | Count | Nodes to refresh (same step = in parallel) |
  +------+-------+--------------------------------------------+
  |    1 |     2 | 298, 299                                   |
  +------+-------+--------------------------------------------+

Node 298 changes -> nothing depends on it, nothing to refresh

Node 299 changes -> nothing depends on it, nothing to refresh

Schedule statistics:
  nodes with no dependents       : 72
  largest refresh set            : node 1 refreshes 171 node(s)
  longest dependency chain       : node 263 needs 26 sequential step(s)
  widest parallel step           : 25 nodes at once (change of node 1)
  total (node -> dependent) pairs: 8717  (= edges of the transitive closure)
```
