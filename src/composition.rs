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
    pub(crate) order: Vec<String>,
}

impl Composition {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        Self::load_inner(path, None).with_context(|| format!("manifest {}", path.display()))
    }

    pub(crate) fn load_inner(
        path: &Path,
        expected: Option<&BTreeMap<&str, &Digest>>,
    ) -> Result<Self> {
        let manifest = Manifest::parse(
            &String::from_utf8(crate::input::read(path, crate::input::MANIFEST)?)?,
            path.parent().unwrap_or(Path::new(".")),
        )?;
        let order = manifest.provider_order()?;
        let engine = Engine::default();
        let mut remaining = crate::input::TOTAL;
        let mut prepared = BTreeMap::new();
        for (id, decl) in &manifest.components {
            let pin = expected
                .map(|pins| {
                    pins.get(id.as_str())
                        .copied()
                        .with_context(|| format!("unapproved component {id}"))
                })
                .transpose()?;
            let checked = prepare(&engine, id, &decl.artifact, &manifest, pin, &mut remaining)
                .with_context(|| format!("component {id} artifact {}", decl.artifact.display()))?;
            prepared.insert(id.clone(), checked);
        }
        Ok(Self {
            manifest,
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
