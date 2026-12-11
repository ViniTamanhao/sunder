//! Conservative reachability over labelled bindings and explicit grant edges.
use crate::{composition::Composition, manifest::Binding};
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};
use wasmtime::{Result, error::Context};

pub struct Graph<'a> {
    grants: BTreeMap<&'a str, &'a [String]>,
    outgoing: BTreeMap<&'a str, Vec<&'a Binding>>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Witness<'a> {
    pub capability: &'a str,
    pub holder: &'a str,
    pub bindings: Vec<&'a Binding>,
}

#[derive(Debug, Serialize)]
pub struct Authority<'a> {
    pub component: &'a str,
    pub direct_grants: &'a [String],
    pub potential_indirect: Vec<Witness<'a>>,
}

impl<'a> Graph<'a> {
    pub fn from_composition(policy: &'a Composition) -> Self {
        Self::new(
            policy
                .manifest
                .components
                .iter()
                .map(|(id, c)| (id.as_str(), c.capabilities.as_slice())),
            policy.bindings(),
        )
    }

    pub(crate) fn new(
        nodes: impl Iterator<Item = (&'a str, &'a [String])>,
        bindings: &'a [Binding],
    ) -> Self {
        let mut outgoing: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for b in bindings {
            outgoing.entry(&b.consumer).or_default().push(b);
        }
        for edges in outgoing.values_mut() {
            edges.sort();
        }
        let grants: BTreeMap<_, _> = nodes.collect();
        debug_assert!(
            bindings.iter().all(|b| {
                grants.contains_key(b.consumer.as_str()) && grants.contains_key(b.provider.as_str())
            }),
            "invalid graph state: binding references undeclared component"
        );
        Self { grants, outgoing }
    }

    pub fn components(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.grants.keys().copied()
    }

    pub fn authority(&self, id: &str) -> Result<Authority<'a>> {
        let (&component, &direct_grants) = self
            .grants
            .get_key_value(id)
            .with_context(|| format!("unknown component {id}"))?;
        let mut shortest = BTreeMap::new();
        for w in self.holder_witnesses(component) {
            shortest.entry(w.capability).or_insert(w);
        }
        Ok(Authority {
            component,
            direct_grants,
            potential_indirect: shortest.into_values().collect(),
        })
    }

    // BFS discovery order preserves the existing shortest-witness tie breaker.
    pub(crate) fn holder_witnesses(&self, origin: &'a str) -> Vec<Witness<'a>> {
        // Seed with edges so that a nonempty cycle back to the origin counts as indirect.
        let mut queue = VecDeque::new();
        let mut parents = BTreeMap::new();
        let mut witnesses = Vec::new();
        let expand = |node: &str,
                      queue: &mut VecDeque<&'a str>,
                      parents: &mut BTreeMap<&'a str, &'a Binding>| {
            for &edge in self.outgoing.get(node).into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(v) = parents.entry(&edge.provider)
                {
                    v.insert(edge);
                    queue.push_back(&edge.provider);
                }
            }
        };
        expand(origin, &mut queue, &mut parents);
        while let Some(holder) = queue.pop_front() {
            let grants = self.grants.get(holder).unwrap_or_else(|| {
                panic!("invalid graph state: binding provider {holder:?} missing from nodes")
            });
            for capability in *grants {
                let mut bindings = Vec::new();
                let mut at = holder;
                loop {
                    let edge = parents.get(at).unwrap_or_else(|| {
                        panic!("invalid graph state: missing BFS predecessor for {at:?}")
                    });
                    bindings.push(*edge);
                    at = &edge.consumer;
                    if at == origin {
                        break;
                    }
                }
                bindings.reverse();
                witnesses.push(Witness {
                    capability,
                    holder,
                    bindings,
                });
            }
            expand(holder, &mut queue, &mut parents);
        }
        witnesses
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn edge(a: &str, b: &str) -> Binding {
        Binding {
            consumer: a.into(),
            provider: b.into(),
            import: format!("to-{b}"),
            export: "svc".into(),
        }
    }

    #[test]
    fn reachability_and_witness_invariants() {
        let x = vec!["x".into()];
        let xy = vec!["x".into(), "y".into()];
        let nodes = [
            ("a", x.as_slice()),
            ("b", &[]),
            ("c", &[]),
            ("d", xy.as_slice()),
            ("alone", &[]),
        ];
        let mut edges = vec![
            edge("a", "c"),
            edge("c", "d"),
            edge("d", "a"),
            edge("b", "d"),
            edge("a", "b"),
            edge("d", "d"),
        ];
        let query = |edges: &[Binding]| {
            let g = Graph::new(nodes.into_iter(), edges);
            assert!(g.authority("absent").is_err());
            assert!(g.authority("alone").unwrap().potential_indirect.is_empty());
            let auth = g.authority("a").unwrap();
            assert_eq!(auth.direct_grants, x);
            for w in &auth.potential_indirect {
                let mut at = "a";
                for e in &w.bindings {
                    assert_eq!(at, e.consumer);
                    assert!(edges.contains(e));
                    at = &e.provider;
                }
                assert_eq!(at, w.holder);
                assert!(g.grants[at].iter().any(|c| c == w.capability));
            }
            serde_json::to_value(auth).unwrap()
        };
        let full = query(&edges);
        assert_eq!(full["potential_indirect"].as_array().unwrap().len(), 2);
        assert_eq!(
            full["potential_indirect"][1]["bindings"][0]["provider"],
            "b"
        );
        edges.reverse();
        assert_eq!(full, query(&edges));
        let g = Graph::new(nodes.into_iter(), &edges);
        assert_eq!(
            g.authority("d").unwrap().potential_indirect[0]
                .bindings
                .len(),
            1
        );
        assert!(g.authority("b").unwrap().direct_grants.is_empty());
        edges.retain(|b| b.consumer != "a");
        assert!(
            query(&edges)["potential_indirect"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        edges.push(edge("a", "d"));
        assert_eq!(
            query(&edges)["potential_indirect"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let stripped = Graph::new(nodes.into_iter().map(|(id, _)| (id, &[][..])), &edges);
        assert!(
            stripped
                .authority("a")
                .unwrap()
                .potential_indirect
                .is_empty()
        );
    }
}
