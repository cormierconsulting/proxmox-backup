//! PBS Plugin Protocol 1.0: signed, declarative UI integrations.
//! Plugins are data, interpreted by bounded host operations; no plugin code is executed.
use anyhow::{Error, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSION: &str = "1.0";
pub const MAX_PACKAGE: usize = 65536;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedPackage {
    pub payload: String,
    pub public_key: String,
    pub signature: String,
}

impl SignedPackage {
    pub fn manifest(&self) -> Result<PackageManifest, Error> {
        ensure!(
            self.payload.len() <= 32768,
            "package payload exceeds 32 KiB"
        );
        ensure!(
            self.public_key.len() == 64 && self.public_key.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid Ed25519 public key"
        );
        ensure!(
            self.signature.len() == 128 && self.signature.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid Ed25519 signature"
        );
        let manifest: PackageManifest = serde_json::from_str(&self.payload)?;
        manifest.validate()?;
        Ok(manifest)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageManifest {
    pub protocol: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub runtime: String,
    pub capabilities: Vec<String>,
    pub configuration: Vec<Field>,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub id: String,
    pub label: String,
    pub kind: FieldKind,
    pub default: Value,
    #[serde(default)]
    pub choices: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    String,
    Boolean,
    Integer,
    Enum,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub id: String,
    pub label: String,
    pub operation: String,
    pub template: String,
}

fn identifier(id: &str) -> bool {
    !id.is_empty()
        && !["__proto__", "prototype", "constructor"].contains(&id)
        && id.len() <= 48
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}
fn display(text: &str, max: usize) -> bool {
    text.chars().any(|c| !c.is_whitespace() && c != '\u{feff}')
        && text.chars().count() <= max
        && !text.chars().any(char::is_control)
}

impl Field {
    fn validate_value(&self, value: &Value) -> Result<(), Error> {
        let valid = match self.kind {
            FieldKind::String => value
                .as_str()
                .is_some_and(|s| s.chars().count() <= 256 && !s.chars().any(char::is_control)),
            FieldKind::Boolean => value.is_boolean(),
            FieldKind::Integer => value
                .as_f64()
                .is_some_and(|n| n.fract() == 0.0 && (-1000000.0..=1000000.0).contains(&n)),
            FieldKind::Enum => value
                .as_str()
                .is_some_and(|s| self.choices.iter().any(|choice| choice == s)),
        };
        ensure!(valid, "invalid value for configuration field '{}'", self.id);
        Ok(())
    }
}

impl PackageManifest {
    pub fn validate(&self) -> Result<(), Error> {
        ensure!(
            self.protocol == VERSION && self.runtime == "declarative",
            "unsupported protocol or runtime"
        );
        // Identity and numeric-version rules are shared with the legacy descriptor protocol.
        super::Manifest {
            protocol: super::PROTOCOL_VERSION.into(),
            id: self.id.clone(),
            name: self.name.clone(),
            version: self.version.clone(),
            runtime: "remote-agent".into(),
            capabilities: vec!["jobs.read".into()],
        }
        .validate()?;
        ensure!(
            display(&self.description, 1000),
            "invalid plugin description"
        );
        ensure!(
            self.capabilities == ["ui.message"],
            "unsupported capabilities; expected ui.message"
        );
        ensure!(
            self.configuration.len() <= 16 && (1..=16).contains(&self.actions.len()),
            "too many fields or invalid action count"
        );
        let mut fields = BTreeSet::new();
        for field in &self.configuration {
            ensure!(
                identifier(&field.id) && fields.insert(&field.id) && display(&field.label, 80),
                "invalid or duplicate configuration field"
            );
            if field.kind == FieldKind::Enum {
                ensure!(
                    (1..=16).contains(&field.choices.len())
                        && field.choices.iter().all(|s| display(s, 80))
                        && field.choices.iter().collect::<BTreeSet<_>>().len()
                            == field.choices.len(),
                    "invalid enum choices"
                );
            } else {
                ensure!(field.choices.is_empty(), "choices require an enum field");
            }
            field.validate_value(&field.default)?;
        }
        let defaults = self.defaults();
        let mut actions = BTreeSet::new();
        for action in &self.actions {
            ensure!(
                identifier(&action.id) && actions.insert(&action.id) && display(&action.label, 80),
                "invalid or duplicate action"
            );
            ensure!(
                action.operation == "ui.message" && display(&action.template, 4096),
                "unsupported action operation or template"
            );
            render(&action.template, &defaults)?;
        }
        Ok(())
    }

    pub fn defaults(&self) -> Map<String, Value> {
        self.configuration
            .iter()
            .map(|f| (f.id.clone(), f.default.clone()))
            .collect()
    }

    pub fn validate_config(&self, config: &Map<String, Value>) -> Result<(), Error> {
        ensure!(
            config.len() == self.configuration.len(),
            "configuration fields must match the manifest"
        );
        for field in &self.configuration {
            field.validate_value(config.get(&field.id).ok_or_else(|| {
                anyhow::format_err!("missing configuration field '{}'", field.id)
            })?)?;
        }
        Ok(())
    }
}

fn render(template: &str, config: &Map<String, Value>) -> Result<String, Error> {
    let mut result = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        ensure!(
            !rest[..start].contains("}}"),
            "unmatched template delimiter"
        );
        result.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        let end = rest
            .find("}}")
            .ok_or_else(|| anyhow::format_err!("unclosed template variable"))?;
        let id = &rest[..end];
        ensure!(identifier(id), "invalid template variable");
        let value = config
            .get(id)
            .ok_or_else(|| anyhow::format_err!("unknown template variable '{}'", id))?;
        match value {
            Value::String(s) => result.push_str(s),
            _ => result.push_str(&value.to_string()),
        }
        rest = &rest[end + 2..];
    }
    ensure!(!rest.contains("}}"), "unmatched template delimiter");
    result.push_str(rest);
    ensure!(result.len() <= 8192, "rendered message exceeds 8 KiB");
    Ok(result)
}

fn newer(candidate: &str, installed: &str) -> bool {
    for (a, b) in candidate.split('.').zip(installed.split('.')) {
        let order = a.len().cmp(&b.len()).then_with(|| a.cmp(b));
        if !order.is_eq() {
            return order.is_gt();
        }
    }
    false
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub operation_id: String,
    pub action: String,
    pub actor: String,
    pub message: String,
    pub timestamp: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Installed {
    pub package: SignedPackage,
    pub publisher: String,
    pub enabled: bool,
    pub configuration: Map<String, Value>,
    pub previous: Option<SignedPackage>,
    pub receipts: Vec<Receipt>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    pub plugins: BTreeMap<String, Installed>,
    pub retained_configuration: BTreeMap<String, Map<String, Value>>,
}

impl Registry {
    /// The host MUST verify the signature and explicit publisher confirmation before calling.
    pub fn install_verified(
        &mut self,
        package: SignedPackage,
        publisher: String,
        grants: &[String],
        reset_configuration: bool,
    ) -> Result<(), Error> {
        let manifest = package.manifest()?;
        ensure!(
            grants == manifest.capabilities,
            "explicit capability approval is required"
        );
        ensure!(
            publisher.len() == 64 && publisher.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid publisher fingerprint"
        );
        if let Some(current) = self.plugins.get_mut(&manifest.id) {
            ensure!(!reset_configuration, "configuration reset applies only to an uninstalled plugin");
            ensure!(!current.enabled, "disable the plugin before updating");
            ensure!(
                current.publisher == publisher
                    && current
                        .package
                        .public_key
                        .eq_ignore_ascii_case(&package.public_key),
                "publisher key changes require uninstall and explicit trust approval"
            );
            ensure!(
                newer(&manifest.version, &current.package.manifest()?.version),
                "updates require a newer version"
            );
            manifest.validate_config(&current.configuration)?;
            current.previous = Some(std::mem::replace(&mut current.package, package));
            current.receipts.clear();
        } else {
            ensure!(self.plugins.len() < 32, "plugin limit reached");
            let config = if reset_configuration {
                manifest.defaults()
            } else {
                self.retained_configuration
                    .get(&manifest.id)
                    .cloned()
                    .unwrap_or_else(|| manifest.defaults())
            };
            manifest.validate_config(&config)?;
            self.retained_configuration.remove(&manifest.id);
            self.plugins.insert(
                manifest.id,
                Installed {
                    package,
                    publisher,
                    enabled: false,
                    configuration: config,
                    previous: None,
                    receipts: Vec::new(),
                },
            );
        }
        Ok(())
    }

    pub fn change(
        &mut self,
        id: &str,
        operation: &str,
        config: Option<Map<String, Value>>,
    ) -> Result<(), Error> {
        let item = self
            .plugins
            .get_mut(id)
            .ok_or_else(|| anyhow::format_err!("plugin is not installed"))?;
        match operation {
            "configure" => {
                ensure!(!item.enabled, "disable the plugin before configuring");
                let config =
                    config.ok_or_else(|| anyhow::format_err!("configuration is required"))?;
                item.package.manifest()?.validate_config(&config)?;
                item.configuration = config;
            }
            "enable" => {
                item.package
                    .manifest()?
                    .validate_config(&item.configuration)?;
                item.enabled = true;
            }
            "disable" => item.enabled = false,
            "rollback" => {
                ensure!(!item.enabled, "disable the plugin before rollback");
                let previous = item
                    .previous
                    .as_ref()
                    .ok_or_else(|| anyhow::format_err!("no previous package"))?;
                previous.manifest()?.validate_config(&item.configuration)?;
                item.package = item.previous.take().unwrap();
                item.receipts.clear();
            }
            _ => bail!("unsupported lifecycle operation"),
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<(), Error> {
        self.uninstall(id, true)
    }

    pub fn uninstall(&mut self, id: &str, retain_configuration: bool) -> Result<(), Error> {
        let item = self
            .plugins
            .get(id)
            .ok_or_else(|| anyhow::format_err!("plugin is not installed"))?;
        ensure!(!item.enabled, "disable the plugin before removing");
        ensure!(
            !retain_configuration
                || self.retained_configuration.contains_key(id)
                || self.retained_configuration.len() < 32,
            "retained configuration limit reached"
        );
        let item = self.plugins.remove(id).unwrap();
        if retain_configuration {
            self.retained_configuration
                .insert(id.into(), item.configuration);
        } else {
            self.retained_configuration.remove(id);
        }
        Ok(())
    }

    pub fn run(
        &mut self,
        id: &str,
        action: &str,
        operation_id: &str,
        actor: &str,
        timestamp: i64,
    ) -> Result<Receipt, Error> {
        ensure!(
            operation_id.len() == 32 && operation_id.bytes().all(|c| c.is_ascii_hexdigit()),
            "operation ID must contain 32 hex digits"
        );
        let item = self
            .plugins
            .get_mut(id)
            .ok_or_else(|| anyhow::format_err!("plugin is not installed"))?;
        ensure!(item.enabled, "plugin is disabled");
        if let Some(previous) = item
            .receipts
            .iter()
            .find(|r| r.operation_id == operation_id)
        {
            ensure!(
                previous.action == action && previous.actor == actor,
                "operation ID was already used for a different request"
            );
            return Ok(previous.clone());
        }
        let manifest = item.package.manifest()?;
        manifest.validate_config(&item.configuration)?;
        let action = manifest
            .actions
            .iter()
            .find(|a| a.id == action)
            .ok_or_else(|| anyhow::format_err!("unknown action"))?;
        let receipt = Receipt {
            operation_id: operation_id.into(),
            action: action.id.clone(),
            actor: actor.into(),
            message: render(&action.template, &item.configuration)?,
            timestamp,
        };
        if item.receipts.len() >= 8 {
            item.receipts.remove(0);
        }
        item.receipts.push(receipt.clone());
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn package(version: &str) -> SignedPackage {
        let mut manifest: Value =
            serde_json::from_str(include_str!("../../plugins/hello-pbs/manifest.json")).unwrap();
        manifest["version"] = version.into();
        SignedPackage {
            payload: serde_json::to_string(&manifest).unwrap(),
            public_key: "a".repeat(64),
            signature: "b".repeat(128),
        }
    }
    const ID: &str = "com.cormierconsulting.hello-pbs";
    const OP: &str = "0123456789abcdef0123456789abcdef";
    fn registry() -> Registry {
        let mut r = Registry::default();
        r.install_verified(package("1.0.0"), "c".repeat(64), &["ui.message".into()], false)
            .unwrap();
        r
    }
    #[test]
    fn full_lifecycle_persists_results_and_preserves_configuration() {
        let mut r = registry();
        assert!(r.run(ID, "hello", OP, "root@pam", 100).is_err());
        let mut config = r.plugins[ID].configuration.clone();
        config.insert("name".into(), "Alice".into());
        r.change(ID, "configure", Some(config.clone())).unwrap();
        r.change(ID, "enable", None).unwrap();
        let result = r.run(ID, "hello", OP, "root@pam", 100).unwrap();
        assert!(result.message.contains("Hello, Alice!"));
        let mut r: Registry = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        let repeated = r.run(ID, "hello", OP, "root@pam", 200).unwrap();
        assert_eq!(repeated.timestamp, 100);
        assert_eq!(r.plugins[ID].receipts.len(), 1);
        assert!(r.run(ID, "hello", OP, "other@pam", 200).is_err());
        assert!(r.change(ID, "configure", Some(config.clone())).is_err());
        assert!(r.remove(ID).is_err());
        r.change(ID, "disable", None).unwrap();
        r.install_verified(package("1.1.0"), "c".repeat(64), &["ui.message".into()], false)
            .unwrap();
        assert_eq!(r.plugins[ID].package.manifest().unwrap().version, "1.1.0");
        r.change(ID, "rollback", None).unwrap();
        assert_eq!(r.plugins[ID].package.manifest().unwrap().version, "1.0.0");
        r.remove(ID).unwrap();
        r.install_verified(package("1.0.0"), "c".repeat(64), &["ui.message".into()], false)
            .unwrap();
        assert_eq!(r.plugins[ID].configuration, config);
        assert!(!r.plugins[ID].enabled);
    }
    #[test]
    fn reject_unknown_operations_types_keys_downgrades_and_unapproved_grants() {
        let mut r = Registry::default();
        assert!(
            r.install_verified(package("1.0.0"), "c".repeat(64), &[], false)
                .is_err()
        );
        let mut r = registry();
        let mut invalid = r.plugins[ID].configuration.clone();
        invalid.insert("number".into(), "42".into());
        assert!(r.change(ID, "configure", Some(invalid)).is_err());
        assert!(r.change(ID, "delete_backups", None).is_err());
        assert!(
            r.install_verified(package("0.9.0"), "c".repeat(64), &["ui.message".into()], false)
                .is_err()
        );
        assert!(
            r.install_verified(package("1.1.0"), "d".repeat(64), &["ui.message".into()], false)
                .is_err()
        );
        let mut invalid: Value = serde_json::from_str(&package("1.0.0").payload).unwrap();
        invalid["actions"][0]["operation"] = "shell.exec".into();
        assert!(
            serde_json::from_value::<PackageManifest>(invalid.clone())
                .unwrap()
                .validate()
                .is_err()
        );
        invalid["actions"][0]["operation"] = "ui.message".into();
        invalid["actions"][0]["template"] = "{{unknown}}".into();
        assert!(
            serde_json::from_value::<PackageManifest>(invalid)
                .unwrap()
                .validate()
                .is_err()
        );
    }
    #[test]
    fn templates_treat_configuration_as_text_and_receipts_are_bounded() {
        let mut r = registry();
        r.plugins
            .get_mut(ID)
            .unwrap()
            .configuration
            .insert("name".into(), "{{number}} <script>".into());
        r.change(ID, "enable", None).unwrap();
        for i in 0..12 {
            let result = r
                .run(ID, "hello", &format!("{:032x}", i), "root@pam", i)
                .unwrap();
            assert!(result.message.contains("{{number}} <script>"));
        }
        assert_eq!(r.plugins[ID].receipts.len(), 8);
    }

    #[test]
    fn explicit_configuration_discard_allows_uninstall_when_retention_is_full() {
        let mut r = registry();
        for i in 0..32 {
            r.retained_configuration
                .insert(format!("com.example.plugin{i}"), Map::new());
        }
        assert!(r.remove(ID).is_err());
        r.uninstall(ID, false).unwrap();
        assert!(!r.plugins.contains_key(ID));
        assert!(!r.retained_configuration.contains_key(ID));
    }

    #[test]
    fn explicit_install_reset_recovers_from_incompatible_retained_settings() {
        let mut r = registry();
        let mut changed = package("2.0.0");
        let mut manifest: Value = serde_json::from_str(&changed.payload).unwrap();
        manifest["configuration"][0]["id"] = "new_name".into();
        manifest["actions"][0]["template"] = "Hello {{new_name}}".into();
        changed.payload = serde_json::to_string(&manifest).unwrap();
        assert!(r.install_verified(changed.clone(), "c".repeat(64), &["ui.message".into()], true).is_err());
        r.remove(ID).unwrap();
        assert!(r.install_verified(changed.clone(), "c".repeat(64), &["ui.message".into()], false).is_err());
        assert!(r.retained_configuration.contains_key(ID));
        assert!(!r.plugins.contains_key(ID));
        assert!(r.install_verified(changed.clone(), "c".repeat(64), &[], true).is_err());
        assert!(r.retained_configuration.contains_key(ID));
        r.install_verified(changed, "c".repeat(64), &["ui.message".into()], true).unwrap();
        assert_eq!(r.plugins[ID].configuration["new_name"], "World");
        assert!(!r.plugins[ID].configuration.contains_key("name"));
        assert!(!r.plugins[ID].enabled);
        assert!(!r.retained_configuration.contains_key(ID));
    }
}
