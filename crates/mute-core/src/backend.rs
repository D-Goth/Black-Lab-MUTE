use serde::{Deserialize, Serialize};

use crate::catalog::{Hive, RegValue};
use crate::error::BackendError;

// [BKD-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStart {
    Automatic,
    Manual,
    Disabled,
}

// [BKD-02]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub admin: bool,
    pub domain_joined: bool,
    pub edition: String,
}

// [BKD-03]
pub trait Backend {
    fn name(&self) -> &'static str;
    fn context(&self) -> Context;
    fn registry_get(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
    ) -> Result<Option<RegValue>, BackendError>;
    fn registry_set(
        &mut self,
        hive: Hive,
        path: &str,
        name: &str,
        value: &RegValue,
    ) -> Result<(), BackendError>;
    fn registry_delete(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), BackendError>;
    fn appx_find(&self, name: &str) -> Result<Vec<String>, BackendError>;
    fn appx_remove(&mut self, full_name: &str) -> Result<(), BackendError>;
    fn service_get(&self, name: &str) -> Result<Option<ServiceStart>, BackendError>;
    fn service_set(&mut self, name: &str, start: ServiceStart) -> Result<(), BackendError>;
    fn feature_get(&self, name: &str) -> Result<Option<bool>, BackendError>;
    fn feature_set(&mut self, name: &str, enabled: bool) -> Result<(), BackendError>;
    fn uninstall_find(&self, candidates: &[String]) -> Result<Option<String>, BackendError>;
    fn uninstall_run(&mut self, program: &str, args: &str) -> Result<(), BackendError>;
    fn clean_measure(&self, path: &str) -> Result<u64, BackendError>;
    fn clean_run(&mut self, path: &str) -> Result<u64, BackendError>;
    fn restore_point(&mut self, description: &str) -> Result<(), BackendError>;
}

// [BKD-04]
impl Backend for Box<dyn Backend + Send> {
    fn name(&self) -> &'static str {
        (**self).name()
    }
    fn context(&self) -> Context {
        (**self).context()
    }
    fn registry_get(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
    ) -> Result<Option<RegValue>, BackendError> {
        (**self).registry_get(hive, path, name)
    }
    fn registry_set(
        &mut self,
        hive: Hive,
        path: &str,
        name: &str,
        value: &RegValue,
    ) -> Result<(), BackendError> {
        (**self).registry_set(hive, path, name, value)
    }
    fn registry_delete(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), BackendError> {
        (**self).registry_delete(hive, path, name)
    }
    fn appx_find(&self, name: &str) -> Result<Vec<String>, BackendError> {
        (**self).appx_find(name)
    }
    fn appx_remove(&mut self, full_name: &str) -> Result<(), BackendError> {
        (**self).appx_remove(full_name)
    }
    fn service_get(&self, name: &str) -> Result<Option<ServiceStart>, BackendError> {
        (**self).service_get(name)
    }
    fn service_set(&mut self, name: &str, start: ServiceStart) -> Result<(), BackendError> {
        (**self).service_set(name, start)
    }
    fn feature_get(&self, name: &str) -> Result<Option<bool>, BackendError> {
        (**self).feature_get(name)
    }
    fn feature_set(&mut self, name: &str, enabled: bool) -> Result<(), BackendError> {
        (**self).feature_set(name, enabled)
    }
    fn uninstall_find(&self, candidates: &[String]) -> Result<Option<String>, BackendError> {
        (**self).uninstall_find(candidates)
    }
    fn uninstall_run(&mut self, program: &str, args: &str) -> Result<(), BackendError> {
        (**self).uninstall_run(program, args)
    }
    fn clean_measure(&self, path: &str) -> Result<u64, BackendError> {
        (**self).clean_measure(path)
    }
    fn clean_run(&mut self, path: &str) -> Result<u64, BackendError> {
        (**self).clean_run(path)
    }
    fn restore_point(&mut self, description: &str) -> Result<(), BackendError> {
        (**self).restore_point(description)
    }
}
