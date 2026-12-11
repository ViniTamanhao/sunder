use crate::composition::Composition;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Resource {
    pub values: BTreeMap<u32, u32>,
    pub attempts: Vec<(&'static str, bool)>,
}

impl Resource {
    pub fn put(
        &mut self,
        policy: &Composition,
        caller: &'static str,
        key: u32,
        value: u32,
    ) -> bool {
        let allowed = policy.can_write(caller);
        self.attempts.push((caller, allowed));
        if allowed {
            self.values.insert(key, value);
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composition::{PLUGIN, STORAGE, Scenario};

    #[test]
    fn only_explicit_grantee_can_mutate_even_an_existing_key() {
        let mut policy = Composition::demo(Scenario::Approved);
        let mut resource = Resource::default();
        assert!(resource.put(&policy, STORAGE, 7, 42));
        for caller in [PLUGIN, "unknown"] {
            assert!(!resource.put(&policy, caller, 7, 100));
            assert_eq!(resource.values[&7], 42);
        }
        policy.storage_can_write = false;
        assert!(!resource.put(&policy, STORAGE, 7, 0));
        assert_eq!(resource.values[&7], 42);
    }
}
