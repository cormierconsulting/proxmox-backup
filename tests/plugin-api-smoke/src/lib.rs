//! Compile the production API module against real Proxmox router/schema macros.
//! Storage and privilege constants are stubs; cryptographic verification is real.
#![allow(dead_code)]
extern crate self as pbs_api_types;
extern crate self as pbs_config;
extern crate self as proxmox_product_config;
extern crate self as proxmox_sys;

pub const PRIV_SYS_AUDIT: u64 = 1;
pub const PRIV_SYS_MODIFY: u64 = 2;
pub mod fs {
    pub fn file_read_optional_string(_: &str) -> Result<Option<String>, anyhow::Error> {
        Ok(None)
    }
}
pub fn open_backup_lockfile(
    _: &str,
    _: Option<std::time::Duration>,
    _: bool,
) -> Result<(), anyhow::Error> {
    Ok(())
}
pub fn detect_modified_configuration_file<T: AsRef<str>>(
    _: Option<T>,
    _: &[u8; 32],
) -> Result<(), anyhow::Error> {
    Ok(())
}
pub fn replace_privileged_config(_: &str, _: &[u8]) -> Result<(), anyhow::Error> {
    Ok(())
}

#[path = "../../../src/api2/config/plugin_packages.rs"]
mod plugin_packages;
#[path = "../../../src/api2/config/plugins.rs"]
mod plugins;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn list_schema_accepts_registered_descriptors() {
        plugins::API_METHOD_LIST_PLUGINS
            .returns
            .schema
            .verify_json(&json!([{
                "id": "com.example.agent", "state": "registered", "manifest": {}
            }]))
            .unwrap();
    }
    #[test]
    fn mutations_remain_protected() {
        assert!(plugins::API_METHOD_REGISTER_PLUGIN.protected);
        assert!(plugins::API_METHOD_REMOVE_PLUGIN.protected);
        assert!(matches!(
            plugins::API_METHOD_LIST_PLUGINS.access.permission,
            proxmox_router::Permission::Privilege(_, PRIV_SYS_AUDIT, false)
        ));
        for method in [
            &plugins::API_METHOD_REGISTER_PLUGIN,
            &plugins::API_METHOD_REMOVE_PLUGIN,
        ] {
            assert!(matches!(
                method.access.permission,
                proxmox_router::Permission::Privilege(_, PRIV_SYS_MODIFY, false)
            ));
        }
        for method in [
            &plugin_packages::API_METHOD_INSTALL_PACKAGE,
            &plugin_packages::API_METHOD_CHANGE_PACKAGE,
            &plugin_packages::API_METHOD_UNINSTALL_PACKAGE,
            &plugin_packages::API_METHOD_RUN_ACTION,
        ] {
            assert!(method.protected);
            assert!(matches!(
                method.access.permission,
                proxmox_router::Permission::Privilege(_, PRIV_SYS_MODIFY, false)
            ));
        }
    }
}
