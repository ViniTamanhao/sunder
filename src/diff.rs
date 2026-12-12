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
    ResourceLimitsRelaxed,
    ResourceLimitsTightened,
    ResourcePolicyChanged,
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
    Profile {
        previous_schema: u32,
        candidate_schema: u32,
        previous: &'a str,
        candidate: &'a str,
    },
    Resource {
        component: Option<&'a str>,
        field: &'static str,
        previous: Option<u64>,
        candidate: Option<u64>,
        classification: Classification,
    },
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

fn union<K: Ord + Copy, V>(a: &BTreeMap<K, V>, b: &BTreeMap<K, V>) -> BTreeSet<K> {
    a.keys().chain(b.keys()).copied().collect()
}

impl<'a> Diff<'a> {
    pub fn compare(old: &'a Contract, new: &'a Contract) -> Self {
        use Classification::*;
        let a = old.payload();
        let b = new.payload();
        let mut diff = Self {
            schema_version: 2,
            previous: old.id(),
            candidate: new.id(),
            changes: vec![],
            classifications: BTreeSet::new(),
        };
        if (a.schema_version, &a.adapter) != (b.schema_version, &b.adapter) {
            diff.add(
                ExecutionSemantics,
                Change::Profile {
                    previous_schema: a.schema_version,
                    candidate_schema: b.schema_version,
                    previous: &a.adapter,
                    candidate: &b.adapter,
                },
            );
        }
        macro_rules! compare_fields {
            ($component:expr, $left:expr, $right:expr, $($field:ident),+) => {{
                let left = $left;
                let right = $right;
                $(
                    let previous = left.map(|l| l.$field);
                    let candidate = right.map(|r| r.$field);
                    if previous != candidate {
                        let classification = match (previous, candidate) {
                            (Some(x), Some(y)) if x < y => ResourceLimitsRelaxed,
                            (Some(_), Some(_)) => ResourceLimitsTightened,
                            _ => ResourcePolicyChanged,
                        };
                        diff.add(classification, Change::Resource {
                            component: $component,
                            field: stringify!($field),
                            previous, candidate, classification,
                        });
                    }
                )+
            }}
        }
        compare_fields!(
            None,
            a.resources.as_ref(),
            b.resources.as_ref(),
            fuel,
            memory_bytes,
            table_elements,
            memories_per_store,
            tables_per_store,
            instances_per_store,
            max_host_calls,
            max_component_calls,
            max_call_depth,
            max_observations,
            max_protected_entries,
            deadline_ms
        );
        let left: BTreeMap<_, _> = a
            .components
            .iter()
            .map(|i| (i.id.as_str(), i.allocation.as_ref()))
            .collect();
        let right: BTreeMap<_, _> = b
            .components
            .iter()
            .map(|i| (i.id.as_str(), i.allocation.as_ref()))
            .collect();
        for id in union(&left, &right) {
            compare_fields!(
                Some(id),
                left.get(id).copied().flatten(),
                right.get(id).copied().flatten(),
                fuel,
                memory_bytes,
                table_elements
            );
        }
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
        for change in diff_bindings(&a.bindings, &b.bindings) {
            diff.add(BindingOrPath, change);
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

// Key bindings by (consumer, import) so multiple imports on one consumer
// cannot overwrite one another. Keeping edge comparison independent of
// registry validation also permits graph-level interface tests.
fn diff_bindings<'a>(old: &'a [Binding], new: &'a [Binding]) -> Vec<Change<'a>> {
    let ports = |bs: &'a [Binding]| {
        bs.iter()
            .map(|e| ((e.consumer.as_str(), e.import.as_str()), e))
            .collect::<BTreeMap<_, _>>()
    };
    let (left, right) = (ports(old), ports(new));
    union(&left, &right)
        .into_iter()
        .filter_map(|port| binding_change(left.get(&port).copied(), right.get(&port).copied()))
        .collect()
}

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
                Change::Profile {
                    previous_schema,
                    candidate_schema,
                    previous,
                    candidate,
                } => writeln!(
                    f,
                    "Execution profile: schema {previous_schema} {previous} => schema {candidate_schema} {candidate}"
                )?,
                Change::Resource {
                    component,
                    field,
                    previous,
                    candidate,
                    classification,
                } => {
                    let label =
                        |v: Option<u64>| v.map_or_else(|| "unrecorded".into(), |n| n.to_string());
                    let direction = match classification {
                        Classification::ResourceLimitsRelaxed => "relaxed",
                        Classification::ResourceLimitsTightened => "tightened",
                        _ => "policy changed",
                    };
                    writeln!(
                        f,
                        "Resource {} {field}: {} => {} ({direction})",
                        component
                            .map_or_else(|| "invocation".into(), |id| format!("component {id}")),
                        label(*previous),
                        label(*candidate)
                    )?;
                }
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
                    edit,
                    previous,
                    candidate,
                } => writeln!(
                    f,
                    "Binding: {} => {} ({})",
                    edge(*previous),
                    edge(*candidate),
                    match edit {
                        BindingEdit::Added => "added",
                        BindingEdit::Removed => "removed",
                        BindingEdit::Retargeted => "retargeted",
                        BindingEdit::InterfaceChanged => "interface changed",
                        BindingEdit::RetargetedAndInterfaceChanged => {
                            "retargeted and interface changed"
                        }
                    }
                )?,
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

    #[test]
    fn multiple_imports_on_one_consumer_do_not_overwrite() {
        let b = |import: &str, provider: &str, export: &str| Binding {
            consumer: "client".into(),
            import: import.into(),
            provider: provider.into(),
            export: export.into(),
        };
        let old = vec![
            b("svc-a", "p1", "out-a"),
            b("svc-b", "p2", "out-b"),
            b("svc-c", "p3", "out-c"),
        ];
        let new = vec![
            b("svc-a", "p1", "out-a2"),
            b("svc-b", "p4", "out-b"),
            b("svc-d", "p5", "out-d"),
        ];
        let changes = diff_bindings(&old, &new);
        let summary: Vec<_> = changes
            .iter()
            .map(|c| match c {
                Change::Binding {
                    edit,
                    previous,
                    candidate,
                } => (
                    edit,
                    previous.map(|e| e.import.as_str()),
                    candidate.map(|e| e.import.as_str()),
                ),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (&BindingEdit::InterfaceChanged, Some("svc-a"), Some("svc-a")),
                (&BindingEdit::Retargeted, Some("svc-b"), Some("svc-b")),
                (&BindingEdit::Removed, Some("svc-c"), None),
                (&BindingEdit::Added, None, Some("svc-d")),
            ]
        );
    }
}
