# CS-2102 Assignment 6 – Report on Design Decisions

This report explains the main decisions behind my Rust implementation of the two
dependency analyses (cycle detection and refresh schedules): which data structures I used,
which algorithms I picked and why, how cycles are handled before scheduling, and what the
program produced on the two provided graphs. Build and run instructions are in the top-level `README.md`.
The full outputs are in `output/provided/`.

---

## 1. Representing the graph

### 1.1 Adjacency lists, not an adjacency matrix

I store the graph as a vector of adjacency lists: `adj[u]` is a `Vec<usize>` holding every
`v` with an edge `u -> v`.

The deciding factor was sparsity. Graph 2 has 300 nodes but only 492 edges. A matrix would
need 300 × 300 = 90,000 cells, and fewer than 1% of them would be used. Adjacency lists take
O(V + E) memory instead of O(V²).

The bigger reason is speed. Every algorithm in this project spends almost all its time
on one operation: "go through all successors of `u`". With lists, that costs only `u`'s
out-degree. With a matrix, it costs a full row of length V every time. So DFS, Tarjan and
Kahn's algorithm all run in O(V + E) on lists, but would be O(V²) on a matrix.

The one thing a matrix does better is answering "is there an edge `u -> v`?" in O(1). I
almost never need that query. To keep it reasonably fast anyway, each list is kept **sorted**,
so the check is a binary search (O(log d) for out-degree d). Sorting also has two side
benefits:

- **No duplicate edges.** Inserting an edge that's already there is detected and ignored,
  so a repeated line in the input file can't create a parallel edge.
- **Deterministic output.** Successors are always visited in the same order, so the cycles
  and schedules come out identically on every run. That made the output easy to check and
  compare while testing.

### 1.2 Nodes as plain integers

Nodes are numbered `0..N-1` in the input, so I used `usize` directly as the node type
(`type NodeId = usize`). Any per-node information (visited flags, DFS colour, in-degree,
component number) can then be a plain `Vec` indexed by the node, which is much faster and
simpler than a `HashMap`. Edges are `(usize, usize)` tuples and a cycle is a `Vec<usize>`
listing its nodes in order. A self-loop is the one-element cycle `[u]`.

### 1.3 Respecting the file format

- **All N nodes are created from the header**, not just those that appear in an edge. This
  is what makes isolated nodes exist (graph 2 has 9 of them) and get their own
  (empty) refresh schedule.
- **Self-loops and edges in both directions are accepted as normal edges.** A self-loop
  `u u` is simply `u` in its own adjacency list. Graph 1 has one self-loop and graph 2 has
  four. Graph 2 also has six pairs of nodes with edges both ways.
- **Bad input gives an error message, not a crash**: an out-of-range node, a missing
  number, or an edge count that doesn't match the header. The program exits with status
  1 and says what was wrong.

### 1.4 A trait instead of a concrete type

I wrote the algorithms against a small trait, `DirectedGraph`, rather than against the
adjacency-list struct directly. An implementation only has to provide two things: the number
of nodes and the successor list of a node. Everything else (the edge list, predecessor
lists, self-loops, isolated nodes) has a default implementation built on those two.

This kept the algorithms independent of how the graph is stored: switching to a different
representation would only mean implementing two methods. I also put edge insertion and
deletion in a separate trait, `EditableGraph`, so the analysis functions only ever get
read access to the graph they're analysing.

---

## 2. Cycle detection

The assignment asks for two things here: whether the graph is acyclic, and "every cycle
found, listed node by node". I treated these as two different problems because they cost
very different amounts.

### 2.1 Is there a cycle? Depth-first search with three colours

Each node is white (not visited yet), grey (on the current DFS path) or black (finished).
A directed graph has a cycle exactly when the DFS finds an edge into a **grey** node, because
that edge leads back to a node on the current path. This runs in O(V + E) and also returns
an example cycle. For graph 1 the example it gives is `12 -> 18 -> 10 -> 12`.

Self-loops need no special case: while `u` is being explored it's grey, so the edge
`u -> u` is an edge into a grey node.

**Iterative, not recursive.** I wrote the DFS with an explicit stack instead of recursion.
A recursive DFS goes as deep as the longest path in the graph, and a long chain can overflow
Rust's call stack. It wouldn't on these graphs, but I didn't want correctness to depend on
the input size. One of my tests runs the analysis on a 300,000-node ring to check this.

### 2.2 Listing every cycle: Johnson's algorithm inside strongly connected components

Finding one cycle isn't enough, because the output must list all of them. I listed the
**simple** cycles (no repeated node), since any longer closed walk is just simple cycles
joined together.

The obvious approach (DFS from every node, recording every path that returns to its start)
finds each cycle once per node on it, and can explore an exponential number of dead-end
paths. I used **Johnson's algorithm** instead. It outputs each simple cycle exactly once
and takes O((V + E)(C + 1)) time for C cycles, so the cost depends on how many cycles there
actually are, not on how many paths it might have explored.

Before running Johnson, I split the graph into **strongly connected components (SCCs)**
using Tarjan's algorithm (also iterative, O(V + E)). Every cycle lies entirely inside one
SCC, because all nodes on a cycle can reach each other. So the cycle search only needs to
run inside the SCCs that actually contain a cycle: those with more than one node, or a
single node with a self-loop. Every other node is skipped. In graph 2 only 13 SCCs contain
cycles (sizes 27, 12, 9, 8, 8, 5, 4, 3, 2, 1, 1, 1, 1). The remaining nodes never
enter the cycle search.

**Limit on the number of cycles.** A graph can have exponentially many simple cycles (a
complete directed graph on n nodes has more than (n−1)! of them), so listing all of them can
be infeasible. I added a `--max-cycles` option (default 1,000,000). If the limit is reached,
the report says the list is incomplete and the program still makes the graph acyclic
correctly (see 3.3). The provided graphs are far below the limit: 5 and 26 cycles.

**Readable listing.** Each cycle is rotated to start at its smallest node and the list is
sorted by length and then by node numbers. Without this, the same cycle could be printed as
`10 -> 12 -> 18`, `12 -> 18 -> 10` or `18 -> 10 -> 12` depending on where the search started,
which makes the output hard to compare between runs.

---

## 3. What to do with cycles before scheduling

### 3.1 Why cycles are a problem

The refresh schedule says which nodes must be recomputed, and in what order, when a node
changes. On a cycle there is no valid order: if `a -> b -> a`, then `b` has to wait for `a`
and `a` has to wait for `b`. So the schedule is only defined on a DAG, and both provided
graphs contain cycles.

### 3.2 My choice: report the cycles, then delete one edge per cycle

The program:

1. reports every simple cycle (section 2.2),
2. deletes edges until no cycle is left, never more than one per cycle,
3. computes the schedules on the resulting acyclic graph and checks that it really is
   acyclic before continuing.

To choose the edges, I used a **greedy rule**: repeatedly delete the edge that lies on the
most cycles that aren't broken yet (ties go to the smallest edge, for deterministic output).
The point is that one well-chosen edge can break several cycles at once, so fewer
dependencies get thrown away. In graph 1, deleting `18 -> 10` breaks cycles 3 and 4 together,
so 4 edges are enough for 5 cycles. In graph 2, `147 -> 148` lies on three cycles; overall
19 edges break all 26 cycles. Every deleted edge breaks at least one cycle, so the "at most
one edge per cycle" condition always holds. The report prints each deleted edge and which
cycles it breaks, so the reader can check it.

### 3.3 Limitations and the alternative I considered

- **Greedy isn't guaranteed to be optimal.** Finding the smallest set of edges whose removal
  makes a graph acyclic (the minimum feedback arc set) is NP-hard, so I didn't try to find
  the true minimum. Greedy is fast and, on these graphs, removes noticeably fewer edges than
  one per cycle.
- **Deleting an edge removes a real dependency.** The schedules are correct for the acyclic
  graph, not for the original one. That's why the report lists exactly which edges were
  deleted.
- **If the cycle list was cut off by `--max-cycles`**, some cycles were never seen by the
  greedy step. In that case the program also deletes the DFS back edges that are left.
  Deleting all back edges always leaves a DAG, so the schedules are still well-defined.

The alternative was to **collapse each SCC into a single "super-node"** that is refreshed as
one unit. That keeps every dependency, but the schedule becomes coarser: for graph 2,
27 nodes would be treated as a single block. I chose edge deletion because the assignment
suggests breaking one edge per cycle, and because it keeps a separate schedule for every
individual node.

---

## 4. Refresh schedules

### 4.1 What a schedule means

I read an edge `u -> v` as "`v` depends on `u`": when `u` changes, `v` must be recomputed.
So when node `x` changes, the nodes to refresh are exactly the nodes **reachable** from `x`.
The schedule groups them into **steps**: every node in a step depends only on `x` and on
nodes in earlier steps. Nodes in the same step don't depend on each other, so they can be
refreshed in parallel, and each step starts after the previous one finishes.

### 4.2 Longest path, not shortest path

The key decision is which step each node goes in. The obvious idea is breadth-first search,
putting each node in the step equal to its shortest distance from `x`. **That's wrong.**
Take the edges `x -> a`, `x -> b`, `b -> a`. BFS puts both `a` and `b` at distance 1, so it
would refresh them in parallel. But `a` depends on `b`, so `a` would be recomputed with `b`'s
old value.

The correct step for a node is the length of the **longest** path from `x` to it. Then
every node it depends on is in an earlier step. This also gives the fewest steps possible:
a node at the end of a chain of length k can't be refreshed before step k. I have a test
for exactly this three-node example.

### 4.3 Kahn's algorithm on the reachable part

To compute the longest-path steps for a node `x`:

1. Find every node reachable from `x` (DFS).
2. Count, for each reachable node, how many incoming edges it has *from other reachable
   nodes* (its in-degree in that subgraph).
3. Run Kahn's topological sort one layer at a time. The first step is every node whose only
   dependency is `x`. Removing a step lowers the in-degrees of its successors, and the nodes
   that reach zero form the next step.

A node only enters a step once all of its predecessors are done, which is exactly the
longest-path rule. The cost is proportional to the nodes reachable from `x` and their edges,
not the whole graph. Within each step the nodes are sorted, for readable and repeatable output.

**Reusing memory across nodes.** The program computes a schedule for every one of the N
nodes. Allocating fresh arrays of size N each time would cost O(N²) just in allocation and
clearing. Instead, a `Scheduler` object keeps its arrays between calls and uses an
**epoch counter**: a node counts as "seen" only if its stamp equals the current epoch, so
starting a new schedule just means incrementing the counter instead of clearing the array.

A schedule is only valid on a DAG, so the scheduler returns an error instead of a wrong
answer if a cycle is reachable from `x`. After step 3.2 this can't happen, but it's a cheap
safety check.

---

## 5. Output format

The assignment asks for the full output with nothing trimmed, which for graph 2 is 300
schedules. I organised it so it can still be read without getting lost:

- **A summary at the top**: whether there are cycles, how many edges were deleted, and the
  largest and longest schedules.
- **Three numbered parts**: graph facts, cycle detection (every cycle, plus which cycles each
  deleted edge breaks), and the refresh schedules.
- **One table per node**, one row per step, with a count column. Long steps wrap onto extra
  rows instead of producing very long lines.
- The run time goes to standard error, so the report itself is byte-for-byte identical
  between runs.

---

## 6. Results on the provided graphs

| | graph1_simple_50 | graph2_complex_300 |
|---|---|---|
| nodes / edges | 50 / 65 | 300 / 492 |
| self-loops / isolated nodes | 1 / 2 | 4 / 9 |
| SCCs containing a cycle | 4 | 13 |
| simple cycles | 5 (lengths 1–4) | 26 (lengths 1–27) |
| edges deleted to break them | 4 | 19 |
| nodes with nothing to refresh | 11 | 72 |
| largest refresh set | node 2 → 32 nodes | node 1 → 171 nodes |
| most steps in one schedule | node 0 → 11 steps | node 263 → 26 steps |
| widest single step | 4 nodes | 25 nodes |
| run time (release build) | under 1 ms | about 4 ms |

The 25-node step in graph 2 shows why grouping matters: after node 1 changes, step 10
alone can refresh 25 nodes at the same time.

---

## 7. Testing

I wrote 20 automated tests (`cargo test`). The most useful ones compare my algorithms
against simple brute-force versions on many random graphs:

- **Cycles:** on random small graphs, the set of cycles from Johnson's algorithm matches a
  brute-force DFS search exactly. Every listed cycle uses real edges and repeats no node.
- **Known counts:** a ring has exactly one cycle, disjoint rings give one each, acyclic
  structures (path, tree, grid) give none, and a complete directed graph gives exactly the
  number predicted by the formula.
- **Schedules:** on random DAGs, every schedule contains exactly the reachable nodes, and
  every edge between two scheduled nodes goes from an earlier step to a later one, and no
  node is placed later than necessary (each has a predecessor in the step just before it).
- **Edge cases:** the example from the assignment, self-loops and two-node cycles, the
  longest-path vs shortest-path example, a truncated cycle listing, and a 300,000-node
  ring to check there's no stack overflow.

---

## 8. What I would improve

- Offer the SCC-collapsing approach (section 3.3) as an option, so the schedule can keep
  every dependency when that matters more than detail.
- Try a better feedback-arc-set heuristic than greedy, and compare how many edges each
  one removes.
- For very large graphs, compute all schedules together in reverse topological order
  instead of separately per node, since nearby nodes share most of their reachable sets.

---

*AI use: this project's code and this report were written with help from an AI assistant
(Claude), as permitted for this assignment.*
