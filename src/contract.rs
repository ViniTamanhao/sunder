//! Strict, normalized offline records and the boundary from records to executable input.
use crate::{
    artifact::Digest,
    authority::Graph,
    composition::Composition,
    manifest::{Binding, Declaration, Entry, Manifest},
    runtime::{Outcome, execute},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
use wasmtime::{Result, ensure, error::Context};

const DOMAIN: &[u8] = b"SUNDER/contract/1\0";
const ADAPTER: &str = "sunder-scalar-v1";
const PREVIOUS: &str = "sunder-scalar-bounded-v1";
const FIXED_SAMPLE: &str = "sunder-scalar-bounded-v2";
const BOUNDED: &str = "sunder-scalar-bounded-v3";
const ENGINE: &str = "51.0.1";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Instance {
    pub id: String,
    pub artifact_digest: Digest,
    pub grants: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocation: Option<crate::resources::Allocation>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Payload {
    pub schema_version: u32,
    pub canonicalization_version: u32,
    pub manifest_schema_version: u32,
    pub adapter: String,
    pub wasmtime: String,
    pub composition: String,
    pub entrypoint: Option<Entry>,
    pub components: Vec<Instance>,
    pub bindings: Vec<Binding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<crate::resources::Limits>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    contract_id: Digest,
    contract: Payload,
}

// Deserialize only through parse(), which checks declarations and self-identity.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct Contract(Envelope);

impl Payload {
    fn identity(&self) -> Result<Digest> {
        let mut bytes = if self.schema_version == 1 {
            DOMAIN.to_vec()
        } else {
            b"SUNDER/contract/2\0".to_vec()
        };
        serde_json::to_writer(&mut bytes, self)?;
        Ok(Digest::hash(&bytes))
    }

    fn normalize_order(&mut self) {
        self.components.sort_by(|a, b| a.id.cmp(&b.id));
        for instance in &mut self.components {
            instance.grants.sort();
        }
        self.bindings.sort();
    }

    fn normalize_and_validate(&mut self) -> Result<()> {
        ensure!(
            matches!(self.schema_version, 1 | 2)
                && self.canonicalization_version == self.schema_version
                && self.resources.is_some() == (self.schema_version == 2),
            "unsupported contract schema or canonicalization version"
        );
        ensure!(
            matches!(
                (self.schema_version, self.adapter.as_str()),
                (1, ADAPTER) | (2, PREVIOUS | FIXED_SAMPLE | BOUNDED)
            ),
            "unsupported adapter semantics {}",
            self.adapter
        );
        let version: Vec<_> = self.wasmtime.split('.').collect();
        ensure!(
            version.len() == 3
                && version
                    .iter()
                    .all(|n| n.parse::<u32>().is_ok_and(|v| v.to_string() == *n)),
            "invalid engine version"
        );
        self.normalize_order();
        let mut components = BTreeMap::new();
        for instance in &self.components {
            // Offline topology checks use the manifest rules and never resolve locators.
            let decl = Declaration {
                resources: crate::resources::Overrides {
                    fuel: instance.allocation.as_ref().map(|a| a.fuel),
                    memory_bytes: instance.allocation.as_ref().map(|a| a.memory_bytes),
                },
                artifact: PathBuf::new(),
                capabilities: instance.grants.clone(),
            };
            ensure!(
                components.insert(instance.id.clone(), decl).is_none(),
                "duplicate component {}",
                instance.id
            );
        }
        let declarations = Manifest {
            resources: self.resources.clone().unwrap_or_default(),
            schema_version: self.manifest_schema_version,
            name: self.composition.clone(),
            entrypoint: self.entrypoint.clone(),
            components,
            bindings: self.bindings.clone(),
        };
        declarations.validate_declarations()?;
        declarations.topology(self.schema_version == 2)?;
        for i in &self.components {
            let d = declarations
                .components
                .get(&i.id)
                .context("missing declaration")?;
            let effective = self
                .resources
                .as_ref()
                .map(|r| r.allocate(self.components.len(), &d.resources))
                .transpose()?;
            ensure!(i.allocation == effective, "invalid allocation for {}", i.id);
        }
        Ok(())
    }
}

fn process_umask() -> u32 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("Umask:"))
                .and_then(|val| u32::from_str_radix(val.trim(), 8).ok())
        })
        .unwrap_or(0o022)
}

fn new_lockfile_mode(umask: u32) -> u32 {
    0o644 & !umask
}

fn lockfile_mode(path: &Path, force: bool) -> u32 {
    if force
        && let Ok(meta) = fs::symlink_metadata(path)
        && meta.file_type().is_file()
    {
        return meta.permissions().mode() & 0o777;
    }
    new_lockfile_mode(process_umask())
}

impl Contract {
    pub fn from_composition(policy: &Composition) -> Result<Self> {
        let components = policy
            .manifest
            .components
            .iter()
            .map(|(id, decl)| {
                Ok(Instance {
                    id: id.clone(),
                    artifact_digest: policy
                        .artifact_digest(id)
                        .context("missing prepared artifact")?
                        .clone(),
                    grants: decl.capabilities.clone(),
                    allocation: Some(
                        policy
                            .allocations
                            .get(id)
                            .context("missing allocation")?
                            .clone(),
                    ),
                })
            })
            .collect::<Result<_>>()?;
        let mut contract = Payload {
            resources: Some(policy.manifest.resources.clone()),
            schema_version: 2,
            canonicalization_version: 2,
            manifest_schema_version: policy.manifest.schema_version,
            adapter: BOUNDED.into(),
            wasmtime: ENGINE.into(),
            composition: policy.name().into(),
            entrypoint: policy.entrypoint().cloned(),
            components,
            bindings: policy.bindings().to_vec(),
        };
        contract.normalize_order();
        Ok(Self(Envelope {
            contract_id: contract.identity()?,
            contract,
        }))
    }

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= crate::input::CONTRACT, "contract too large");
        // Derived struct visitors catch duplicate fields before any map can discard them.
        let mut record: Envelope = serde_json::from_slice(bytes)?;
        // Serde also admits positional arrays for structs and missing Option fields.
        // Require the actual JSON shape of the schema at every level.
        ensure!(
            serde_json::from_slice::<serde_json::Value>(bytes)? == serde_json::to_value(&record)?,
            "invalid contract object shape or missing field"
        );
        record.contract.normalize_and_validate()?;
        let actual = record.contract.identity()?;
        ensure!(
            actual == record.contract_id,
            "inconsistent contract identity: recorded {}, calculated {actual}",
            record.contract_id
        );
        Ok(Self(record))
    }
    pub fn read(path: &Path) -> Result<Self> {
        crate::input::read(path, crate::input::CONTRACT)
            .and_then(|bytes| Self::parse(&bytes))
            .with_context(|| format!("lockfile {}", path.display()))
    }
    pub fn write(&self, path: &Path, force: bool) -> Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        Self::parse(&bytes)?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        tmp.write_all(&bytes)?;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(lockfile_mode(path, force)))?;
        tmp.as_file().sync_all()?;
        if force {
            tmp.persist(path)?;
        } else {
            tmp.persist_noclobber(path)
                .with_context(|| format!("creating {} without overwrite", path.display()))?;
        }
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    }
    pub fn id(&self) -> &Digest {
        &self.0.contract_id
    }
    /// Recorded invocation limits. Format 1 has no resource declaration.
    pub fn resources(&self) -> Option<&crate::resources::Limits> {
        self.payload().resources.as_ref()
    }

    /// Recorded share for an instance, absent for unknown IDs and format 1.
    pub fn allocation(&self, id: &str) -> Option<&crate::resources::Allocation> {
        self.payload()
            .components
            .iter()
            .find(|c| c.id == id)?
            .allocation
            .as_ref()
    }

    pub(crate) fn payload(&self) -> &Payload {
        &self.0.contract
    }
    pub fn graph(&self) -> Graph<'_> {
        Graph::new(
            self.payload()
                .components
                .iter()
                .map(|c| (c.id.as_str(), c.grants.as_slice())),
            &self.payload().bindings,
        )
    }
}

pub struct Verified(Composition);

impl Verified {
    pub fn verify(path: &Path, expected: &Contract, pin: Option<&Digest>) -> Result<Self> {
        if let Some(pin) = pin {
            ensure!(
                expected.id() == pin,
                "contract pin mismatch: expected {pin}, actual {}",
                expected.id()
            );
        }
        ensure!(
            expected.payload().wasmtime == ENGINE,
            "incompatible execution profile: expected Wasmtime {}, host {ENGINE}",
            expected.payload().wasmtime
        );
        ensure!(
            expected.payload().adapter == BOUNDED,
            "legacy contract is inspection-only; generate and review a separate candidate.lock"
        );
        let policy = Composition::load_inner(path, Some(expected.payload()))?;
        let actual = Contract::from_composition(&policy)?;
        if expected.payload() != actual.payload() {
            wasmtime::bail!(
                "contract mismatch\n{}",
                crate::diff::Diff::compare(expected, &actual)
            );
        }
        Ok(Self(policy))
    }
    pub fn report(self) -> crate::runtime::Execution {
        self.report_with_sample(42)
    }
    /// Consume this verified preparation once with an invocation-specific input.
    pub fn report_with_sample(self, sample: u16) -> crate::runtime::Execution {
        crate::runtime::invoke(self.0, sample)
    }
    pub fn execute(self) -> Result<Outcome> {
        execute(self.0, 42)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOLD: &str = include_str!("../tests/fixtures/single.lock");
    #[test]
    fn canonical_payload_and_id() {
        let cargo: toml::Table = toml::from_str(include_str!("../Cargo.toml")).unwrap();
        assert_eq!(
            cargo["dependencies"]["wasmtime"]["version"].as_str(),
            Some(format!("={ENGINE}").as_str())
        );
        let lock = Contract::parse(GOLD.as_bytes()).unwrap();
        assert_eq!(
            serde_json::to_vec(lock.payload()).unwrap(),
            include_bytes!("../tests/fixtures/canonical.json")
        );
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("empty.wasm"),
            wat::parse_str("(component)").unwrap(),
        )
        .unwrap();
        let path = dir.path().join("sunder.toml");
        fs::write(
            &path,
            "schema-version=1\nname='single'\n[components.one]\nartifact='empty.wasm'",
        )
        .unwrap();
        let old = Contract::parse(include_bytes!("../tests/fixtures/single-v2.lock")).unwrap();
        assert_eq!(
            serde_json::to_vec(old.payload()).unwrap(),
            include_bytes!("../tests/fixtures/canonical-v2.json")
        );
        let fixed =
            Contract::parse(include_bytes!("../tests/fixtures/single-bounded-v2.lock")).unwrap();
        assert_eq!(
            serde_json::to_vec(fixed.payload()).unwrap(),
            include_bytes!("../tests/fixtures/canonical-bounded-v2.json")
        );
        assert!(Verified::verify(&path, &fixed, None).is_err());
        let current =
            Contract::parse(include_bytes!("../tests/fixtures/single-bounded-v3.lock")).unwrap();
        assert_eq!(
            serde_json::to_vec(current.payload()).unwrap(),
            include_bytes!("../tests/fixtures/canonical-bounded-v3.json")
        );
        assert!(Verified::verify(&path, &old, None).is_err());
        let diff = crate::diff::Diff::compare(&old, &current);
        assert!(matches!(
            diff.changes.as_slice(),
            [crate::diff::Change::Profile { .. }]
        ));
        assert_eq!(
            Contract::from_composition(&Composition::load(&path).unwrap())
                .unwrap()
                .id(),
            current.id()
        );
    }
    #[test]
    fn profile_changes_are_independent() {
        use crate::diff::{Change, Diff};
        let old = Contract::parse(GOLD.as_bytes()).unwrap();
        for schema_only in [true, false] {
            // Synthetic future records isolate each comparison independently of validation.
            let mut new = Contract::parse(GOLD.as_bytes()).unwrap();
            if schema_only {
                new.0.contract.schema_version += 1;
            } else {
                new.0.contract.adapter.push_str("-next");
            }
            let diff = Diff::compare(&old, &new);
            assert!(matches!(diff.changes.as_slice(), [Change::Profile { .. }]));
            assert_eq!(
                serde_json::to_value(diff).unwrap()["classifications"],
                serde_json::json!(["execution_semantics"])
            );
        }
    }
    #[test]
    fn strict_json_and_declarations() {
        for (original, replacement, message) in [
            (
                "\"schema_version\": 1",
                "\"schema_version\": 1,\"schema_version\":1",
                "duplicate field",
            ),
            (
                "\"schema_version\": 1",
                "\"unknown\":1,\"schema_version\":1",
                "unknown field",
            ),
            (
                "\"schema_version\": 1",
                "\"schema_version\": 2",
                "unsupported",
            ),
            (
                "\"canonicalization_version\": 1",
                "\"canonicalization_version\": 2",
                "unsupported",
            ),
            ("\"entrypoint\": null,", "", "missing field"),
            (
                "null",
                "{\"component\":\"absent\",\"export\":\"run\"}",
                "unknown entrypoint",
            ),
            (
                "\"grants\": []",
                "\"grants\":[\"other\"]",
                "unknown capability",
            ),
            (
                "\"single\"",
                "\"renamed\"",
                "inconsistent contract identity",
            ),
            (
                "\"bindings\": []",
                "\"bindings\":[[\"one\",\"a\",\"one\",\"b\"]]",
                "object shape",
            ),
            ("sha256:", "sha512:", "expected sha256"),
            (
                "\"sunder-scalar-v1\"",
                "\"sunder-scalar-v2\"",
                "unsupported adapter",
            ),
            ("\"51.0.1\"", "\"51.01.1\"", "invalid engine version"),
            ("\"51.0.1\"", "\"+51.0.1\"", "invalid engine version"),
            ("\"51.0.1\"", "\"51.0\"", "invalid engine version"),
            ("\"51.0.1\"", "\"51.0.1.0\"", "invalid engine version"),
            ("\"51.0.1\"", "\"51.0.a\"", "invalid engine version"),
            (
                "\"grants\": []",
                "\"grants\":[\"protected-kv\",\"protected-kv\"]",
                "duplicate",
            ),
            (
                "\"bindings\": []",
                "\"bindings\":[{\"consumer\":\"one\",\"import\":\"sunder:demo/storage@0.1.0\",\"provider\":\"one\",\"export\":\"sunder:demo/storage@0.1.0\"}]",
                "binding cycle",
            ),
        ] {
            let bad = GOLD.replacen(original, replacement, 1);
            assert!(
                format!("{:#}", Contract::parse(bad.as_bytes()).unwrap_err()).contains(message),
                "{bad}"
            );
        }
        let empty_components = r#"{
            "contract_id": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "contract": {
                "schema_version": 1,
                "canonicalization_version": 1,
                "manifest_schema_version": 1,
                "adapter": "sunder-scalar-v1",
                "wasmtime": "51.0.1",
                "composition": "single",
                "entrypoint": null,
                "components": [],
                "bindings": []
            }
        }"#;
        assert!(
            format!(
                "{:#}",
                Contract::parse(empty_components.as_bytes()).unwrap_err()
            )
            .contains("requires components")
        );
        let gold = Contract::parse(GOLD.as_bytes()).unwrap();
        let escaped = GOLD.replace("\"single\"", "\"\\u0073ingle\"");
        assert_eq!(Contract::parse(escaped.as_bytes()).unwrap().id(), gold.id());
        let reordered_keys = format!(
            r#"{{"contract":{{"bindings":[],"components":[{{"grants":[],"artifact_digest":"sha256:24eaf3439a60c96764c4f2c92a0a81b52bd4fe5d5b91f090184a0f6486b1bf29","id":"one"}}],"entrypoint":null,"composition":"single","wasmtime":"51.0.1","adapter":"sunder-scalar-v1","manifest_schema_version":1,"canonicalization_version":1,"schema_version":1}},"contract_id":"{}"}}"#,
            gold.id()
        );
        assert_eq!(
            Contract::parse(reordered_keys.as_bytes()).unwrap().id(),
            gold.id()
        );
    }
    #[test]
    fn multi_grant_normalization_produces_identical_identity() {
        let make = |grants: &[&str]| {
            let mut payload = Payload {
                schema_version: 1,
                canonicalization_version: 1,
                manifest_schema_version: 1,
                adapter: ADAPTER.into(),
                wasmtime: ENGINE.into(),
                composition: "multi-cap".into(),
                entrypoint: None,
                components: vec![Instance {
                    allocation: None,
                    id: "one".into(),
                    artifact_digest: Digest::hash(b""),
                    grants: grants.iter().map(|s| (*s).into()).collect(),
                }],
                resources: None,
                bindings: vec![],
            };
            payload.normalize_order();
            payload
        };
        let ordered = make(&["cap-a", "cap-b"]);
        let reversed = make(&["cap-b", "cap-a"]);
        assert_eq!(ordered, reversed);
        assert_eq!(
            serde_json::to_vec(&ordered).unwrap(),
            serde_json::to_vec(&reversed).unwrap()
        );
        assert_eq!(ordered.identity().unwrap(), reversed.identity().unwrap());
    }
    #[test]
    fn lockfile_permissions_respect_umask_and_preserve_existing_mode() {
        assert_eq!(new_lockfile_mode(0o022), 0o644);
        assert_eq!(new_lockfile_mode(0o000), 0o644);
        assert_eq!(new_lockfile_mode(0o027), 0o640);
        assert_eq!(new_lockfile_mode(0o077), 0o600);
        let lock = Contract::parse(GOLD.as_bytes()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sunder.lock");
        lock.write(&path, false).unwrap();
        let expected_new = new_lockfile_mode(process_umask());
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            expected_new
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        lock.write(&path, true).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
