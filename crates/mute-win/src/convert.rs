use mute_core::ServiceStart;

// [WIN-09]
pub fn family_name(full_name: &str) -> Option<String> {
    let parts: Vec<&str> = full_name.split('_').collect();
    if parts.len() != 5 || parts[0].is_empty() || parts[4].is_empty() {
        return None;
    }
    Some(format!("{}_{}", parts[0], parts[4]))
}

// [WIN-10]
pub fn edition_label(edition_id: &str, build: u32) -> String {
    let system = if build >= 22000 {
        "Windows 11"
    } else {
        "Windows 10"
    };
    let edition = match edition_id {
        "Core" | "CoreN" | "CoreSingleLanguage" | "CoreCountrySpecific" => "Famille",
        "Professional" | "ProfessionalN" => "Pro",
        "ProfessionalWorkstation" | "ProfessionalWorkstationN" => "Pro pour stations de travail",
        "ProfessionalEducation" | "ProfessionalEducationN" => "Pro Éducation",
        "Enterprise" | "EnterpriseN" | "EnterpriseS" => "Entreprise",
        "Education" | "EducationN" => "Éducation",
        "" => return system.to_string(),
        other => other,
    };
    format!("{system} {edition}")
}

// [WIN-11]
pub fn start_from_raw(raw: u32) -> Option<ServiceStart> {
    match raw {
        2 => Some(ServiceStart::Automatic),
        3 => Some(ServiceStart::Manual),
        4 => Some(ServiceStart::Disabled),
        _ => None,
    }
}

// [WIN-12]
pub fn start_to_raw(start: ServiceStart) -> u32 {
    match start {
        ServiceStart::Automatic => 2,
        ServiceStart::Manual => 3,
        ServiceStart::Disabled => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_from_full_name() {
        assert_eq!(
            family_name("Microsoft.BingNews_4.55.0.0_x64__8wekyb3d8bbwe").as_deref(),
            Some("Microsoft.BingNews_8wekyb3d8bbwe")
        );
        assert_eq!(
            family_name("MSTeams_23.0.0.0_neutral_~_8wekyb3d8bbwe").as_deref(),
            Some("MSTeams_8wekyb3d8bbwe")
        );
        assert_eq!(family_name("pas-un-nom-complet"), None);
    }

    #[test]
    fn edition_labels() {
        assert_eq!(edition_label("Professional", 26100), "Windows 11 Pro");
        assert_eq!(edition_label("Core", 22631), "Windows 11 Famille");
        assert_eq!(edition_label("Professional", 19045), "Windows 10 Pro");
        assert_eq!(edition_label("", 22000), "Windows 11");
        assert_eq!(edition_label("Inconnue", 22000), "Windows 11 Inconnue");
    }

    #[test]
    fn service_start_round_trip() {
        for start in [
            ServiceStart::Automatic,
            ServiceStart::Manual,
            ServiceStart::Disabled,
        ] {
            assert_eq!(start_from_raw(start_to_raw(start)), Some(start));
        }
        assert_eq!(start_from_raw(0), None);
        assert_eq!(start_from_raw(1), None);
    }
}
