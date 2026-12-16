//! Protocol 1.0 package lifecycle. Only signed declarative data is installed.
use anyhow::{Error, ensure};
use openssl::{
    pkey::{Id, PKey},
    sign::Verifier,
};
use pbs_api_types::{PRIV_SYS_AUDIT, PRIV_SYS_MODIFY};
use pbs_plugin_protocol::package::{Registry, SignedPackage};
use proxmox_router::{Permission, Router, RpcEnvironment};
use proxmox_schema::api;
use serde_json::{Map, Value, json};

const CONFIG: &str = "/etc/proxmox-backup/plugin-packages.json";
const LOCK: &str = "/etc/proxmox-backup/.plugin-packages.lck";

fn read() -> Result<(Registry, [u8; 32]), Error> {
    let raw = proxmox_sys::fs::file_read_optional_string(CONFIG)?
        .unwrap_or_else(|| "{\"plugins\":{},\"retained_configuration\":{}}".into());
    ensure!(
        raw.len() <= 16 * 1024 * 1024,
        "plugin registry exceeds its size limit"
    );
    Ok((
        serde_json::from_str(&raw)?,
        openssl::sha::sha256(raw.as_bytes()),
    ))
}
fn save(registry: &Registry) -> Result<(), Error> {
    let raw = serde_json::to_vec_pretty(registry)?;
    ensure!(
        raw.len() <= 16 * 1024 * 1024,
        "plugin registry exceeds its size limit"
    );
    proxmox_product_config::replace_privileged_config(CONFIG, &raw)
}

fn verify(package: &SignedPackage, confirmation: &str) -> Result<String, Error> {
    package.manifest()?;
    let public_key = hex::decode(&package.public_key)?;
    let fingerprint = hex::encode(openssl::sha::sha256(&public_key));
    ensure!(
        confirmation == fingerprint,
        "publisher fingerprint confirmation does not match the package key"
    );
    let key = PKey::public_key_from_raw_bytes(&public_key, Id::ED25519)?;
    ensure!(
        Verifier::new_without_digest(&key)?.verify_oneshot(
            &hex::decode(&package.signature)?,
            package.payload.as_bytes()
        )?,
        "invalid package signature"
    );
    Ok(fingerprint)
}

#[api(
    input: { properties: {} },
    returns: { description: "Installed protocol 1.0 plugins.", type: Array, items: {
        description: "A signed plugin, configuration and lifecycle state.", type: Object,
        additional_properties: true, properties: {},
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_AUDIT, false) },
)]
/// List installed declarative plugins and their bounded operation history.
pub fn list_packages(rpcenv: &mut dyn RpcEnvironment) -> Result<Vec<Value>, Error> {
    let (registry, digest) = read()?;
    rpcenv["digest"] = hex::encode(digest).into();
    registry
        .plugins
        .into_iter()
        .map(|(id, item)| {
            let manifest = item.package.manifest()?;
            Ok(
                json!({ "id": id, "name": manifest.name, "version": manifest.version,
            "state": if item.enabled {"enabled"} else {"disabled"}, "manifest": manifest,
            "configuration": item.configuration, "publisher": item.publisher,
            "can_rollback": item.previous.is_some(), "receipts": item.receipts }),
            )
        })
        .collect()
}

#[api(
    protected: true,
    input: { properties: {
        package: { type: String, max_length: 65536, description: "Signed .pbsplugin.json envelope." },
        publisher: { type: String, max_length: 64, description: "Independently confirmed publisher SHA-256 fingerprint." },
        grants: { type: String, max_length: 1024, description: "Explicitly approved capability array encoded as JSON." },
        reset_configuration: { type: bool, optional: true, default: false, description: "Explicitly discard retained settings and use defaults when reinstalling an uninstalled plugin." },
        digest: { type: String, max_length: 64, description: "Current registry digest." },
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_MODIFY, false) },
)]
/// Verify and install or update a signed declarative package, initially disabled.
pub fn install_package(
    package: String,
    publisher: String,
    grants: String,
    digest: String,
    reset_configuration: bool,
) -> Result<(), Error> {
    ensure!(
        package.len() <= pbs_plugin_protocol::package::MAX_PACKAGE,
        "package exceeds 64 KiB"
    );
    let package: SignedPackage = serde_json::from_str(&package)?;
    let publisher = verify(&package, &publisher)?;
    let grants: Vec<String> = serde_json::from_str(&grants)?;
    let _lock = pbs_config::open_backup_lockfile(LOCK, None, true)?;
    let (mut registry, expected) = read()?;
    pbs_config::detect_modified_configuration_file(Some(digest), &expected)?;
    registry.install_verified(package, publisher, &grants, reset_configuration)?;
    save(&registry)
}

#[api(
    protected: true,
    input: { properties: {
        id: { type: String, max_length: 80, description: "Plugin identifier." },
        operation: { type: String, max_length: 16, description: "configure, enable, disable or rollback." },
        configuration: { type: String, optional: true, max_length: 16384, description: "Complete typed configuration JSON object." },
        digest: { type: String, max_length: 64, description: "Current registry digest." },
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_MODIFY, false) },
)]
/// Configure or change the lifecycle state of an installed plugin.
pub fn change_package(
    id: String,
    operation: String,
    configuration: Option<String>,
    digest: String,
) -> Result<(), Error> {
    let config: Option<Map<String, Value>> = configuration
        .map(|s| serde_json::from_str(&s))
        .transpose()?;
    let _lock = pbs_config::open_backup_lockfile(LOCK, None, true)?;
    let (mut registry, expected) = read()?;
    pbs_config::detect_modified_configuration_file(Some(digest), &expected)?;
    registry.change(&id, &operation, config)?;
    save(&registry)
}

#[api(
    protected: true,
    input: { properties: {
        id: { type: String, max_length: 80, description: "Plugin identifier." },
        forget_configuration: { type: bool, optional: true, default: false, description: "Explicitly discard plugin settings on removal." },
        digest: { type: String, max_length: 64, description: "Current registry digest." },
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_MODIFY, false) },
)]
/// Uninstall a disabled plugin, retaining its configuration for reinstallation.
pub fn uninstall_package(
    id: String,
    digest: String,
    forget_configuration: bool,
) -> Result<(), Error> {
    let _lock = pbs_config::open_backup_lockfile(LOCK, None, true)?;
    let (mut registry, expected) = read()?;
    pbs_config::detect_modified_configuration_file(Some(digest), &expected)?;
    registry.uninstall(&id, !forget_configuration)?;
    save(&registry)
}

#[api(
    protected: true,
    input: { properties: {
        id: { type: String, max_length: 80, description: "Plugin identifier." },
        action: { type: String, max_length: 48, description: "Manifest action identifier." },
        operation_id: { type: String, max_length: 32, description: "Client-generated 128-bit operation ID in hexadecimal." },
        digest: { type: String, max_length: 64, description: "Current registry digest." },
    } },
    returns: { description: "Completed action receipt.", type: Object, additional_properties: true, properties: {} },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_MODIFY, false) },
)]
/// Run a bounded declarative action and durably record its result before returning.
pub fn run_action(
    id: String,
    action: String,
    operation_id: String,
    digest: String,
    rpcenv: &mut dyn RpcEnvironment,
) -> Result<Value, Error> {
    let actor = rpcenv
        .get_auth_id()
        .ok_or_else(|| anyhow::format_err!("authentication required"))?;
    let _lock = pbs_config::open_backup_lockfile(LOCK, None, true)?;
    let (mut registry, expected) = read()?;
    // A retry can retrieve its immutable receipt even after its first call changed the digest.
    let previous = registry
        .plugins
        .get(&id)
        .and_then(|p| p.receipts.iter().find(|r| r.operation_id == operation_id));
    if previous.is_none() {
        pbs_config::detect_modified_configuration_file(Some(digest), &expected)?;
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() as i64;
    let receipt = registry.run(&id, &action, &operation_id, &actor, timestamp)?;
    save(&registry)?;
    Ok(serde_json::to_value(receipt)?)
}

const RUN_ROUTER: Router = Router::new().post(&API_METHOD_RUN_ACTION);
pub const ROUTER: Router = Router::new()
    .get(&API_METHOD_LIST_PACKAGES)
    .post(&API_METHOD_INSTALL_PACKAGE)
    .put(&API_METHOD_CHANGE_PACKAGE)
    .delete(&API_METHOD_UNINSTALL_PACKAGE)
    .subdirs(&[("run", &RUN_ROUTER)]);

#[cfg(test)]
mod tests {
    use super::*;
    use openssl::sign::Signer;
    #[test]
    fn signatures_require_the_confirmed_key_and_untampered_payload() {
        let key = PKey::generate_ed25519().unwrap();
        let payload = include_str!("../../../plugins/hello-pbs/manifest.json").to_string();
        let signature = Signer::new_without_digest(&key)
            .unwrap()
            .sign_oneshot_to_vec(payload.as_bytes())
            .unwrap();
        let public = key.raw_public_key().unwrap();
        let publisher = hex::encode(openssl::sha::sha256(&public));
        let mut package = SignedPackage {
            payload,
            public_key: hex::encode(public),
            signature: hex::encode(signature),
        };
        assert_eq!(verify(&package, &publisher).unwrap(), publisher);
        assert!(verify(&package, &"0".repeat(64)).is_err());
        package.payload = package.payload.replace("World", "Mallory");
        assert!(verify(&package, &publisher).is_err());
    }
}
