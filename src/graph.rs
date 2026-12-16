//! The file dependency graph and the graph algorithms the metrics need.

/// How an import reaches run time. The order is the order of strength: when
/// several imports join the same two files, the strongest one is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeKind {
    /// The import exists at run time.
    Value,
    /// The import runs only when a function is called, not when the file is
    /// loaded (Python's import inside a function).
    Lazy,
    /// The compiler erases it because the file uses the name only as a type,
    /// but the file does not say so with `import type`.
    Unmarked,
    /// Written as `import type` (or otherwise explicit).
    Marked,
}

/// Files and the imports between them. Files are numbered in path order and
/// every list is sorted, so two scans of one tree give identical graphs.
#[derive(Debug, Clone)]
pub struct Graph {
    pub paths: Vec<String>,
    /// `(importer, imported, kind)`, unique per pair, without self-imports.
    pub edges: Vec<(u32, u32, EdgeKind)>,
    /// The files an import runs on the way to its target without naming them
    /// (Python's `import a.b.c` runs `a/__init__.py`). They can close a cycle,
    /// but nobody wrote them, so nothing else is measured on them.
    pub package_edges: Vec<(u32, u32, EdgeKind)>,
    /// Per file, the files that run before it whoever imports it: the
    /// `__init__.py` of each Python package around it.
    pub enclosing: Vec<Vec<u32>>,
    /// Per file: exported declarations, and how many of them are abstract.
    pub exports: Vec<(u32, u32)>,
}

impl Graph {
    /// Builds a graph from raw import pairs: duplicates are merged (the
    /// strongest kind of import between two files wins) and self-imports
    /// dropped.
    pub fn new(paths: Vec<String>, mut edges: Vec<(u32, u32, EdgeKind)>, exports: Vec<(u32, u32)>) -> Self {
        edges.retain(|&(from, to, _)| from != to);
        // The strongest kind sorts first, so it survives the dedup.
        edges.sort_unstable();
        edges.dedup_by(|later, earlier| later.0 == earlier.0 && later.1 == earlier.1);
        let enclosing = vec![Vec::new(); paths.len()];
        Self { paths, edges, package_edges: Vec::new(), enclosing, exports }
    }

    pub fn len(&self) -> usize {
        self.paths.len()
    }

    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    /// Outgoing neighbours per file, over the edges of a kind up to `weakest`.
    pub fn successors(&self, weakest: EdgeKind) -> Vec<Vec<u32>> {
        let mut out = vec![Vec::new(); self.len()];
        for &(from, to, kind) in &self.edges {
            if kind <= weakest {
                out[from as usize].push(to);
            }
        }
        out
    }

    /// Like `successors`, with the package edges: every file that runs because
    /// of an import. Unique per file, as a cycle count needs them.
    pub fn loaded(&self, weakest: EdgeKind) -> Vec<Vec<u32>> {
        let mut out = self.successors(weakest);
        for &(from, to, kind) in &self.package_edges {
            if kind <= weakest && from != to {
                out[from as usize].push(to);
            }
        }
        for list in &mut out {
            list.sort_unstable();
            list.dedup();
        }
        out
    }

    /// The directory of a file, `"."` for the root.
    pub fn directory(&self, file: usize) -> &str {
        match self.paths[file].rfind('/') {
            Some(slash) => &self.paths[file][..slash],
            None => ".",
        }
    }
}

/// Strongly connected components: groups of files that all reach each other.
pub struct Components {
    /// Component number of each file.
    pub of: Vec<u32>,
    /// Files of each component, ascending. Components are numbered so that
    /// every component only depends on components with a smaller number.
    pub members: Vec<Vec<u32>>,
}

/// Tarjan's algorithm, iterative so a long import chain cannot overflow the stack.
pub fn components(successors: &[Vec<u32>]) -> Components {
    const UNVISITED: u32 = u32::MAX;
    let n = successors.len();
    let mut index = vec![UNVISITED; n];
    let mut low = vec![0u32; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<u32> = Vec::new();
    let mut of = vec![0u32; n];
    let mut members: Vec<Vec<u32>> = Vec::new();
    let mut next = 0u32;
    // (file, position in its successor list)
    let mut work: Vec<(u32, usize)> = Vec::new();

    for start in 0..n as u32 {
        if index[start as usize] != UNVISITED {
            continue;
        }
        work.push((start, 0));
        while let Some(&mut (v, ref mut position)) = work.last_mut() {
            let vi = v as usize;
            if *position == 0 {
                index[vi] = next;
                low[vi] = next;
                next += 1;
                stack.push(v);
                on_stack[vi] = true;
            }
            if let Some(&w) = successors[vi].get(*position) {
                *position += 1;
                let wi = w as usize;
                if index[wi] == UNVISITED {
                    work.push((w, 0));
                } else if on_stack[wi] {
                    low[vi] = low[vi].min(index[wi]);
                }
                continue;
            }
            work.pop();
            if let Some(&(parent, _)) = work.last() {
                low[parent as usize] = low[parent as usize].min(low[vi]);
            }
            if low[vi] == index[vi] {
                let mut group = Vec::new();
                loop {
                    let w = stack.pop().unwrap();
                    on_stack[w as usize] = false;
                    of[w as usize] = members.len() as u32;
                    group.push(w);
                    if w == v {
                        break;
                    }
                }
                group.sort_unstable();
                members.push(group);
            }
        }
    }
    Components { of, members }
}

/// The edges between components, as successor lists (unique, ascending).
pub fn condensation(successors: &[Vec<u32>], components: &Components) -> Vec<Vec<u32>> {
    let mut out = vec![Vec::new(); components.members.len()];
    for (from, targets) in successors.iter().enumerate() {
        let a = components.of[from];
        for &to in targets {
            let b = components.of[to as usize];
            if a != b {
                out[a as usize].push(b);
            }
        }
    }
    for list in &mut out {
        list.sort_unstable();
        list.dedup();
    }
    out
}

/// For every file, the number of other files it depends on, directly or not.
///
/// Exact (one bit set per component pair) up to `EXACT_LIMIT` components;
/// beyond that the memory would run into gigabytes, so the count is taken
/// from an evenly spaced sample of files and the rest are `None`.
pub fn transitive_dependencies(
    successors: &[Vec<u32>],
    components: &Components,
    dag: &[Vec<u32>],
) -> Vec<Option<u32>> {
    const EXACT_LIMIT: usize = 40_000;
    const SAMPLE: usize = 2_000;
    let n = successors.len();
    let count = components.members.len();
    let mut result = vec![None; n];

    if count <= EXACT_LIMIT {
        let words = count.div_ceil(64);
        let mut reach = vec![0u64; count * words];
        // Components only depend on smaller numbers, so one ascending pass
        // sees every dependency's set complete.
        for c in 0..count {
            let (done, rest) = reach.split_at_mut(c * words);
            let row = &mut rest[..words];
            row[c / 64] |= 1 << (c % 64);
            for &d in &dag[c] {
                let dep = &done[d as usize * words..(d as usize + 1) * words];
                for (target, source) in row.iter_mut().zip(dep) {
                    *target |= source;
                }
            }
            let mut files = 0u32;
            for (w, &word) in row.iter().enumerate() {
                let mut bits = word;
                while bits != 0 {
                    let d = w * 64 + bits.trailing_zeros() as usize;
                    files += components.members[d].len() as u32;
                    bits &= bits - 1;
                }
            }
            for &file in &components.members[c] {
                result[file as usize] = Some(files - 1);
            }
        }
        return result;
    }

    let step = n.div_ceil(SAMPLE).max(1);
    let mut seen = vec![u32::MAX; n];
    let mut queue: Vec<u32> = Vec::new();
    for start in (0..n).step_by(step) {
        queue.clear();
        queue.push(start as u32);
        seen[start] = start as u32;
        let mut head = 0;
        while head < queue.len() {
            let v = queue[head] as usize;
            head += 1;
            for &w in &successors[v] {
                if seen[w as usize] != start as u32 {
                    seen[w as usize] = start as u32;
                    queue.push(w);
                }
            }
        }
        result[start] = Some(queue.len() as u32 - 1);
    }
    result
}

/// The longest dependency chain below each component, counted in steps: a
/// file is one step and so is a whole cycle group. What a cycle costs is
/// measured by acyclicity and coupling; counting its files here as well
/// would charge the same tangle a third time.
pub fn chain_lengths(dag: &[Vec<u32>]) -> Vec<u32> {
    let mut length = vec![0u32; dag.len()];
    for c in 0..dag.len() {
        let below = dag[c].iter().map(|&d| length[d as usize]).max().unwrap_or(0);
        length[c] = below + 1;
    }
    length
}

/// log2 by linear interpolation between powers of two. Built from integer
/// operations and one division so that every platform gives the same bits,
/// which a libm `log2` does not promise.
pub fn log2_interpolated(n: u64) -> f64 {
    if n <= 1 {
        return 0.0;
    }
    let floor = 63 - n.leading_zeros() as u64;
    let base = 1u64 << floor;
    floor as f64 + (n - base) as f64 / base as f64
}
