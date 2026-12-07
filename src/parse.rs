//! Reading and writing the text format
//!
//! ```text
//! N M          <- number of nodes, number of edges
//! u v          <- M lines, a directed edge u -> v   (nodes are 0..N-1)
//! ```
//!
//! All `N` nodes exist even if they appear in no edge. Self-loops and edges in
//! both directions are legal. Blank lines are ignored.

use crate::graph::{AdjListGraph, DirectedGraph, EditableGraph};
use std::fmt;
use std::io::{self, Write};
use std::path::Path;

/// Result of parsing a graph file.
#[derive(Debug)]
pub struct ParsedGraph {
    pub graph: AdjListGraph,
    /// The `M` from the header line.
    pub declared_edges: usize,
    /// Edge lines that repeated an earlier edge (merged into one).
    pub duplicate_edges: usize,
}

#[derive(Debug)]
pub enum ParseError {
    Io(io::Error),
    MissingHeader,
    BadHeader(String),
    BadEdgeLine { line: usize, text: String },
    NodeOutOfRange { line: usize, node: usize, n: usize },
    EdgeCountMismatch { declared: usize, found: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Io(e) => write!(f, "I/O error: {e}"),
            ParseError::MissingHeader => write!(f, "file is empty: expected an 'N M' header line"),
            ParseError::BadHeader(t) => write!(f, "bad header line {t:?}: expected 'N M'"),
            ParseError::BadEdgeLine { line, text } => {
                write!(f, "line {line}: expected 'u v', found {text:?}")
            }
            ParseError::NodeOutOfRange { line, node, n } => {
                write!(f, "line {line}: node {node} is outside 0..{n}")
            }
            ParseError::EdgeCountMismatch { declared, found } => {
                write!(f, "header declares {declared} edges but the file has {found}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

impl From<io::Error> for ParseError {
    fn from(e: io::Error) -> Self {
        ParseError::Io(e)
    }
}

fn two_numbers(text: &str) -> Option<(usize, usize)> {
    let mut it = text.split_whitespace();
    let a = it.next()?.parse().ok()?;
    let b = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((a, b))
}

/// Parses the graph format from a string.
pub fn parse_graph(text: &str) -> Result<ParsedGraph, ParseError> {
    // (1-based line number, content) of the non-blank lines.
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty());

    let (_, header) = lines.next().ok_or(ParseError::MissingHeader)?;
    let (n, declared) = two_numbers(header).ok_or_else(|| ParseError::BadHeader(header.to_string()))?;

    let mut graph = AdjListGraph::new(n);
    let mut found = 0usize;
    let mut duplicates = 0usize;
    for (line, l) in lines {
        let (u, v) = two_numbers(l).ok_or_else(|| ParseError::BadEdgeLine {
            line,
            text: l.to_string(),
        })?;
        for node in [u, v] {
            if node >= n {
                return Err(ParseError::NodeOutOfRange { line, node, n });
            }
        }
        found += 1;
        if !graph.add_edge(u, v) {
            duplicates += 1;
        }
    }
    if found != declared {
        return Err(ParseError::EdgeCountMismatch { declared, found });
    }
    Ok(ParsedGraph {
        graph,
        declared_edges: declared,
        duplicate_edges: duplicates,
    })
}

/// Reads and parses the graph stored at `path`.
pub fn read_graph_file<P: AsRef<Path>>(path: P) -> Result<ParsedGraph, ParseError> {
    let text = std::fs::read_to_string(path)?;
    parse_graph(&text)
}

/// Writes `g` in the same text format (edges ordered by source, then target).
pub fn write_graph<G: DirectedGraph, W: Write>(g: &G, out: &mut W) -> io::Result<()> {
    writeln!(out, "{} {}", g.node_count(), g.edge_count())?;
    for u in g.nodes() {
        let mut targets = g.successors(u).to_vec();
        targets.sort_unstable();
        for v in targets {
            writeln!(out, "{u} {v}")?;
        }
    }
    Ok(())
}
