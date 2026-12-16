//! PBS integration protocol draft 0.1. No executable plugin code is loaded.
use anyhow::{Error, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub mod package;

pub const PROTOCOL_VERSION: &str = "0.1";
pub const CAPABILITIES: &[&str] = &[
    "jobs.read",
    "jobs.write",
    "jobs.run",
    "tasks.read",
    "tasks.cancel",
    "snapshots.read",
    "files.restore",
    "sql.discover",
    "sql.restore",
    "notifications.configure",
    "metrics.read",
    "relay.read",
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub protocol: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub runtime: String,
    pub capabilities: Vec<String>,
}

impl Manifest {
    pub fn validate(&self) -> Result<(), Error> {
        ensure!(
            self.protocol == PROTOCOL_VERSION,
            "unsupported plugin protocol"
        );
        ensure!(
            (3..=80).contains(&self.id.len()) && self.id.contains('.'),
            "id must be a reverse domain name"
        );
        for part in self.id.split('.') {
            ensure!(
                !part.is_empty()
                    && !part.starts_with('-')
                    && !part.ends_with('-')
                    && part
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
                "invalid plugin id"
            );
        }
        ensure!(
            self.name
                .chars()
                .any(|c| !c.is_whitespace() && c != '\u{feff}')
                && self.name.chars().count() <= 120
                && !self.name.chars().any(char::is_control),
            "invalid plugin name"
        );
        let parts: Vec<_> = self.version.split('.').collect();
        ensure!(
            self.version.len() <= 64
                && parts.len() == 3
                && parts.iter().all(|p| !p.is_empty()
                    && (p.len() == 1 || !p.starts_with('0'))
                    && p.bytes().all(|c| c.is_ascii_digit())),
            "version must be a numeric major.minor.patch"
        );
        ensure!(self.runtime == "remote-agent", "unsupported runtime");
        ensure!(
            !self.capabilities.is_empty(),
            "capabilities must not be empty"
        );
        let mut seen = BTreeSet::new();
        for cap in &self.capabilities {
            ensure!(
                CAPABILITIES.contains(&cap.as_str()),
                "unknown capability: {cap}"
            );
            ensure!(seen.insert(cap), "duplicate capability: {cap}");
        }
        Ok(())
    }
}

/// Initial registration only. Activation is intentionally unavailable until enrollment exists.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    pub manifest: Manifest,
    pub endpoint: String,
    pub certificate_sha256: String,
}

impl Registration {
    pub fn validate(&self) -> Result<(), Error> {
        self.manifest.validate()?;
        ensure!(self.endpoint.len() <= 2048, "endpoint too long");
        let url = url::Url::parse(&self.endpoint)?;
        ensure!(
            url.scheme() == "https" && url.host_str().is_some() && url.port() != Some(0),
            "agent endpoint requires HTTPS"
        );
        ensure!(
            url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
                && url.path() == "/",
            "endpoint must be an HTTPS origin without credentials"
        );
        ensure!(
            self.endpoint == url.origin().ascii_serialization()
                || self.endpoint == format!("{}/", url.origin().ascii_serialization()),
            "endpoint must be a canonical HTTPS origin"
        );
        ensure!(
            self.certificate_sha256.len() == 64
                && self
                    .certificate_sha256
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit()),
            "certificate pin must contain 64 hex digits"
        );
        Ok(())
    }
}

/// Intersect requested capabilities with operator-approved grants; fail closed on version mismatch.
pub fn negotiate(
    protocol: &str,
    requested: &[String],
    granted: &[String],
) -> Result<Vec<String>, Error> {
    if protocol != PROTOCOL_VERSION {
        bail!("unsupported plugin protocol");
    }
    ensure!(
        requested
            .iter()
            .chain(granted)
            .all(|c| CAPABILITIES.contains(&c.as_str())),
        "unknown capability"
    );
    Ok(requested
        .iter()
        .filter(|c| granted.contains(c))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manifest() -> Manifest {
        serde_json::from_str(include_str!("../../docs/plugins/examples/pbsgui.json")).unwrap()
    }
    #[test]
    fn reference_manifest_is_valid() {
        manifest().validate().unwrap();
    }
    #[test]
    fn reject_incompatible_and_malformed_manifests() {
        for (field, value) in [
            ("protocol", "1.0"),
            ("id", "../../root"),
            ("version", "01.0.0"),
            ("runtime", "native"),
        ] {
            let mut json = serde_json::to_value(manifest()).unwrap();
            json[field] = value.into();
            assert!(
                serde_json::from_value::<Manifest>(json)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        let mut m = manifest();
        m.capabilities.push("shell.exec".into());
        assert!(m.validate().is_err());
        let mut m = manifest();
        m.capabilities.push(m.capabilities[0].clone());
        assert!(m.validate().is_err());
    }
    #[test]
    fn reject_unknown_fields() {
        let mut json = serde_json::to_value(manifest()).unwrap();
        json["install_script"] = "evil".into();
        assert!(serde_json::from_value::<Manifest>(json).is_err());
    }
    #[test]
    fn registration_requires_secure_origin_and_pin() {
        let mut r = Registration {
            manifest: manifest(),
            endpoint: "https://agent.example:8443".into(),
            certificate_sha256: "a".repeat(64),
        };
        r.validate().unwrap();
        for endpoint in [
            "http://agent.example",
            "https://user:pass@agent.example",
            "https://agent.example/path",
            "https://agent.example?token=secret",
            "file:///etc/passwd",
            "https://agent.example/path/..",
            "https://agent.example\n",
            "https://agent.example:0",
        ] {
            r.endpoint = endpoint.into();
            assert!(r.validate().is_err());
        }
        r.endpoint = "https://agent.example".into();
        r.certificate_sha256 = "invalid".into();
        assert!(r.validate().is_err());
    }
    #[test]
    fn negotiation_never_expands_grants() {
        let requested = vec!["jobs.read".into(), "jobs.run".into()];
        let granted = vec!["jobs.read".into()];
        assert_eq!(negotiate("0.1", &requested, &granted).unwrap(), granted);
        assert!(negotiate("1.0", &requested, &granted).is_err());
        assert!(negotiate("0.1", &["shell.exec".into()], &granted).is_err());
    }
}
