//! Offline comparison over strict contracts. Binding changes stand on their own.
use crate::{
    artifact::Digest,
    authority::Witness,
    contract::Contract,
    manifest::{Binding, Entry},
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display},
};

#[derive(Serialize, Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Classification {
    ComponentSet,
    ArtifactIdentity,
    BindingOrPath,
    AuthorityExpansion,
    AuthorityReduction,
    ExecutionSemantics,
    Entrypoint,
    CompositionIdentity,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BindingEdit {
    Added,
    Removed,
    Retargeted,
    InterfaceChanged,
    RetargetedAndInterfaceChanged,
}

#[derive(Serialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change<'a> {
    Component {
        component: &'a str,
        added: bool,
    },
    Artifact {
        component: &'a str,
        previous: &'a Digest,
        candidate: &'a Digest,
    },
    Binding {
        edit: BindingEdit,
        previous: Option<&'a Binding>,
        candidate: Option<&'a Binding>,
    },
    Grant {
        component: &'a str,
        capability: &'a str,
        added: bool,
        candidate_indirect_holders: Vec<&'a str>,
    },
    Indirect {
        component: &'a str,
        capability: &'a str,
        previous: Vec<Witness<'a>>,
        candidate: Vec<Witness<'a>>,
    },
    Entrypoint {
        previous: Option<&'a Entry>,
        candidate: Option<&'a Entry>,
    },
    Engine {
        previous: &'a str,
        candidate: &'a str,
    },
    Composition {
        previous: &'a str,
        candidate: &'a str,
    },
}

#[derive(Serialize)]
pub struct Diff<'a> {
    schema_version: u32,
    previous: &'a Digest,
    candidate: &'a Digest,
    pub changes: Vec<Change<'a>>,
    classifications: BTreeSet<Classification>,
}

fn union<'a, V>(a: &BTreeMap<&'a str, V>, b: &BTreeMap<&'a str, V>) -> BTreeSet<&'a str> {
    a.keys().chain(b.keys()).copied().collect()
}

impl<'a> Diff<'a> {
    pub fn compare(old: &'a Contract, new: &'a Contract) -> Self {
        use Classification::*;
        let a = old.payload();
        let b = new.payload();
        let mut diff = Self {
            schema_version: 1,
            previous: old.id(),
            candidate: new.id(),
            changes: vec![],
            classifications: BTreeSet::new(),
        };
        if a.composition != b.composition {
            diff.add(
                CompositionIdentity,
                Change::Composition {
                    previous: &a.composition,
                    candidate: &b.composition,
                },
            );
        }
        if a.wasmtime != b.wasmtime {
            diff.add(
                ExecutionSemantics,
                Change::Engine {
                    previous: &a.wasmtime,
                    candidate: &b.wasmtime,
                },
            );
        }
        if a.entrypoint != b.entrypoint {
            diff.add(
                Entrypoint,
                Change::Entrypoint {
                    previous: a.entrypoint.as_ref(),
                    candidate: b.entrypoint.as_ref(),
                },
            );
        }
        // Schema 1 has exactly one service port per consumer. Compare the full
        // edge, including both interface identities, at that logical port.
        let ports = |c: &'a Contract| {
            c.payload()
                .bindings
                .iter()
                .map(|e| (e.consumer.as_str(), e))
                .collect::<BTreeMap<_, _>>()
        };
        let (left, right) = (ports(old), ports(new));
        for id in union(&left, &right) {
            let (previous, candidate) = (left.get(id).copied(), right.get(id).copied());
            if let Some(change) = binding_change(previous, candidate) {
                diff.add(BindingOrPath, change);
            }
        }
        let nodes = |c: &'a Contract| {
            c.payload()
                .components
                .iter()
                .map(|i| (i.id.as_str(), i))
                .collect::<BTreeMap<_, _>>()
        };
        let (left, right) = (nodes(old), nodes(new));
        let (old_graph, new_graph) = (old.graph(), new.graph());
        for component in union(&left, &right) {
            let (x, y) = (left.get(component), right.get(component));
            if let (Some(x), Some(y)) = (x, y) {
                if x.artifact_digest != y.artifact_digest {
                    diff.add(
                        ArtifactIdentity,
                        Change::Artifact {
                            component,
                            previous: &x.artifact_digest,
                            candidate: &y.artifact_digest,
                        },
                    );
                }
            } else {
                diff.add(
                    ComponentSet,
                    Change::Component {
                        component,
                        added: y.is_some(),
                    },
                );
            }
            let mut before = group(old_graph.holder_witnesses(component));
            let mut after = group(new_graph.holder_witnesses(component));
            let gx = x.map_or(&[][..], |i| i.grants.as_slice());
            let gy = y.map_or(&[][..], |i| i.grants.as_slice());
            for capability in gx.iter().chain(gy).collect::<BTreeSet<_>>() {
                let added = gy.contains(capability);
                if gx.contains(capability) != added {
                    diff.add(
                        if added {
                            AuthorityExpansion
                        } else {
                            AuthorityReduction
                        },
                        Change::Grant {
                            component,
                            capability,
                            added,
                            candidate_indirect_holders: after
                                .get(capability.as_str())
                                .into_iter()
                                .flatten()
                                .map(|w| w.holder)
                                .collect(),
                        },
                    );
                }
            }
            for capability in union(&before, &after) {
                let previous = before.remove(capability).unwrap_or_default();
                let candidate = after.remove(capability).unwrap_or_default();
                if previous != candidate {
                    let holders =
                        |ws: &[Witness<'a>]| ws.iter().map(|w| w.holder).collect::<BTreeSet<_>>();
                    let (p, c) = (holders(&previous), holders(&candidate));
                    if !c.is_subset(&p) {
                        diff.classifications.insert(AuthorityExpansion);
                    }
                    if !p.is_subset(&c) {
                        diff.classifications.insert(AuthorityReduction);
                    }
                    diff.add(
                        BindingOrPath,
                        Change::Indirect {
                            component,
                            capability,
                            previous,
                            candidate,
                        },
                    );
                }
            }
        }
        diff
    }
    fn add(&mut self, kind: Classification, change: Change<'a>) {
        self.classifications.insert(kind);
        self.changes.push(change);
    }
}

// Both records address the same logical consumer port. Keeping this comparison
// independent of registry validation also permits graph-level interface tests.
fn binding_change<'a>(
    previous: Option<&'a Binding>,
    candidate: Option<&'a Binding>,
) -> Option<Change<'a>> {
    use BindingEdit::*;
    let edit = match (previous, candidate) {
        (Some(a), Some(b)) => match (
            a.provider != b.provider,
            a.import != b.import || a.export != b.export,
        ) {
            (true, true) => RetargetedAndInterfaceChanged,
            (true, false) => Retargeted,
            (false, true) => InterfaceChanged,
            (false, false) => return None,
        },
        (Some(_), None) => Removed,
        (None, Some(_)) => Added,
        (None, None) => return None,
    };
    Some(Change::Binding {
        edit,
        previous,
        candidate,
    })
}

fn group(witnesses: Vec<Witness<'_>>) -> BTreeMap<&str, Vec<Witness<'_>>> {
    let mut groups = BTreeMap::new();
    for w in witnesses {
        groups.entry(w.capability).or_insert_with(Vec::new).push(w);
    }
    groups
}

fn edge(b: Option<&Binding>) -> String {
    b.map_or_else(
        || "none".into(),
        |b| {
            format!(
                "{} [{}] -> {} [{}]",
                b.consumer, b.import, b.provider, b.export
            )
        },
    )
}
fn paths(ws: &[Witness<'_>]) -> String {
    if ws.is_empty() {
        return "unreachable".into();
    }
    ws.iter()
        .map(|w| {
            w.bindings
                .iter()
                .map(|b| b.consumer.as_str())
                .chain([w.holder, w.capability])
                .collect::<Vec<_>>()
                .join(" -> ")
        })
        .collect::<Vec<_>>()
        .join(", ")
}
impl Display for Diff<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Previous: {}\nCandidate: {}",
            self.previous, self.candidate
        )?;
        for change in &self.changes {
            match change {
                Change::Component { component, added } => writeln!(
                    f,
                    "Component {} {component}",
                    if *added { "added" } else { "removed" }
                )?,
                Change::Artifact {
                    component,
                    previous,
                    candidate,
                } => writeln!(f, "Artifact {component}: {previous} => {candidate}")?,
                Change::Grant {
                    component,
                    capability,
                    added,
                    candidate_indirect_holders,
                } => {
                    write!(
                        f,
                        "Direct grant {} {component} -> {capability}",
                        if *added { "added" } else { "removed" }
                    )?;
                    if !candidate_indirect_holders.is_empty() {
                        write!(
                            f,
                            " (candidate indirect holders: {})",
                            candidate_indirect_holders.join(", ")
                        )?;
                    }
                    writeln!(f)?;
                }
                Change::Binding {
                    previous,
                    candidate,
                    ..
                } => writeln!(f, "Binding: {} => {}", edge(*previous), edge(*candidate))?,
                Change::Indirect {
                    component,
                    capability,
                    previous,
                    candidate,
                } => writeln!(
                    f,
                    "Potential indirect {component} / {capability}: {} => {}",
                    paths(previous),
                    paths(candidate)
                )?,
                Change::Engine {
                    previous,
                    candidate,
                } => writeln!(f, "Wasmtime: {previous} => {candidate}")?,
                Change::Composition {
                    previous,
                    candidate,
                } => writeln!(f, "Composition: {previous} => {candidate}")?,
                Change::Entrypoint {
                    previous,
                    candidate,
                } => {
                    let name = |e: Option<&Entry>| {
                        e.map_or_else(
                            || "none".into(),
                            |e| format!("{}.{}", e.component, e.export),
                        )
                    };
                    writeln!(f, "Entrypoint: {} => {}", name(*previous), name(*candidate))?;
                }
            }
        }
        if self.changes.is_empty() {
            writeln!(f, "No semantic change")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changed_interfaces_at_the_same_logical_port() {
        let old = Binding {
            consumer: "client".into(),
            import: "in".into(),
            provider: "server".into(),
            export: "out".into(),
        };
        for (import, provider, export, expected) in [
            ("new-in", "server", "out", BindingEdit::InterfaceChanged),
            ("in", "server", "new-out", BindingEdit::InterfaceChanged),
            (
                "in",
                "other",
                "new-out",
                BindingEdit::RetargetedAndInterfaceChanged,
            ),
            ("in", "other", "out", BindingEdit::Retargeted),
        ] {
            let new = Binding {
                import: import.into(),
                provider: provider.into(),
                export: export.into(),
                ..old.clone()
            };
            assert!(
                matches!(binding_change(Some(&old),Some(&new)),Some(Change::Binding{edit,..}) if edit==expected)
            );
        }
    }
}
