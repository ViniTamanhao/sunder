use crate::{composition::Composition, limits::check, manifest::WRITE, resources::Limits};
use std::collections::BTreeMap;
use wasmtime::{Result, error::Context};

#[derive(Default, Debug, serde::Serialize)]
pub struct Usage {
    pub host_attempts: u64,
    pub component_attempts: u64,
    pub peak_depth: u64,
    pub authorized_writes: u64,
    pub denied_writes: u64,
    pub recorded: u64,
    pub dropped: u64,
    pub memory_reserved: BTreeMap<String, u64>,
    pub table_reserved: BTreeMap<String, u64>,
    pub fuel_used: BTreeMap<String, u64>,
}
#[derive(Default, Debug)]
pub struct Observations {
    pub values: BTreeMap<u32, u32>,
    pub attempts: Vec<(String, bool)>,
    pub calls: Vec<(String, String)>,
    pub usage: Usage,
    pub(crate) depth: u64,
    pub(crate) component: String,
    pub(crate) phase: &'static str,
}

fn increment(n: &mut u64) -> Result<()> {
    *n = n.checked_add(1).context("accounting overflow")?;
    Ok(())
}
impl Observations {
    pub(crate) fn attempt(&mut self, l: &Limits, service: bool) -> Result<()> {
        increment(&mut self.usage.host_attempts)?;
        if service {
            increment(&mut self.usage.component_attempts)?;
        }
        check(self.usage.host_attempts, l.max_host_calls, "max_host_calls")?;
        check(
            self.usage.component_attempts,
            l.max_component_calls,
            "max_component_calls",
        )
    }
    fn retain(&mut self, l: &Limits) -> Result<bool> {
        if self.usage.recorded >= l.max_observations {
            increment(&mut self.usage.dropped)?;
            return Ok(false);
        }
        increment(&mut self.usage.recorded)?;
        Ok(true)
    }
    pub(crate) fn enter(&mut self, l: &Limits, caller: &str, provider: &str) -> Result<()> {
        let next = self.depth.checked_add(1).context("depth overflow")?;
        check(next, l.max_call_depth, "max_call_depth")?;
        if self.retain(l)? {
            self.calls.push((caller.into(), provider.into()));
        }
        self.depth = next;
        self.usage.peak_depth = self.usage.peak_depth.max(next);
        self.component = provider.into();
        Ok(())
    }
    pub(crate) fn leave(&mut self, caller: &str, success: bool) -> Result<()> {
        self.depth = self.depth.checked_sub(1).context("unbalanced call")?;
        if success {
            self.component = caller.into();
        }
        Ok(())
    }
    pub(crate) fn put(
        &mut self,
        policy: &Composition,
        caller: &str,
        key: u32,
        value: u32,
    ) -> Result<bool> {
        let l = &policy.manifest.resources;
        // The store-aware import accounts for the attempt before authorization.
        let allowed = policy
            .grants(caller)
            .is_some_and(|grants| grants.iter().any(|cap| cap == WRITE));
        if allowed {
            if !self.values.contains_key(&key) {
                check(
                    self.values.len() as u64,
                    l.max_protected_entries - 1,
                    "max_protected_entries",
                )?;
            }
            increment(&mut self.usage.authorized_writes)?;
            self.values.insert(key, value);
        } else {
            increment(&mut self.usage.denied_writes)?;
        }
        if self.retain(l)? {
            self.attempts.push((caller.into(), allowed));
        }
        Ok(allowed)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unauthorized_overwrite_preserves_existing_key() {
        let policy = Composition::load("examples/storage-demo/sunder.toml").unwrap();
        let mut state = Observations::default();
        assert!(state.put(&policy, "storage", 7, 42).unwrap());
        for id in ["plugin", "unknown"] {
            assert!(!state.put(&policy, id, 7, 99).unwrap());
        }
        let revoked = Composition::load("examples/revoked-grant/sunder.toml").unwrap();
        assert!(!state.put(&revoked, "storage", 7, 0).unwrap());
        assert_eq!(state.values[&7], 42);
    }
}
