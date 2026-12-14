//! Boundary rules: parts of the tree that may not be imported from outside,
//! and layers that may only import their own layer or a lower one.

use crate::config::Layer;
use crate::graph::Graph;
use crate::metrics::{BoundaryViolation, Counts, Findings, Offenders, FINDINGS};
use crate::patterns::Patterns;

/// The `packages` and `layers` of `ascore.toml`, ready to match paths.
pub struct Rules {
    packages: Vec<Patterns>,
    layers: Vec<(String, Patterns)>,
}

impl Rules {
    pub fn new(packages: &[String], layers: &[Layer]) -> Result<Self, String> {
        Ok(Self {
            // One matcher per pattern: a file belongs to the first package
            // whose pattern matches it.
            packages: packages
                .iter()
                .map(|p| Patterns::new(std::slice::from_ref(p), "packages"))
                .collect::<Result<_, _>>()?,
            layers: layers
                .iter()
                .map(|layer| Ok((layer.name.clone(), Patterns::new(&layer.paths, "layers")?)))
                .collect::<Result<_, String>>()?,
        })
    }

    /// Whether any rule is configured; without one the metric is not measured.
    pub fn is_empty(&self) -> bool {
        self.packages.is_empty() && self.layers.is_empty()
    }

    fn package_of(&self, path: &str) -> Option<usize> {
        self.packages.iter().position(|p| p.matches(path))
    }

    fn layer_of(&self, path: &str) -> Option<usize> {
        self.layers.iter().position(|(_, p)| p.matches(path))
    }
}

/// The edges of the graph (type-only ones included) that break a rule, one
/// violation per edge, the package rule first. Sorted by importer, then by
/// imported file.
pub fn violations(graph: &Graph, rules: &Rules) -> Vec<BoundaryViolation> {
    let package: Vec<Option<usize>> = graph.paths.iter().map(|p| rules.package_of(p)).collect();
    let layer: Vec<Option<usize>> = graph.paths.iter().map(|p| rules.layer_of(p)).collect();
    let mut found: Vec<BoundaryViolation> = Vec::new();
    for &(from, to, _) in &graph.edges {
        let (f, t) = (from as usize, to as usize);
        let rule = if package[t].is_some() && package[t] != package[f] {
            "crosses a package boundary".to_string()
        } else if let (Some(importer), Some(imported)) = (layer[f], layer[t])
            && imported > importer
        {
            format!("{} imports {}", rules.layers[importer].0, rules.layers[imported].0)
        } else {
            continue;
        };
        found.push(BoundaryViolation {
            from: graph.paths[f].clone(),
            to: graph.paths[t].clone(),
            rule,
        });
    }
    found.sort_by(|a, b| a.from.cmp(&b.from).then_with(|| a.to.cmp(&b.to)));
    found
}

/// `1 − sqrt(violating edges / edges)`; not measured without rules or edges.
pub fn metric(
    graph: &Graph,
    findings: &Findings,
    counts: &mut Counts,
    offenders: &mut Offenders,
) -> Option<f64> {
    let violations = findings.boundaries.as_ref()?;
    counts.boundary_violations = violations.len() as u64;
    offenders.boundary_violations = violations.iter().take(FINDINGS).cloned().collect();
    (!graph.edges.is_empty())
        .then(|| 1.0 - (violations.len() as f64 / graph.edges.len() as f64).sqrt())
}
