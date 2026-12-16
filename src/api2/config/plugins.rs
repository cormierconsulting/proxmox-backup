//! Experimental plugin registrations. This API never downloads or executes plugin code.
use anyhow::{Error, bail};
use pbs_api_types::{PRIV_SYS_AUDIT, PRIV_SYS_MODIFY};
use pbs_plugin_protocol::Registration;
use proxmox_router::{Permission, Router, RpcEnvironment};
use proxmox_schema::api;
use serde_json::{Value, json};

const CONFIG: &str = "/etc/proxmox-backup/plugins.json";
const LOCK: &str = "/etc/proxmox-backup/.plugins.lck";

fn read() -> Result<(Vec<Registration>, [u8; 32]), Error> {
    let raw = proxmox_sys::fs::file_read_optional_string(CONFIG)?.unwrap_or_else(|| "[]".into());
    Ok((
        serde_json::from_str(&raw)?,
        openssl::sha::sha256(raw.as_bytes()),
    ))
}

#[api(
    input: { properties: {} },
    returns: { description: "Plugin registrations (activation pending).", type: Array, items: {
        description: "An integration descriptor and its registration state.",
        type: Object,
        additional_properties: true,
        properties: {},
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_AUDIT, false) },
)]
/// List installed integration descriptors. No credentials are returned.
pub fn list_plugins(rpcenv: &mut dyn RpcEnvironment) -> Result<Vec<Value>, Error> {
    let (entries, digest) = read()?;
    rpcenv["digest"] = hex::encode(digest).into();
    Ok(entries
        .into_iter()
        .map(|r| {
            json!({
                "id": r.manifest.id, "name": r.manifest.name, "version": r.manifest.version,
                "protocol": r.manifest.protocol, "capabilities": r.manifest.capabilities,
                "endpoint": r.endpoint, "certificate_sha256": r.certificate_sha256,
                "state": "registered", "manifest": r.manifest,
            })
        })
        .collect())
}

#[api(
    protected: true,
    input: { properties: {
        registration: { type: String, max_length: 16384, description: "Protocol 0.1 registration JSON; no secrets." },
        digest: { type: String, description: "Current configuration SHA-256 digest." },
        replace: { type: bool, optional: true, default: false, description: "Update an existing registration." },
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_MODIFY, false) },
)]
/// Install or update an integration descriptor; remote deployment is not yet implemented.
pub fn register_plugin(registration: String, digest: String, replace: bool) -> Result<(), Error> {
    let registration: Registration = serde_json::from_str(&registration)?;
    registration.validate()?;
    let _lock = pbs_config::open_backup_lockfile(LOCK, None, true)?;
    let (mut entries, expected) = read()?;
    pbs_config::detect_modified_configuration_file(Some(digest), &expected)?;
    let position = entries
        .iter()
        .position(|r| r.manifest.id == registration.manifest.id);
    match (position, replace) {
        (Some(i), true) => entries[i] = registration,
        (None, false) => {
            if entries.len() >= 128 {
                bail!("plugin registration limit reached");
            }
            entries.push(registration);
        }
        (Some(_), false) => bail!("plugin already registered"),
        (None, true) => bail!("plugin is not registered"),
    }
    proxmox_product_config::replace_privileged_config(CONFIG, &serde_json::to_vec_pretty(&entries)?)
}

#[api(
    protected: true,
    input: { properties: {
        id: { type: String, description: "Plugin reverse domain identifier." },
        digest: { type: String, description: "Current configuration SHA-256 digest." },
    } },
    access: { permission: &Permission::Privilege(&[], PRIV_SYS_MODIFY, false) },
)]
/// Remove a registration, retaining all remote backup data and agent software.
pub fn remove_plugin(id: String, digest: String) -> Result<(), Error> {
    let _lock = pbs_config::open_backup_lockfile(LOCK, None, true)?;
    let (mut entries, expected) = read()?;
    pbs_config::detect_modified_configuration_file(Some(digest), &expected)?;
    let len = entries.len();
    entries.retain(|r| r.manifest.id != id);
    if entries.len() == len {
        bail!("plugin is not registered");
    }
    proxmox_product_config::replace_privileged_config(CONFIG, &serde_json::to_vec_pretty(&entries)?)
}

pub const ROUTER: Router = Router::new()
    .get(&API_METHOD_LIST_PLUGINS)
    .post(&API_METHOD_REGISTER_PLUGIN)
    .delete(&API_METHOD_REMOVE_PLUGIN);
