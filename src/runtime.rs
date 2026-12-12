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
    Engine, Result, Store, StoreContextMut, bail,
    component::{
        Component, ComponentExportIndex, InstancePre, Linker, TypedFunc, types::ComponentItem,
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
    deadline: std::time::Instant,
    quota: crate::limits::Quota,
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

// The synchronous linker exposes the calling store without enabling async features.
fn mediate(store: &StoreContextMut<'_, Caller>, service: bool) -> Result<()> {
    let caller = store.data();
    caller
        .observations()?
        .attempt(&caller.policy.manifest.resources, service)?;
    crate::deadline::Deadline::check_at(caller.deadline)?;
    check_fuel(store.get_fuel()?)
}
impl protected_kv::Host for Caller {
    fn put(&mut self, key: u32, value: u32) -> Result<Result<(), protected_kv::ErrorCode>> {
        Ok(
            if self
                .observations()?
                .put(&self.policy, &self.id, key, value)?
            {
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
        let func = live.service.context("missing validated service")?;
        self.observations()?
            .enter(&self.policy.manifest.resources, &self.id, &id)?;
        // Restore the depth on both return paths without holding the ledger across Wasm.
        let result = func.call(&mut live.store, (sample,)).and_then(|v| {
            check_balance(&live.store)?;
            Ok(v)
        });
        self.observations()?.leave(&self.id, result.is_ok())?;
        Ok(result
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
            KV => linker
                .instance(KV)?
                .func_wrap("put", |mut store, (key, value)| {
                    mediate(&store, false)?;
                    Ok((protected_kv::Host::put(store.data_mut(), key, value)?,))
                })?,
            STORAGE => {
                storage_interface(item.ty, &component)?;
                ensure!(
                    binding.is_some(),
                    "missing required binding for {id} import {name}"
                );
                linker
                    .instance(STORAGE)?
                    .func_wrap("record-sample", |mut store, (sample,)| {
                        mediate(&store, true)?;
                        Ok((storage::Host::record_sample(store.data_mut(), sample)?,))
                    })?;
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

// A final basic block can return with a saturated zero balance.
fn check_balance(store: &Store<Caller>) -> Result<()> {
    check_fuel(store.get_fuel()?)
}
fn check_fuel(fuel: u64) -> Result<()> {
    if fuel == 0 {
        return Err(wasmtime::Error::new(crate::limits::Exhausted("fuel")));
    }
    Ok(())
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
    invoke(composition, sample).into_result()
}

#[derive(Debug, serde::Serialize)]
pub struct Execution {
    pub resources: crate::resources::Limits,
    pub allocations: BTreeMap<String, crate::resources::Allocation>,
    pub receipt: Option<u32>,
    pub failure: Option<&'static str>,
    pub phase: &'static str,
    pub component: String,
    pub protected_entries: usize,
    #[serde(skip)]
    pub observations: Observations,
    #[serde(skip)]
    error: Option<wasmtime::Error>,
}
impl Execution {
    pub fn into_result(self) -> Result<Outcome> {
        if let Some(e) = self.error {
            return Err(e);
        }
        Ok(Outcome {
            receipt: self.receipt,
            observations: self.observations,
        })
    }
}
fn classify(e: &wasmtime::Error) -> &'static str {
    use wasmtime::Trap;
    if let Some(limit) = e.downcast_ref::<crate::limits::Exhausted>() {
        return limit.0;
    }
    match e.downcast_ref::<Trap>() {
        Some(Trap::OutOfFuel) => "fuel",
        Some(Trap::Interrupt) => "deadline_ms",
        Some(Trap::StackOverflow) => "wasm_stack",
        Some(_) => "guest_trap",
        // 51.0.1 has no typed error for handle-table or core count limits.
        None if e.chain().any(|c| {
            matches!(
                crate::diagnostic::bounded(format_args!("{c}")).as_str(),
                "cannot allocate another handle: store handle limit exceeded"
                    | "cannot lend resource: store handle limit exceeded"
            )
        }) =>
        {
            "component_handles"
        }
        None if e.chain().any(|c| {
            crate::diagnostic::bounded(format_args!("{c}")).starts_with("resource limit exceeded: ")
        }) =>
        {
            "resource_count"
        }
        None => "runtime_error",
    }
}
/// Development only. Use Verified::report_with_sample for reviewed compositions.
pub fn invoke(composition: Composition, sample: u16) -> Execution {
    let resources = composition.manifest.resources.clone();
    let allocations = composition.allocations.clone();
    let Some(entry) = composition.entrypoint().cloned() else {
        return Execution {
            resources,
            allocations,
            receipt: None,
            failure: Some("missing_entrypoint"),
            phase: "preparation",
            component: String::new(),
            protected_entries: 0,
            observations: Observations::default(),
            error: Some(format_err!(
                "run requires an entrypoint; declare [entrypoint] with component and export or use inspect"
            )),
        };
    };
    let ledger = Arc::new(Mutex::new(Observations::default()));
    let shared = ledger.clone();
    let result = std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(move || run(Arc::new(composition), entry, sample, shared))
        .map_err(wasmtime::Error::from)
        .and_then(|t| {
            t.join()
                .map_err(|_| format_err!("execution worker failed"))?
        });
    let mut observations = std::mem::take(&mut *ledger.lock().unwrap_or_else(|e| e.into_inner()));
    if result.is_err() {
        observations.usage.fuel_used.clear();
        observations.usage.memory_reserved.clear();
        observations.usage.table_reserved.clear();
    }
    Execution {
        resources,
        allocations,
        phase: observations.phase,
        component: observations.component.clone(),
        protected_entries: observations.values.len(),
        observations,
        receipt: result.as_ref().ok().copied().flatten(),
        failure: result.as_ref().err().map(classify),
        error: result.err(),
    }
}
pub fn run_unlocked(composition: Composition) -> Execution {
    invoke(composition, 42)
}
fn run(
    policy: Arc<Composition>,
    entry: crate::manifest::Entry,
    sample: u16,
    observations: Arc<Mutex<Observations>>,
) -> Result<Option<u32>> {
    let engine = policy
        .prepared
        .values()
        .next()
        .context("missing component")?
        .pre
        .engine()
        .clone();
    let deadline = crate::deadline::Deadline::start(engine, policy.manifest.resources.deadline_ms)?;
    let mut instances: BTreeMap<&str, Provider> = BTreeMap::new();
    for id in &policy.order {
        let checked = policy.prepared.get(id).context("missing preparation")?;
        {
            let mut o = observations
                .lock()
                .map_err(|_| format_err!("ledger unavailable"))?;
            o.component = id.clone();
            o.phase = "initialization";
        }
        let allocation = policy.allocations.get(id).context("missing allocation")?;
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
                deadline: deadline.end,
                quota: crate::limits::Quota {
                    limits: policy.manifest.resources.clone(),
                    remaining: allocation.into(),
                },
                id: id.clone(),
                policy: policy.clone(),
                observations: observations.clone(),
                provider,
            },
        );
        store.limiter(|c| &mut c.quota);
        // Scalar adapters never need a component handle-table slot.
        store.set_max_component_handles(0);
        store.set_fuel(allocation.fuel)?;
        store.set_epoch_deadline(1);
        // A store created after the watchdog fired would otherwise target epoch two.
        deadline.check()?;
        let instance = checked
            .pre
            .instantiate(&mut store)
            .with_context(|| format!("initializing {id}"))?;
        check_balance(&store)?;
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
    deadline.check()?;
    let mut live = instances
        .get(entry.component.as_str())
        .context("missing entry store")?
        .try_lock()
        .map_err(|_| format_err!("entrypoint unavailable"))?;
    let run = live.run.context("missing validated entrypoint")?;
    {
        let mut o = live.store.data().observations()?;
        o.phase = "entrypoint";
        o.component = entry.component.clone();
    }
    let receipt = run
        .call(&mut live.store, (sample,))
        .with_context(|| format!("calling {}.{}", entry.component, entry.export))?
        .0
        .ok();
    deadline.check()?;
    check_balance(&live.store)?;
    drop(live);
    let mut ledger = observations
        .lock()
        .map_err(|_| format_err!("ledger unavailable"))?;
    for (id, provider) in instances {
        let live = provider.try_lock().map_err(|_| format_err!("busy store"))?;
        let remaining = &live.store.data().quota.remaining;
        let allocation = policy.allocations.get(id).context("missing allocation")?;
        let used = allocation
            .fuel
            .checked_sub(live.store.get_fuel()?)
            .context("fuel balance increased")?;
        let memory = allocation
            .memory_bytes
            .checked_sub(remaining.memory_bytes)
            .context("memory balance increased")?;
        let table = allocation
            .table_elements
            .checked_sub(remaining.table_elements)
            .context("table balance increased")?;
        ledger.usage.fuel_used.insert(id.into(), used);
        ledger.usage.memory_reserved.insert(id.into(), memory);
        ledger.usage.table_reserved.insert(id.into(), table);
    }
    Ok(receipt)
}
