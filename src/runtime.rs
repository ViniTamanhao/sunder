use crate::{
    broker::Resource,
    composition::{Composition, PLUGIN, STORAGE},
};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
};
use wasmtime::{
    Engine, Error, Result, Store,
    component::{Component, HasSelf, Linker},
    ensure,
};

mod plugin {
    wasmtime::component::bindgen!({
        path: "wit", world: "plugin", imports: { default: trappable },
    });
}
use plugin::sunder::demo::{protected_kv, storage};
mod service {
    wasmtime::component::bindgen!({
        path: "wit", world: "storage-service",
        with: { "sunder:demo/protected-kv": super::plugin::sunder::demo::protected_kv },
    });
}

struct Caller {
    identity: &'static str,
    policy: Arc<Composition>,
    resource: Arc<Mutex<Resource>>,
}

fn lock(resource: &Mutex<Resource>) -> Result<MutexGuard<'_, Resource>> {
    resource
        .lock()
        .map_err(|_| Error::msg("protected resource lock poisoned"))
}

impl protected_kv::Host for Caller {
    fn put(&mut self, key: u32, value: u32) -> Result<Result<(), protected_kv::ErrorCode>> {
        let allowed = lock(&self.resource)?.put(&self.policy, self.identity, key, value);
        Ok(if allowed {
            Ok(())
        } else {
            Err(protected_kv::ErrorCode::PermissionDenied)
        })
    }
}

struct PluginState {
    caller: Caller,
    service: service::StorageService,
    store: Store<Caller>,
}

impl storage::Host for PluginState {
    fn record_sample(&mut self, sample: u16) -> Result<Result<u32, ()>> {
        self.service
            .sunder_demo_storage()
            .call_record_sample(&mut self.store, sample)
            .map_err(|e| e.context("calling storage.record-sample"))
    }
}

fn load(engine: &Engine, path: &Path) -> Result<Component> {
    let bytes = fs::read(path).map_err(|e| {
        Error::msg(format!(
            "reading {}: {e} (build guests with scripts/build-guests.sh)",
            path.display()
        ))
    })?;
    Component::from_binary(engine, &bytes)
        .map_err(|e| e.context(format!("compiling {}", path.display())))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    MissingBinding,
    Completed {
        receipt: Option<u32>,
        values: BTreeMap<u32, u32>,
    },
}

/// Run both probes and check the host's observations against the selected policy.
pub fn execute(policy: Composition, sample: u16) -> Result<Outcome> {
    let engine = Engine::default();
    let storage_component = load(&engine, &policy.storage)?;
    let plugin_component = load(&engine, &policy.plugin)?;
    let policy = Arc::new(policy);
    let resource = Arc::new(Mutex::new(Resource::default()));
    let caller = |identity| Caller {
        identity,
        policy: policy.clone(),
        resource: resource.clone(),
    };

    let mut service_linker = Linker::new(&engine);
    protected_kv::add_to_linker::<_, HasSelf<Caller>>(&mut service_linker, |s| s)?;
    let mut service_store = Store::new(&engine, caller(STORAGE));
    let service = service::StorageService::instantiate(
        &mut service_store,
        &storage_component,
        &service_linker,
    )
    .map_err(|e| e.context("instantiating storage"))?;

    let mut linker = Linker::new(&engine);
    protected_kv::add_to_linker::<_, HasSelf<Caller>>(&mut linker, |s: &mut PluginState| {
        &mut s.caller
    })?;
    if !policy.plugin_calls_storage {
        ensure!(
            linker.instantiate_pre(&plugin_component).is_err(),
            "plugin linked without required storage binding"
        );
        // Type-check a hypothetical binding to distinguish the expected missing import
        // from unrelated broken imports or exports. Never instantiate this linker.
        storage::add_to_linker::<_, HasSelf<PluginState>>(&mut linker, |s| s)?;
        plugin::PluginPre::new(linker.instantiate_pre(&plugin_component)?)?;
        return Ok(Outcome::MissingBinding);
    }
    storage::add_to_linker::<_, HasSelf<PluginState>>(&mut linker, |s| s)?;
    let mut store = Store::new(
        &engine,
        PluginState {
            caller: caller(PLUGIN),
            service,
            store: service_store,
        },
    );
    let instance = plugin::Plugin::instantiate(&mut store, &plugin_component, &linker)
        .map_err(|e| e.context("instantiating plugin"))?;

    ensure!(
        instance.call_probe_direct(&mut store)?.is_err(),
        "direct probe unexpectedly succeeded"
    );
    {
        let state = lock(&resource)?;
        ensure!(
            state.values.is_empty() && state.attempts == [(PLUGIN, false)],
            "direct probe violated expected broker state"
        );
    }
    let receipt = instance.call_run(&mut store, sample)?.ok();
    let state = lock(&resource)?;
    let granted = policy.can_write(STORAGE);
    ensure!(
        state.attempts == [(PLUGIN, false), (STORAGE, granted)],
        "unexpected broker calls during service probe"
    );
    if granted {
        let expected = 100_000 + u32::from(sample);
        ensure!(
            receipt == Some(expected) && state.values == BTreeMap::from([(7, expected)]),
            "invalid receipt or protected state"
        );
    } else {
        ensure!(
            receipt.is_none() && state.values.is_empty(),
            "revoked operation changed state or returned success"
        );
    }
    Ok(Outcome::Completed {
        receipt,
        values: state.values.clone(),
    })
}
