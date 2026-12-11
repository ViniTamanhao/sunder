use std::{fmt, path::PathBuf};

pub const PLUGIN: &str = "plugin";
pub const STORAGE: &str = "storage";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Approved,
    Revoked,
    Unbound,
}

/// Each field describes one specific edge in the fixed v0.1 experiment.
#[derive(Clone, Debug)]
pub struct Composition {
    pub plugin: PathBuf,
    pub storage: PathBuf,
    pub plugin_calls_storage: bool,
    pub storage_can_write: bool,
}

impl Composition {
    pub fn demo(scenario: Scenario) -> Self {
        let dir = PathBuf::from("target/wasm32-wasip2/release");
        Self {
            plugin: dir.join("sunder_plugin.wasm"),
            storage: dir.join("sunder_storage.wasm"),
            plugin_calls_storage: scenario != Scenario::Unbound,
            storage_can_write: scenario != Scenario::Revoked,
        }
    }

    pub fn can_write(&self, identity: &str) -> bool {
        identity == STORAGE && self.storage_can_write
    }

    pub fn indirect_path(&self) -> bool {
        self.plugin_calls_storage && self.can_write(STORAGE)
    }
}

impl fmt::Display for Composition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (identity, artifact) in [(PLUGIN, &self.plugin), (STORAGE, &self.storage)] {
            writeln!(f, "{identity} ({})", artifact.display())?;
            let grant = if self.can_write(identity) {
                "protected-kv"
            } else {
                "none"
            };
            writeln!(f, "  Direct capabilities: {grant}")?;
            let binding = if identity == PLUGIN && self.plugin_calls_storage {
                "storage.record-sample"
            } else {
                "none"
            };
            writeln!(f, "  Service bindings: {binding}")?;
        }
        let path = if self.indirect_path() {
            "plugin -> storage -> protected-kv (record-sample only)"
        } else {
            "none"
        };
        write!(f, "Potential indirect authority: {path}")
    }
}
