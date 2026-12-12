//! Bounded synchronous adapters. Each live export stays with its owning store.
use crate::{
    artifact::Digest,
    broker::Observations,
    composition::Composition,
    manifest::{KV, Manifest, STORAGE},
};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Mutex},
};
use wasmtime::{
    Engine, Result, Store, bail,
    component::{
        Component, ComponentExportIndex, HasSelf, InstancePre, Linker, TypedFunc,
        types::ComponentItem,
    },
    ensure,
    error::Context,
    format_err,
};

mod api {
    wasmtime::component::bindgen!({path:"wit", world:"plugin", imports:{default: trappable}});
}
use api::sunder::demo::{protected_kv, storage};

type SampleFunc = TypedFunc<(u16,), (Result<u32, ()>,)>;
type Provider = Arc<Mutex<Live>>;

struct Caller {
    id: String,
    policy: Arc<Composition>,
    observations: Arc<Mutex<Observations>>,
    provider: Option<Provider>,
}

impl Caller {
    fn observations(&self) -> Result<std::sync::MutexGuard<'_, Observations>> {
        self.observations
            .lock()
            .map_err(|_| format_err!("observations lock poisoned"))
    }
}

impl protected_kv::Host for Caller {
    fn put(&mut self, key: u32, value: u32) -> Result<Result<(), protected_kv::ErrorCode>> {
        Ok(
            if self.observations()?.put(&self.policy, &self.id, key, value) {
                Ok(())
            } else {
                Err(protected_kv::ErrorCode::PermissionDenied)
            },
        )
    }
}
impl storage::Host for Caller {
    fn record_sample(&mut self, sample: u16) -> Result<Result<u32, ()>> {
        let provider = self.provider.as_ref().context("unbound storage import")?;
        let mut live = provider
            .try_lock()
            .map_err(|_| format_err!("provider unavailable during synchronous call"))?;
        let id = live.store.data().id.clone();
        self.observations()?
            .calls
            .push((self.id.clone(), id.clone()));
        let func = live.service.context("missing validated service")?;
        Ok(func
            .call(&mut live.store, (sample,))
            .with_context(|| format!("{} calling {id}.record-sample", self.id))?
            .0)
    }
}

pub(crate) struct Prepared {
    pub(crate) digest: Digest,
    pre: InstancePre<Caller>,
    service: Option<ComponentExportIndex>,
    run: Option<ComponentExportIndex>,
}

fn sample_signature(item: ComponentItem, component: &Component, name: &str) -> Result<()> {
    let ComponentItem::ComponentFunc(func) = item else {
        bail!("{name}: expected function");
    };
    ensure!(
        !func.async_() && func.params().map(|(n, _)| n).eq(["sample"]),
        "{name}: expected synchronous function with sample parameter"
    );
    // The same pinned Wasmtime tuple type checker used by generated bindings.
    func.typecheck::<(u16,), (Result<u32, ()>,)>(&component.component_type().instance_type())
        .with_context(|| format!("{name}: expected (sample: u16) -> result<u32>"))
}

fn storage_interface(item: ComponentItem, component: &Component) -> Result<()> {
    let ComponentItem::ComponentInstance(interface) = item else {
        bail!("{STORAGE}: expected interface");
    };
    let mut exports = interface.exports(component.engine());
    ensure!(
        exports.len() == 1,
        "{STORAGE}: expected exactly record-sample"
    );
    let (name, item) = exports.next().context("missing record-sample")?;
    ensure!(name == "record-sample", "{STORAGE}: missing record-sample");
    sample_signature(item.ty, component, name)
}

pub(crate) fn prepare(
    engine: &Engine,
    id: &str,
    path: &Path,
    manifest: &Manifest,
    expected: Option<&Digest>,
    remaining: &mut usize,
) -> Result<Prepared> {
    let bytes = crate::input::read(path, crate::input::ARTIFACT.min(*remaining))
        .context("reading artifact (build guests with scripts/build-guests.sh)")?;
    *remaining = remaining
        .checked_sub(bytes.len())
        .context("aggregate artifact budget")?;
    let digest = Digest::hash(&bytes);
    if let Some(pin) = expected {
        ensure!(
            pin == &digest,
            "artifact mismatch for {id}: expected {pin}, actual {digest}"
        );
    }
    let component = Component::from_binary(engine, &bytes).context("compiling component")?;
    let ty = component.component_type();
    let binding = manifest.bindings.iter().find(|b| b.consumer == id);
    let mut linker = Linker::new(engine);
    for (name, item) in ty.imports(engine) {
        match name {
            KV => protected_kv::add_to_linker::<_, HasSelf<Caller>>(&mut linker, |s| s)?,
            STORAGE => {
                storage_interface(item.ty, &component)?;
                ensure!(
                    binding.is_some(),
                    "missing required binding for {id} import {name}"
                );
                storage::add_to_linker::<_, HasSelf<Caller>>(&mut linker, |s| s)?;
            }
            _ => bail!("unsupported import {name}"),
        }
    }
    if let Some(b) = binding {
        ensure!(
            ty.get_import(engine, &b.import).is_some(),
            "absent declared import in {b:?}"
        );
    }
    for (name, export) in ty.exports(engine) {
        if matches!(export.ty, ComponentItem::ComponentInstance(_)) {
            ensure!(name == STORAGE, "unsupported exported interface {name}");
        }
    }
    let service = if let Some((item, index)) = component.get_export(None, STORAGE) {
        storage_interface(item, &component)?;
        Some(
            component
                .get_export_index(Some(&index), "record-sample")
                .context("missing record-sample")?,
        )
    } else {
        None
    };
    for b in manifest.bindings.iter().filter(|b| b.provider == id) {
        ensure!(service.is_some(), "absent declared export in {b:?}");
    }
    let run = if let Some(entry) = manifest.entrypoint.as_ref().filter(|e| e.component == id) {
        let (item, index) = component
            .get_export(None, &entry.export)
            .with_context(|| format!("missing entrypoint {}", entry.export))?;
        sample_signature(item, &component, &entry.export)?;
        Some(index)
    } else {
        None
    };
    let pre = linker
        .instantiate_pre(&component)
        .context("checking mediated imports")?;
    Ok(Prepared {
        pre,
        service,
        run,
        digest,
    })
}

struct Live {
    store: Store<Caller>,
    service: Option<SampleFunc>,
    run: Option<SampleFunc>,
}

#[derive(Debug)]
pub struct Outcome {
    pub receipt: Option<u32>,
    pub observations: Observations,
}

pub fn execute(composition: Composition, sample: u16) -> Result<Outcome> {
    let policy = Arc::new(composition);
    let entry = policy.entrypoint().context("run requires an entrypoint")?;
    let observations = Arc::new(Mutex::new(Observations::default()));
    let mut instances: BTreeMap<&str, Provider> = BTreeMap::new();
    for id in &policy.order {
        let checked = &policy.prepared[id];
        let provider = policy
            .bindings()
            .iter()
            .find(|b| b.consumer == *id)
            .map(|b| {
                instances
                    .get(b.provider.as_str())
                    .cloned()
                    .context("provider initialization order")
            })
            .transpose()?;
        let mut store = Store::new(
            checked.pre.engine(),
            Caller {
                id: id.clone(),
                policy: policy.clone(),
                observations: observations.clone(),
                provider,
            },
        );
        store.set_fuel(
            policy
                .allocations
                .get(id)
                .context("missing allocation")?
                .fuel,
        )?;
        let instance = checked
            .pre
            .instantiate(&mut store)
            .with_context(|| format!("initializing {id}"))?;
        let mut resolve = |index| instance.get_typed_func(&mut store, index);
        let service = checked.service.map(&mut resolve).transpose()?;
        let run = checked.run.map(resolve).transpose()?;
        instances.insert(
            id,
            Arc::new(Mutex::new(Live {
                service,
                run,
                store,
            })),
        );
    }
    let mut live = instances[entry.component.as_str()]
        .try_lock()
        .map_err(|_| format_err!("entrypoint unavailable"))?;
    let run = live.run.context("missing validated entrypoint")?;
    let receipt = run
        .call(&mut live.store, (sample,))
        .with_context(|| format!("calling {}.{}", entry.component, entry.export))?
        .0
        .ok();
    let observations = std::mem::take(&mut *live.store.data().observations()?);
    Ok(Outcome {
        receipt,
        observations,
    })
}
