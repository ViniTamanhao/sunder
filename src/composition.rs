//! The only constructor validates all declarations and retains the prepared instances.
use crate::{
    artifact::Digest,
    manifest::{Binding, Entry, Manifest},
    runtime::{Prepared, prepare},
};
use std::{collections::BTreeMap, path::Path};
use wasmtime::{Engine, Result, error::Context};

pub struct Composition {
    pub(crate) manifest: Manifest,
    pub(crate) prepared: BTreeMap<String, Prepared>,
    pub(crate) allocations: BTreeMap<String, crate::resources::Allocation>,
    pub(crate) order: Vec<String>,
}

impl Composition {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        Self::load_inner(path, None).with_context(|| format!("manifest {}", path.display()))
    }

    pub(crate) fn load_inner(
        path: &Path,
        expected: Option<&crate::contract::Payload>,
    ) -> Result<Self> {
        let manifest = Manifest::parse(
            &String::from_utf8(crate::input::read(path, crate::input::MANIFEST)?)?,
            path.parent().unwrap_or(Path::new(".")),
        )?;
        let order = manifest.provider_order()?;
        let allocations = manifest
            .components
            .iter()
            .map(|(id, d)| {
                Ok((
                    id.clone(),
                    manifest
                        .resources
                        .allocate(manifest.components.len(), &d.resources)?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>>>()?;
        if let Some(p) = expected {
            let mut changes = String::new();
            for c in &p.components {
                if !manifest.components.contains_key(&c.id) {
                    changes.push_str(&format!("\nComponent removed {}", c.id));
                }
            }
            if p.entrypoint != manifest.entrypoint {
                let label = |e: &Option<Entry>| {
                    e.as_ref().map_or_else(
                        || "none".into(),
                        |e| format!("{}.{}", e.component, e.export),
                    )
                };
                changes.push_str(&format!(
                    "\nEntrypoint: {} => {}",
                    label(&p.entrypoint),
                    label(&manifest.entrypoint)
                ));
            }
            wasmtime::ensure!(changes.is_empty(), "contract mismatch{changes}");
            wasmtime::ensure!(
                p.composition == manifest.name
                    && p.entrypoint == manifest.entrypoint
                    && p.bindings == manifest.bindings
                    && p.components.len() == manifest.components.len(),
                "contract mismatch: composition, entrypoint, bindings or component set"
            );
            wasmtime::ensure!(
                p.resources.as_ref() == Some(&manifest.resources),
                "contract mismatch: resource policy"
            );
            for c in &p.components {
                wasmtime::ensure!(
                    manifest
                        .components
                        .get(&c.id)
                        .is_some_and(|d| d.capabilities == c.grants)
                        && allocations.get(&c.id) == c.allocation.as_ref(),
                    "contract mismatch: {} grants or allocation",
                    c.id
                );
            }
        }
        let engine = Engine::new(
            wasmtime::Config::new()
                .consume_fuel(true)
                .epoch_interruption(true)
                // Keep the engine guards and bounds checks. Allow relocation beyond the initial mapping.
                .memory_reservation(2 << 20)
                .memory_reservation_for_growth(2 << 20)
                .memory_may_move(true)
                .max_wasm_stack(128 << 10),
        )?;
        let mut remaining = crate::input::TOTAL;
        let mut prepared = BTreeMap::new();
        for (id, decl) in &manifest.components {
            let pin = expected
                .map(|pins| {
                    pins.components
                        .iter()
                        .find(|c| c.id == *id)
                        .map(|c| &c.artifact_digest)
                        .with_context(|| format!("unapproved component {id}"))
                })
                .transpose()?;
            let checked = prepare(&engine, id, &decl.artifact, &manifest, pin, &mut remaining)
                .with_context(|| format!("component {id} artifact {}", decl.artifact.display()))?;
            prepared.insert(id.clone(), checked);
        }
        Ok(Self {
            manifest,
            allocations,
            prepared,
            order,
        })
    }

    pub fn artifact_digest(&self, id: &str) -> Option<&Digest> {
        self.prepared.get(id).map(|p| &p.digest)
    }

    pub fn name(&self) -> &str {
        &self.manifest.name
    }
    pub fn bindings(&self) -> &[Binding] {
        &self.manifest.bindings
    }
    pub fn entrypoint(&self) -> Option<&Entry> {
        self.manifest.entrypoint.as_ref()
    }
    pub fn grants(&self, id: &str) -> Option<&[String]> {
        self.manifest
            .components
            .get(id)
            .map(|c| c.capabilities.as_slice())
    }
}
