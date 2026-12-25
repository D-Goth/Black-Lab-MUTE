use std::collections::{HashMap, HashSet};

use crate::backend::{Backend, Context, ServiceStart};
use crate::catalog::{Hive, RegValue};
use crate::error::BackendError;

type RegKey = (Hive, String, String);

fn reg_key(hive: Hive, path: &str, name: &str) -> RegKey {
    (hive, path.to_lowercase(), name.to_lowercase())
}

// [SIM-01]
#[derive(Debug, Clone)]
pub struct SimulationBackend {
    registry: HashMap<RegKey, RegValue>,
    appx: Vec<String>,
    services: HashMap<String, ServiceStart>,
    features: HashMap<String, bool>,
    programs: HashSet<String>,
    folders: HashMap<String, u64>,
    denied: HashSet<RegKey>,
    restore_points: u32,
    context: Context,
}

impl SimulationBackend {
    // [SIM-02]
    pub fn fresh_windows11() -> Self {
        let mut sim = Self {
            registry: HashMap::new(),
            appx: Vec::new(),
            services: HashMap::new(),
            features: HashMap::new(),
            programs: HashSet::new(),
            folders: HashMap::new(),
            denied: HashSet::new(),
            restore_points: 0,
            context: Context {
                admin: true,
                domain_joined: false,
                edition: "Simulation".to_string(),
            },
        };
        sim.seed();
        sim
    }

    fn seed(&mut self) {
        let adv = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
        self.registry
            .insert(reg_key(Hive::Hkcu, adv, "TaskbarDa"), RegValue::Dword(1));
        self.registry.insert(
            reg_key(Hive::Hkcu, adv, "ShowCopilotButton"),
            RegValue::Dword(1),
        );
        self.registry.insert(
            reg_key(
                Hive::Hkcu,
                "Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager",
                "ContentDeliveryAllowed",
            ),
            RegValue::Dword(1),
        );
        self.registry.insert(
            reg_key(
                Hive::Hkcu,
                "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                "OneDrive",
            ),
            RegValue::Text(
                "\"C:\\Windows\\SysWOW64\\OneDriveSetup.exe\" /thfirstsetup".to_string(),
            ),
        );
        for name in [
            "Microsoft.549981C3F5F10",
            "Microsoft.BingNews",
            "Microsoft.BingWeather",
            "Microsoft.GamingApp",
            "Microsoft.GetHelp",
            "Microsoft.Getstarted",
            "Microsoft.MicrosoftSolitaireCollection",
            "Microsoft.People",
            "Microsoft.WindowsFeedbackHub",
            "Microsoft.WindowsMaps",
            "Microsoft.XboxGamingOverlay",
            "Microsoft.YourPhone",
            "Microsoft.ZuneMusic",
            "Microsoft.ZuneVideo",
            "Clipchamp.Clipchamp",
            "Microsoft.Copilot",
            "Microsoft.Todos",
            "Microsoft.WindowsCamera",
            "MSTeams",
            "MicrosoftWindows.Client.WebExperience",
        ] {
            self.appx.push(format!("{name}_1.0.0.0_x64__8wekyb3d8bbwe"));
        }
        for name in [
            "DiagTrack",
            "dmwappushservice",
            "XblAuthManager",
            "XblGameSave",
        ] {
            self.services
                .insert(name.to_string(), ServiceStart::Automatic);
        }
        self.features.insert("Recall".to_string(), true);
        self.programs
            .insert("%SystemRoot%\\SysWOW64\\OneDriveSetup.exe".to_string());
        self.folders.insert("%TEMP%".to_string(), 412 * 1024 * 1024);
        self.folders
            .insert("%SystemRoot%\\Temp".to_string(), 38 * 1024 * 1024);
        self.folders.insert(
            "%LocalAppData%\\Microsoft\\OneDrive".to_string(),
            96 * 1024 * 1024,
        );
    }

    // [SIM-03]
    pub fn deny_registry(&mut self, hive: Hive, path: &str, name: &str) {
        self.denied.insert(reg_key(hive, path, name));
    }

    // [SIM-04]
    pub fn set_domain_joined(&mut self, joined: bool) {
        self.context.domain_joined = joined;
    }
}

impl Backend for SimulationBackend {
    fn name(&self) -> &'static str {
        "simulation"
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
        Ok(self.registry.get(&reg_key(hive, path, name)).cloned())
    }

    fn registry_set(
        &mut self,
        hive: Hive,
        path: &str,
        name: &str,
        value: &RegValue,
    ) -> Result<(), BackendError> {
        let key = reg_key(hive, path, name);
        if self.denied.contains(&key) {
            return Err(BackendError("accès refusé".to_string()));
        }
        self.registry.insert(key, value.clone());
        Ok(())
    }

    fn registry_delete(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), BackendError> {
        let key = reg_key(hive, path, name);
        if self.denied.contains(&key) {
            return Err(BackendError("accès refusé".to_string()));
        }
        self.registry.remove(&key);
        Ok(())
    }

    fn appx_find(&self, name: &str) -> Result<Vec<String>, BackendError> {
        Ok(self
            .appx
            .iter()
            .filter(|full| {
                full.split('_')
                    .next()
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
            })
            .cloned()
            .collect())
    }

    fn appx_remove(&mut self, full_name: &str) -> Result<(), BackendError> {
        let before = self.appx.len();
        self.appx.retain(|p| p != full_name);
        if self.appx.len() == before {
            return Err(BackendError("paquet introuvable".to_string()));
        }
        Ok(())
    }

    fn service_get(&self, name: &str) -> Result<Option<ServiceStart>, BackendError> {
        Ok(self.services.get(name).copied())
    }

    fn service_set(&mut self, name: &str, start: ServiceStart) -> Result<(), BackendError> {
        match self.services.get_mut(name) {
            Some(current) => {
                *current = start;
                Ok(())
            }
            None => Err(BackendError("service introuvable".to_string())),
        }
    }

    fn feature_get(&self, name: &str) -> Result<Option<bool>, BackendError> {
        Ok(self.features.get(name).copied())
    }

    fn feature_set(&mut self, name: &str, enabled: bool) -> Result<(), BackendError> {
        match self.features.get_mut(name) {
            Some(current) => {
                *current = enabled;
                Ok(())
            }
            None => Err(BackendError("fonctionnalité introuvable".to_string())),
        }
    }

    fn uninstall_find(&self, candidates: &[String]) -> Result<Option<String>, BackendError> {
        Ok(candidates
            .iter()
            .find(|c| self.programs.contains(*c))
            .cloned())
    }

    fn uninstall_run(&mut self, program: &str, _args: &str) -> Result<(), BackendError> {
        if self.programs.remove(program) {
            Ok(())
        } else {
            Err(BackendError("programme introuvable".to_string()))
        }
    }

    fn clean_measure(&self, path: &str) -> Result<u64, BackendError> {
        Ok(self.folders.get(path).copied().unwrap_or(0))
    }

    fn clean_run(&mut self, path: &str) -> Result<u64, BackendError> {
        Ok(self.folders.get_mut(path).map(std::mem::take).unwrap_or(0))
    }

    fn restore_point(&mut self, _description: &str) -> Result<(), BackendError> {
        if self.restore_points >= 1 {
            return Err(BackendError(
                "Windows n'accepte qu'un point de restauration par 24 heures".to_string(),
            ));
        }
        self.restore_points += 1;
        Ok(())
    }
}
