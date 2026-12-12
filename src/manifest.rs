//! Schema 1 declarations. Only the artifact validator can create an executable composition.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use wasmtime::{Result, ensure};

pub const STORAGE: &str = "sunder:demo/storage@0.1.0";
pub const KV: &str = "sunder:demo/protected-kv@0.1.0";
pub const WRITE: &str = "protected-kv";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Manifest {
    pub(crate) schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub resources: crate::resources::Limits,
    pub components: BTreeMap<String, Declaration>,
    #[serde(default)]
    pub bindings: Vec<Binding>,
    pub entrypoint: Option<Entry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declaration {
    pub artifact: PathBuf,
    #[serde(default)]
    pub resources: crate::resources::Overrides,
    #[serde(default)]
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub consumer: String,
    pub import: String,
    pub provider: String,
    pub export: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub component: String,
    pub export: String,
}

fn identifier(id: &str) -> bool {
    id.len() <= 64
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

impl Manifest {
    pub(crate) fn parse(input: &str, directory: &Path) -> Result<Self> {
        let mut model: Self = toml::from_str(input)?;
        model.bindings.sort();
        model.validate_declarations()?;
        for (id, decl) in &mut model.components {
            decl.capabilities.sort();
            let path = decl.artifact.to_string_lossy();
            ensure!(
                !path.is_empty() && !path.contains("://"),
                "{id}: expected local artifact path, got {path:?}"
            );
            decl.artifact = directory.join(&decl.artifact);
        }
        Ok(model)
    }

    pub(crate) fn validate_declarations(&self) -> Result<()> {
        ensure!(
            self.schema_version == 1,
            "unsupported schema-version {}",
            self.schema_version
        );
        ensure!(
            identifier(&self.name),
            "invalid composition name {:?}",
            self.name
        );
        ensure!(
            !self.components.is_empty(),
            "composition requires components"
        );
        ensure!(self.components.len() <= 32, "too many components");
        ensure!(self.bindings.len() <= 32, "too many bindings");
        self.resources.validate()?;
        for (id, decl) in &self.components {
            self.resources
                .allocate(self.components.len(), &decl.resources)?;
            ensure!(identifier(id), "invalid component identity {id:?}");
            let mut seen = BTreeSet::new();
            for cap in &decl.capabilities {
                ensure!(cap == WRITE, "{id}: unknown capability {cap}");
                ensure!(seen.insert(cap.as_str()), "{id}: duplicate {cap} grant");
            }
        }
        if let Some(entry) = &self.entrypoint {
            ensure!(
                self.components.contains_key(&entry.component),
                "unknown entrypoint component {}",
                entry.component
            );
            ensure!(
                entry.export == "run",
                "{}: unsupported entrypoint {}",
                entry.component,
                entry.export
            );
        }
        let mut ports = BTreeSet::new();
        for b in &self.bindings {
            for id in [&b.consumer, &b.provider] {
                ensure!(
                    self.components.contains_key(id),
                    "binding {b:?}: unknown component {id}"
                );
            }
            ensure!(
                b.import == STORAGE && b.export == STORAGE,
                "unsupported interface in binding {b:?}"
            );
            ensure!(
                ports.insert((&b.consumer, &b.import)),
                "duplicate or conflicting binding {b:?}"
            );
        }
        Ok(())
    }

    /// Remove providers before their consumers. Unresolved nodes imply a cycle.
    pub(crate) fn provider_order(&self) -> Result<Vec<String>> {
        self.topology(true)
    }
    pub(crate) fn topology(&self, enforce_depth: bool) -> Result<Vec<String>> {
        // The registry admits one service import per consumer. Walk each chain
        // iteratively and append the uninitialized suffix in provider-first order.
        let providers: BTreeMap<_, _> = self
            .bindings
            .iter()
            .map(|b| (b.consumer.as_str(), b.provider.as_str()))
            .collect();
        let mut initialized = BTreeSet::new();
        let mut order = Vec::new();
        for root in self.components.keys() {
            let mut node = root.as_str();
            let mut chain = Vec::new();
            let mut positions = BTreeMap::new();
            while !initialized.contains(node) {
                if let Some(index) = positions.insert(node, chain.len()) {
                    chain.push(node);
                    wasmtime::bail!(
                        "binding cycle: {}; remove a binding before execution",
                        chain[index..].join(" -> ")
                    );
                }
                chain.push(node);
                let Some(provider) = providers.get(node) else {
                    break;
                };
                node = provider;
            }
            for id in chain.into_iter().rev() {
                initialized.insert(id);
                order.push(id.to_owned());
            }
        }
        if !enforce_depth {
            return Ok(order);
        }
        let mut depths = BTreeMap::new();
        for id in &order {
            let depth = if let Some(provider) = providers.get(id.as_str()) {
                depths
                    .get(provider)
                    .copied()
                    .ok_or_else(|| wasmtime::format_err!("invalid provider order"))?
                    + 1u64
            } else {
                0
            };
            ensure!(
                depth <= crate::resources::DEPTH,
                "topology exceeds call depth ceiling"
            );
            depths.insert(id.as_str(), depth);
        }
        Ok(order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: &str = include_str!("../examples/storage-demo/sunder.toml");

    #[test]
    fn schema_and_topology() {
        let parse = |s: &str| Manifest::parse(s, Path::new("/examples/demo"));
        let model = parse(BASE).unwrap();
        assert!(model.components["plugin"].capabilities.is_empty());
        assert!(
            model.components["plugin"]
                .artifact
                .starts_with("/examples/demo")
        );
        assert_eq!(model.provider_order().unwrap(), ["storage", "plugin"]);
        for invalid in [
            BASE.replace("version = 1", "version = 2"),
            BASE.replace("artifact =", "artfact ="),
            BASE.replace("components.plugin", "components.Plugin"),
            BASE.replace("protected-kv", "unknown"),
            BASE.replace("[\"protected-kv\"]", "[\"protected-kv\", \"protected-kv\"]"),
            BASE.replace(
                "../../target/wasm32-wasip2/release/sunder_plugin.wasm",
                "https://example.com/plugin.wasm",
            ),
            BASE.replace(
                "../../target/wasm32-wasip2/release/sunder_plugin.wasm",
                "file:///tmp/plugin.wasm",
            ),
            BASE.replace("../../target/wasm32-wasip2/release/sunder_plugin.wasm", ""),
            BASE.replace("consumer = \"plugin\"", "consumer = \"unknown\""),
            BASE.replace("export = \"run\"", "export = \"other\""),
            format!("{BASE}\n[components.plugin]"),
            format!(
                "{BASE}\n[[bindings]]{}",
                BASE.split("[[bindings]]").nth(1).unwrap()
            ),
            "[[".into(),
        ] {
            assert!(parse(&invalid).is_err(), "{invalid}");
        }
        assert!(
            parse(&BASE.replace("provider = \"storage\"", "provider = \"plugin\""))
                .unwrap()
                .provider_order()
                .is_err()
        );
    }
}
