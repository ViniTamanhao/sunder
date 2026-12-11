use crate::{composition::Composition, manifest::WRITE};
use std::collections::BTreeMap;

#[derive(Default, Debug)]
pub struct Observations {
    pub values: BTreeMap<u32, u32>,
    pub attempts: Vec<(String, bool)>,
    pub calls: Vec<(String, String)>,
}

impl Observations {
    pub(crate) fn put(&mut self, policy: &Composition, caller: &str, key: u32, value: u32) -> bool {
        let allowed = policy
            .grants(caller)
            .is_some_and(|grants| grants.iter().any(|cap| cap == WRITE));
        self.attempts.push((caller.to_owned(), allowed));
        if allowed {
            self.values.insert(key, value);
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unauthorized_overwrite_preserves_existing_key() {
        let policy = Composition::load("examples/storage-demo/sunder.toml").unwrap();
        let mut state = Observations::default();
        assert!(state.put(&policy, "storage", 7, 42));
        for id in ["plugin", "unknown"] {
            assert!(!state.put(&policy, id, 7, 99));
        }
        let revoked = Composition::load("examples/revoked-grant/sunder.toml").unwrap();
        assert!(!state.put(&revoked, "storage", 7, 0));
        assert_eq!(state.values[&7], 42);
    }
}
