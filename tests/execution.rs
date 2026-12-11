use std::{collections::BTreeMap, fs, path::PathBuf};
use sunder::{
    composition::{Composition, PLUGIN, STORAGE, Scenario},
    runtime::{Outcome, execute},
};

#[test]
fn authority_tracks_real_binding_and_grant_changes() {
    let approved = Composition::demo(Scenario::Approved);
    assert!(approved.indirect_path());
    assert!(approved.can_write(STORAGE));
    assert!(!approved.can_write(PLUGIN));
    assert!(approved.plugin_calls_storage);
    for sample in [0, 42, u16::MAX] {
        let receipt = 100_000 + u32::from(sample);
        assert_eq!(
            execute(approved.clone(), sample).unwrap(),
            Outcome::Completed {
                receipt: Some(receipt),
                values: BTreeMap::from([(7, receipt)])
            }
        );
    }
    let revoked = Composition::demo(Scenario::Revoked);
    assert!(!revoked.indirect_path());
    assert!(revoked.plugin_calls_storage);
    assert_eq!(
        execute(revoked, 42).unwrap(),
        Outcome::Completed {
            receipt: None,
            values: BTreeMap::new()
        }
    );
    let unbound = Composition::demo(Scenario::Unbound);
    assert!(!unbound.indirect_path());
    assert!(!unbound.plugin_calls_storage);
    assert_eq!(execute(unbound, 42).unwrap(), Outcome::MissingBinding);
}

fn fixture(bytes: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.wasm");
    fs::write(&path, bytes).unwrap();
    (dir, path)
}

#[test]
fn malformed_artifact_and_wrong_world_are_rejected() {
    let mut policy = Composition::demo(Scenario::Approved);
    let (_dir, path) = fixture(b"invalid component");
    policy.plugin = path;
    assert!(format!("{:#}", execute(policy.clone(), 1).unwrap_err()).contains("compiling"));
    policy.plugin = policy.storage.clone();
    assert!(format!("{:#}", execute(policy, 1).unwrap_err()).contains("instantiating plugin"));
}

#[test]
fn unknown_import_never_becomes_an_expected_denial() {
    let bytes = wat::parse_str(r#"(component (import "unapproved-host-op" (func)))"#).unwrap();
    let (_dir, path) = fixture(&bytes);
    for scenario in [Scenario::Approved, Scenario::Unbound] {
        let mut policy = Composition::demo(scenario);
        policy.plugin = path.clone();
        let msg = format!("{:#}", execute(policy, 1).unwrap_err());
        assert!(msg.contains("unapproved-host-op"), "{msg}");
    }
}

#[test]
fn nested_storage_trap_survives_the_host_bridge() {
    let bytes = wat::parse_str(include_str!("fixtures/trapping-storage.wat")).unwrap();
    let (_dir, path) = fixture(&bytes);
    let mut policy = Composition::demo(Scenario::Approved);
    policy.storage = path;
    let msg = format!("{:#}", execute(policy, 42).unwrap_err());
    assert!(
        msg.contains("calling storage.record-sample") && msg.contains("unreachable"),
        "{msg}"
    );
}
