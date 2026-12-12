use std::{fs, path::Path};
use sunder::{
    authority::Graph,
    composition::Composition,
    contract::{Contract, Verified},
    runtime::invoke,
};

#[test]
fn review_limits_without_executing_guests() {
    let old = Contract::parse(include_bytes!("fixtures/single.lock")).unwrap();
    assert!(old.resources().is_none());
    assert!(old.allocation("one").is_none());
    let current = Contract::read(Path::new("examples/moisture/update.lock")).unwrap();
    assert_eq!(current.resources().unwrap().max_host_calls, 2);
    assert_eq!(current.allocation("sensor").unwrap().fuel, 5000);
    assert!(current.allocation("unknown").is_none());
}

#[test]
fn preview_and_explicit_adoption() {
    let dir = Path::new("examples/moisture");
    let preview = Contract::read(&dir.join("sunder.lock")).unwrap();
    let update = Contract::read(&dir.join("update.lock")).unwrap();
    let v = Verified::verify(&dir.join("sunder.toml"), &preview, None).unwrap();
    let dry = v.report_with_sample(2000);
    assert_eq!(dry.receipt, Some(50));
    assert_eq!(dry.observations.usage.host_attempts, 1);
    assert_eq!(dry.protected_entries, 0);
    let path = dir.join("update.toml");
    assert!(Verified::verify(&path, &preview, None).is_err());
    let c = Composition::load(&path).unwrap();
    let a = Graph::from_composition(&c).authority("sensor").unwrap();
    assert!(a.direct_grants.is_empty());
    assert_eq!(a.potential_indirect[0].holder, "sink");
    for (raw, percent) in [(0, 100), (900, 100), (2000, 50), (3100, 0), (4095, 0)] {
        let result = Verified::verify(&path, &update, None)
            .unwrap()
            .report_with_sample(raw)
            .into_result()
            .unwrap();
        assert_eq!(result.receipt, Some(percent));
        assert_eq!(result.observations.values[&1], percent);
        assert_eq!(result.observations.attempts, [("sink".into(), true)]);
    }
    let bad = Verified::verify(&path, &update, None)
        .unwrap()
        .report_with_sample(4096)
        .into_result()
        .unwrap();
    assert_eq!(bad.receipt, None);
    assert_eq!(bad.observations.usage.host_attempts, 0);
}

#[test]
fn recorder_requires_grant_and_budget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    let manifest = include_str!("../examples/moisture/update.toml").replace(
        "../../target",
        concat!(env!("CARGO_MANIFEST_DIR"), "/target"),
    );
    let approved = Contract::read(Path::new("examples/moisture/update.lock")).unwrap();
    for (edit, replacement, failure) in [
        (
            "max_host_calls = 2",
            "max_host_calls = 1",
            Some("max_host_calls"),
        ),
        ("capabilities = [\"protected-kv\"]", "", None),
    ] {
        fs::write(&path, manifest.replace(edit, replacement)).unwrap();
        assert!(Verified::verify(&path, &approved, None).is_err());
        let r = invoke(Composition::load(&path).unwrap(), 2000);
        assert_eq!(r.receipt, None);
        assert_eq!(r.failure, failure);
        assert_eq!(r.observations.usage.host_attempts, 2);
        assert_eq!(
            r.observations.usage.denied_writes,
            u64::from(failure.is_none())
        );
        assert_eq!(r.protected_entries, 0);
    }
}
