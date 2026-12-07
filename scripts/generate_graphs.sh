#!/usr/bin/env bash
# Re-creates the sample graphs in data/generated/ (all >= 50 nodes and >= 40 edges).
# The random ones are seeded, so the files are identical on every run.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --bin gen_graphs
gen=./target/release/gen_graphs
mkdir -p data/generated

# determined structure
$gen path 60            > data/generated/struct_path_60.txt          # DAG, one long chain
$gen ring 60            > data/generated/struct_ring_60.txt          # exactly one cycle (length 60)
$gen rings 6 10         > data/generated/struct_rings_6x10.txt       # six disjoint 10-cycles
$gen tree 63 2          > data/generated/struct_tree_63.txt          # binary out-tree
$gen grid 8 8           > data/generated/struct_grid_8x8.txt         # DAG with many equal-length paths
$gen layered 6 10       > data/generated/struct_layered_6x10.txt     # 6 layers x 10 nodes, fully connected layers
$gen skip-chain 60      > data/generated/struct_skip_chain_60.txt    # paths of many different lengths
$gen complete-dag 50    > data/generated/struct_complete_dag_50.txt  # i -> j for all i < j

# random (N M SEED)
$gen random-dag 100 250 7     > data/generated/random_dag_100_250_seed7.txt
$gen random 60 75 1           > data/generated/random_digraph_60_75_seed1.txt
$gen random 60 90 2           > data/generated/random_digraph_60_90_seed2.txt
$gen random 60 110 3          > data/generated/random_digraph_60_110_seed3.txt   # 2771 simple cycles
$gen random 100 120 4         > data/generated/random_digraph_100_120_seed4.txt
$gen random-loops 100 130 5   > data/generated/random_loops_100_130_seed5.txt    # self-loops allowed
echo "graphs written to data/generated/"
