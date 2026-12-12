//! This integration binary has one test, so no other test can own a watchdog.
use std::{fs, thread};
use sunder::{composition::Composition, runtime::run_unlocked};

#[test]
fn concurrent_invocations_join_all_watchdogs() {
    let base = include_str!("../examples/multi-hop/sunder.toml").replace(
        "../../target",
        concat!(env!("CARGO_MANIFEST_DIR"), "/target"),
    );
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("candidate.toml");
    let mut jobs = Vec::new();
    for max in [1, 4, 4, 1] {
        fs::write(
            &path,
            format!("{base}\n[resources]\ndeadline_ms=30000\nmax_component_calls={max}"),
        )
        .unwrap();
        jobs.push((max, Composition::load(&path).unwrap()));
    }
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|(max, c)| {
            thread::spawn(move || {
                let r = run_unlocked(c);
                assert_eq!(r.failure, (max == 1).then_some("max_component_calls"));
                assert_eq!(r.receipt, (max == 4).then_some(100042));
            })
        })
        .collect();
    for job in handles {
        job.join().unwrap();
    }
    for task in fs::read_dir("/proc/self/task").unwrap() {
        if let Ok(name) = fs::read_to_string(task.unwrap().path().join("comm")) {
            assert_ne!(name.trim(), "sunder-deadline");
        }
    }
}
