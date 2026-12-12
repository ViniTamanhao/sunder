//! Contract values. Each immutable allocation belongs to one store for its lifetime.
use serde::{Deserialize, Serialize};
use wasmtime::{Result, ensure, error::Context};

pub const DEPTH: u64 = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub fuel: u64,
    pub memory_bytes: u64,
    pub table_elements: u64,
    pub memories_per_store: u64,
    pub tables_per_store: u64,
    pub instances_per_store: u64,
    pub max_host_calls: u64,
    pub max_component_calls: u64,
    pub max_call_depth: u64,
    pub max_observations: u64,
    pub max_protected_entries: u64,
    pub deadline_ms: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            fuel: 1_000_000,
            memory_bytes: 64 << 20,
            table_elements: 4096,
            memories_per_store: 4,
            tables_per_store: 4,
            instances_per_store: 16,
            max_host_calls: 1000,
            max_component_calls: 1000,
            max_call_depth: DEPTH,
            max_observations: 128,
            max_protected_entries: 128,
            deadline_ms: 2000,
        }
    }
}
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Overrides {
    pub fuel: Option<u64>,
    pub memory_bytes: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allocation {
    pub fuel: u64,
    pub memory_bytes: u64,
    pub table_elements: u64,
}
impl Limits {
    pub(crate) fn validate(&self) -> Result<()> {
        macro_rules! limit {
            ($field:ident,$max:expr) => {
                ensure!(
                    (1..=$max).contains(&self.$field),
                    "{} must be in 1..={}",
                    stringify!($field),
                    $max
                )
            };
        }
        limit!(fuel, 1_000_000_000);
        limit!(memory_bytes, 256 << 20);
        limit!(table_elements, 65536);
        limit!(memories_per_store, 8);
        limit!(tables_per_store, 8);
        limit!(instances_per_store, 32);
        limit!(max_host_calls, 100_000);
        limit!(max_component_calls, 100_000);
        limit!(max_call_depth, DEPTH);
        limit!(max_observations, 4096);
        limit!(max_protected_entries, 4096);
        limit!(deadline_ms, 30_000);
        Ok(())
    }
    pub(crate) fn allocate(&self, n: usize, cap: &Overrides) -> Result<Allocation> {
        let n = u64::try_from(n)?;
        let share = |total: u64, requested: Option<u64>, name: &str| -> Result<u64> {
            let portion = total.checked_div(n).context("empty composition")?;
            let amount = requested.unwrap_or(portion);
            ensure!(
                amount > 0 && amount <= portion,
                "{name} outside store share 1..={portion}"
            );
            Ok(amount)
        };
        Ok(Allocation {
            fuel: share(self.fuel, cap.fuel, "fuel")?,
            memory_bytes: share(self.memory_bytes, cap.memory_bytes, "memory_bytes")?,
            table_elements: share(self.table_elements, None, "table_elements")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finite_partitions() {
        let limits = Limits::default();
        for n in 1..=32 {
            let a = limits.allocate(n, &Overrides::default()).unwrap();
            assert!(
                a.fuel * n as u64 <= limits.fuel
                    && a.memory_bytes * n as u64 <= limits.memory_bytes
                    && a.table_elements * n as u64 <= limits.table_elements
            );
            assert!(
                limits
                    .allocate(
                        n,
                        &Overrides {
                            fuel: Some(a.fuel + 1),
                            memory_bytes: None
                        }
                    )
                    .is_err()
            );
        }
        assert!(
            Limits {
                fuel: u64::MAX,
                ..limits
            }
            .validate()
            .is_err()
        );
    }
}
