use crate::resources::{Allocation, Limits};
use std::fmt;
use wasmtime::{Error, ResourceLimiter, Result};

#[derive(Debug)]
pub(crate) struct Exhausted(pub &'static str);
impl fmt::Display for Exhausted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "resource limit exceeded: {}", self.0)
    }
}
impl std::error::Error for Exhausted {}
pub(crate) fn check(value: u64, limit: u64, name: &'static str) -> Result<()> {
    if value > limit {
        return Err(Error::new(Exhausted(name)));
    }
    Ok(())
}
pub(crate) struct Quota {
    pub limits: Limits,
    pub remaining: Capacity,
}
pub(crate) struct Capacity {
    pub memory_bytes: u64,
    pub table_elements: u64,
}
impl From<&Allocation> for Capacity {
    fn from(a: &Allocation) -> Self {
        Self {
            memory_bytes: a.memory_bytes,
            table_elements: a.table_elements,
        }
    }
}
fn reserve(balance: &mut u64, old: usize, new: usize, name: &'static str) -> Result<bool> {
    let delta = new
        .checked_sub(old)
        .ok_or_else(|| Error::new(Exhausted(name)))?;
    *balance = balance
        .checked_sub(u64::try_from(delta)?)
        .ok_or_else(|| Error::new(Exhausted(name)))?;
    Ok(true)
}
impl ResourceLimiter for Quota {
    fn memory_growing(&mut self, current: usize, desired: usize, _: Option<usize>) -> Result<bool> {
        reserve(
            &mut self.remaining.memory_bytes,
            current,
            desired,
            "memory_bytes",
        )
    }
    fn table_growing(&mut self, current: usize, desired: usize, _: Option<usize>) -> Result<bool> {
        reserve(
            &mut self.remaining.table_elements,
            current,
            desired,
            "table_elements",
        )
    }
    fn memory_grow_failed(&mut self, error: Error) -> Result<()> {
        Err(error.context(Exhausted("memory_allocation")))
    }
    fn table_grow_failed(&mut self, error: Error) -> Result<()> {
        Err(error.context(Exhausted("table_allocation")))
    }
    fn memories(&self) -> usize {
        self.limits.memories_per_store as usize
    }
    fn tables(&self) -> usize {
        self.limits.tables_per_store as usize
    }
    fn instances(&self) -> usize {
        self.limits.instances_per_store as usize
    }
}
