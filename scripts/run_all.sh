#!/usr/bin/env bash
# Builds the project, then runs the analysis on the two provided graphs and on the
# generated sample graphs, saving every report under output/.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release
mkdir -p output/provided output/generated

for f in data/provided/*.txt; do
    name="$(basename "$f" .txt)"
    echo "analysing $f"
    ./target/release/digraph_analysis "$f" > "output/provided/$name.out.txt"
done

for f in data/generated/*.txt; do
    name="$(basename "$f" .txt)"
    echo "analysing $f"
    ./target/release/digraph_analysis "$f" > "output/generated/$name.out.txt"
done
echo "done: reports are in output/"
