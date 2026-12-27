use std::cell::RefCell;
use std::ffi::c_void;
use std::io;
use std::mem::size_of;

use mute_core::{Backend, BackendError, Context, Hive, RegValue, ServiceStart};
use windows::Management::Deployment::{PackageManager, RemovalOptions};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_INSUFFICIENT_BUFFER, ERROR_SERVICE_DOES_NOT_EXIST, HANDLE, WIN32_ERROR,
};
use windows::Win32::NetworkManagement::NetManagement::{
    NETSETUP_JOIN_STATUS, NetApiBufferFree, NetGetJoinInformation, NetSetupDomainName,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Restore::{
    BEGIN_SYSTEM_CHANGE, END_SYSTEM_CHANGE, MODIFY_SETTINGS, RESTOREPOINTINFOW, SRSetRestorePointW,
    STATEMGRSTATUS,
};
use windows::Win32::System::Services::{
    ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_TYPE, OpenSCManagerW, OpenServiceW,
    QUERY_SERVICE_CONFIGW, QueryServiceConfigW, SC_HANDLE, SC_MANAGER_CONNECT,
    SERVICE_CHANGE_CONFIG, SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG,
    SERVICE_START_TYPE,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::{HSTRING, PCWSTR, PWSTR};
use winreg::RegKey;
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WRITE, REG_DWORD,
    REG_EXPAND_SZ, REG_SZ,
};
use winreg::types::FromRegValue;

use crate::{clean, convert, dism, uninstall};

// [WIN-26]
pub struct WindowsBackend {
    context: Context,
    packages: RefCell<Option<Vec<(String, String)>>>,
}

impl WindowsBackend {
    pub fn new() -> Self {
        Self {
            context: Context {
                admin: is_elevated(),
                domain_joined: is_domain_joined(),
                edition: read_edition(),
            },
            packages: RefCell::new(None),
        }
    }

    fn package_list(&self) -> Result<Vec<(String, String)>, BackendError> {
        if let Some(cached) = self.packages.borrow().as_ref() {
            return Ok(cached.clone());
        }
        init_winrt();
        let manager = PackageManager::new().map_err(win_error("accès aux applications"))?;
        let found = (if self.context.admin {
            manager.FindPackages()
        } else {
            manager.FindPackagesByUserSecurityId(&HSTRING::new())
        })
        .map_err(win_error("liste des applications"))?;
        let mut list = Vec::new();
        for package in found {
            let id = package
                .Id()
                .map_err(win_error("identité d'une application"))?;
            let name = id.Name().map_err(win_error("nom d'une application"))?;
            let full = id
                .FullName()
                .map_err(win_error("nom complet d'une application"))?;
            list.push((name.to_string_lossy(), full.to_string_lossy()));
        }
        *self.packages.borrow_mut() = Some(list.clone());
        Ok(list)
    }
}

impl Default for WindowsBackend {
    fn default() -> Self {
        Self::new()
    }
}

// [WIN-27]
fn win_error(action: &'static str) -> impl Fn(windows::core::Error) -> BackendError {
    move |e| BackendError(format!("{action} : {e}"))
}

// [WIN-28]
fn io_error(action: &str, path: &str, e: &io::Error) -> BackendError {
    BackendError(format!("{action} {path} : {e}"))
}

fn init_winrt() {
    unsafe {
        drop(RoInitialize(RO_INIT_MULTITHREADED));
    }
}

// [WIN-29]
fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned = 0u32;
        let read = GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
        .is_ok();
        drop(CloseHandle(token));
        read && elevation.TokenIsElevated != 0
    }
}

// [WIN-30]
fn is_domain_joined() -> bool {
    unsafe {
        let mut name = PWSTR::null();
        let mut status = NETSETUP_JOIN_STATUS(0);
        if NetGetJoinInformation(PCWSTR::null(), &mut name, &mut status) != 0 {
            return false;
        }
        if !name.is_null() {
            NetApiBufferFree(Some(name.0.cast_const().cast::<c_void>()));
        }
        status.0 == NetSetupDomainName.0
    }
}

// [WIN-31]
fn read_edition() -> String {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", KEY_READ);
    match key {
        Ok(key) => {
            let id: String = key.get_value("EditionID").unwrap_or_default();
            let build: String = key.get_value("CurrentBuildNumber").unwrap_or_default();
            convert::edition_label(&id, build.trim().parse().unwrap_or(0))
        }
        Err(_) => convert::edition_label("", 0),
    }
}

fn root(hive: Hive) -> RegKey {
    RegKey::predef(match hive {
        Hive::Hkcu => HKEY_CURRENT_USER,
        Hive::Hklm => HKEY_LOCAL_MACHINE,
    })
}

// [WIN-32]
struct ScHandle(SC_HANDLE);

impl Drop for ScHandle {
    fn drop(&mut self) {
        unsafe {
            drop(CloseServiceHandle(self.0));
        }
    }
}

fn open_manager() -> Result<ScHandle, BackendError> {
    unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map(ScHandle)
        .map_err(win_error("gestionnaire de services"))
}

fn open_service(
    manager: &ScHandle,
    name: &str,
    access: u32,
) -> Result<Option<ScHandle>, BackendError> {
    let wide = HSTRING::from(name);
    match unsafe { OpenServiceW(manager.0, PCWSTR(wide.as_ptr()), access) } {
        Ok(handle) => Ok(Some(ScHandle(handle))),
        Err(e) if e.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => Ok(None),
        Err(e) => Err(BackendError(format!("service {name} : {e}"))),
    }
}

fn query_start(service: &ScHandle, name: &str) -> Result<u32, BackendError> {
    let mut needed = 0u32;
    let first = unsafe { QueryServiceConfigW(service.0, None, 0, &mut needed) };
    match first {
        Err(e) if e.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {}
        Err(e) => {
            return Err(BackendError(format!(
                "configuration du service {name} : {e}"
            )));
        }
        Ok(()) => {}
    }
    let mut buffer = vec![0u64; (needed as usize).div_ceil(8).max(1)];
    let config = buffer.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    unsafe { QueryServiceConfigW(service.0, Some(config), needed, &mut needed) }
        .map_err(|e| BackendError(format!("configuration du service {name} : {e}")))?;
    Ok(unsafe { (*config).dwStartType.0 })
}

impl Backend for WindowsBackend {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn context(&self) -> Context {
        self.context.clone()
    }

    fn registry_get(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
    ) -> Result<Option<RegValue>, BackendError> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(key) => key,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io_error("lecture de", path, &e)),
        };
        let raw = match key.get_raw_value(name) {
            Ok(raw) => raw,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io_error("lecture de", &format!("{path}\\{name}"), &e)),
        };
        let value = match raw.vtype {
            REG_DWORD => u32::from_reg_value(&raw).map(RegValue::Dword),
            REG_SZ | REG_EXPAND_SZ => String::from_reg_value(&raw).map(RegValue::Text),
            _ => {
                return Err(BackendError(format!(
                    "type de valeur non pris en charge : {path}\\{name}"
                )));
            }
        };
        value
            .map(Some)
            .map_err(|e| io_error("lecture de", &format!("{path}\\{name}"), &e))
    }

    fn registry_set(
        &mut self,
        hive: Hive,
        path: &str,
        name: &str,
        value: &RegValue,
    ) -> Result<(), BackendError> {
        let (key, _) = root(hive)
            .create_subkey_with_flags(path, KEY_WRITE)
            .map_err(|e| io_error("création de", path, &e))?;
        let written = match value {
            RegValue::Dword(number) => key.set_value(name, number),
            RegValue::Text(text) => key.set_value(name, text),
        };
        written.map_err(|e| io_error("écriture de", &format!("{path}\\{name}"), &e))
    }

    fn registry_delete(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), BackendError> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_SET_VALUE) {
            Ok(key) => key,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io_error("ouverture de", path, &e)),
        };
        match key.delete_value(name) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io_error("suppression de", &format!("{path}\\{name}"), &e)),
        }
    }

    fn appx_find(&self, name: &str) -> Result<Vec<String>, BackendError> {
        Ok(self
            .package_list()?
            .into_iter()
            .filter(|(package, _)| package.eq_ignore_ascii_case(name))
            .map(|(_, full)| full)
            .collect())
    }

    fn appx_remove(&mut self, full_name: &str) -> Result<(), BackendError> {
        init_winrt();
        let manager = PackageManager::new().map_err(win_error("accès aux applications"))?;
        if let Some(family) = convert::family_name(full_name) {
            drop(
                manager
                    .DeprovisionPackageForAllUsersAsync(&HSTRING::from(family))
                    .and_then(|operation| operation.join()),
            );
        }
        let result = manager
            .RemovePackageWithOptionsAsync(
                &HSTRING::from(full_name),
                RemovalOptions::RemoveForAllUsers,
            )
            .and_then(|operation| operation.join())
            .map_err(win_error("suppression d'une application"))?;
        let code = result
            .ExtendedErrorCode()
            .map_err(win_error("résultat de la suppression"))?;
        *self.packages.borrow_mut() = None;
        if code.is_err() {
            let text = result
                .ErrorText()
                .map(|t| t.to_string_lossy())
                .unwrap_or_default();
            return Err(BackendError(format!(
                "suppression refusée pour {full_name} : {text}"
            )));
        }
        Ok(())
    }

    fn service_get(&self, name: &str) -> Result<Option<ServiceStart>, BackendError> {
        let manager = open_manager()?;
        let Some(service) = open_service(&manager, name, SERVICE_QUERY_CONFIG)? else {
            return Ok(None);
        };
        Ok(convert::start_from_raw(query_start(&service, name)?))
    }

    fn service_set(&mut self, name: &str, start: ServiceStart) -> Result<(), BackendError> {
        let manager = open_manager()?;
        let service = open_service(&manager, name, SERVICE_CHANGE_CONFIG)?
            .ok_or_else(|| BackendError(format!("service introuvable : {name}")))?;
        unsafe {
            ChangeServiceConfigW(
                service.0,
                ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
                SERVICE_START_TYPE(convert::start_to_raw(start)),
                SERVICE_ERROR(SERVICE_NO_CHANGE),
                PCWSTR::null(),
                PCWSTR::null(),
                None,
                PCWSTR::null(),
                PCWSTR::null(),
                PCWSTR::null(),
                PCWSTR::null(),
            )
        }
        .map_err(|e| BackendError(format!("modification du service {name} : {e}")))
    }

    fn feature_get(&self, name: &str) -> Result<Option<bool>, BackendError> {
        dism::feature_get(name)
    }

    fn feature_set(&mut self, name: &str, enabled: bool) -> Result<(), BackendError> {
        dism::feature_set(name, enabled)
    }

    fn uninstall_find(&self, candidates: &[String]) -> Result<Option<String>, BackendError> {
        Ok(uninstall::find_installer(candidates))
    }

    fn uninstall_run(&mut self, program: &str, args: &str) -> Result<(), BackendError> {
        uninstall::run_installer(program, args)
    }

    fn clean_measure(&self, path: &str) -> Result<u64, BackendError> {
        clean::measure_pattern(path)
    }

    fn clean_run(&mut self, path: &str) -> Result<u64, BackendError> {
        clean::clear_pattern(path)
    }

    fn restore_point(&mut self, description: &str) -> Result<(), BackendError> {
        let mut text = [0u16; 256];
        for (slot, unit) in text.iter_mut().zip(description.encode_utf16().take(255)) {
            *slot = unit;
        }
        let mut info = RESTOREPOINTINFOW {
            dwEventType: BEGIN_SYSTEM_CHANGE,
            dwRestorePtType: MODIFY_SETTINGS,
            llSequenceNumber: 0,
            szDescription: text,
        };
        let mut status = STATEMGRSTATUS {
            nStatus: WIN32_ERROR(0),
            llSequenceNumber: 0,
        };
        let started = unsafe { SRSetRestorePointW(&info, &mut status) }.as_bool();
        if !started {
            let code = { status.nStatus };
            return Err(BackendError(format!(
                "point de restauration refusé (code {}) : la protection du système est peut-être désactivée",
                code.0
            )));
        }
        info.dwEventType = END_SYSTEM_CHANGE;
        info.llSequenceNumber = { status.llSequenceNumber };
        unsafe { SRSetRestorePointW(&info, &mut status) }
            .ok()
            .map_err(win_error("fin du point de restauration"))
    }
}
