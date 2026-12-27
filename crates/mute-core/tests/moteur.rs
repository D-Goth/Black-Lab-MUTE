use mute_core::{
    AppService, Backend, Catalog, CatalogError, EngineError, Hive, Level, Mode, Outcome, Profile,
    RegValue, ServiceStart, SimulationBackend, TweakState,
};

fn service() -> AppService<SimulationBackend> {
    AppService::new(
        Catalog::builtin().unwrap(),
        SimulationBackend::fresh_windows11(),
    )
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn state_of(svc: &AppService<SimulationBackend>, id: &str) -> TweakState {
    svc.statuses()
        .into_iter()
        .find(|t| t.id == id)
        .unwrap()
        .state
}

#[test]
fn le_catalogue_integre_est_valide() {
    let catalog = Catalog::builtin().unwrap();
    assert!(catalog.tweaks.len() >= 10);
    assert_eq!(catalog.tweaks[0].id, "restore-point");
}

#[test]
fn refuse_un_identifiant_en_double() {
    let json = r#"{"tweaks":[
        {"id":"a","title":"t","description":"d","category":"c","risk":"low","profiles":["personal"],
         "actions":[{"kind":"appx","names":["X.Y"]}]},
        {"id":"a","title":"t","description":"d","category":"c","risk":"low","profiles":["personal"],
         "actions":[{"kind":"appx","names":["X.Y"]}]}]}"#;
    assert!(matches!(
        Catalog::from_json(json),
        Err(CatalogError::DuplicateId(_))
    ));
}

#[test]
fn refuse_un_chemin_de_nettoyage_dangereux() {
    for bad in [
        "C:\\Windows",
        "%SystemRoot%",
        "%TEMP%\\..\\Users",
        "%USERPROFILE%\\",
        "Temp",
    ] {
        let json = format!(
            r#"{{"tweaks":[{{"id":"a","title":"t","description":"d","category":"c","risk":"low","profiles":["personal"],
            "actions":[{{"kind":"clean","paths":[{bad:?}]}}]}}]}}"#
        );
        assert!(
            Catalog::from_json(&json).is_err(),
            "{bad} aurait dû être refusé"
        );
    }
}

#[test]
fn refuse_un_catalogue_vide_ou_sans_action() {
    assert!(matches!(
        Catalog::from_json(r#"{"tweaks":[]}"#),
        Err(CatalogError::Empty)
    ));
    let json = r#"{"tweaks":[{"id":"a","title":"t","description":"d","category":"c","risk":"low","profiles":[],"actions":[]}]}"#;
    assert!(Catalog::from_json(json).is_err());
}

#[test]
fn l_apercu_ne_modifie_rien() {
    let mut svc = service();
    let before = svc.statuses();
    let report = svc
        .run(&ids(&["widgets", "xbox", "temp-files"]), Mode::Preview)
        .unwrap();
    assert_eq!(svc.statuses(), before);
    assert_eq!(svc.info().journal_len, 0);
    assert!(report.items.iter().all(|i| i.outcome == Outcome::Done));
    assert_eq!(report.freed_bytes, 0);
}

#[test]
fn appliquer_change_l_etat_et_remplit_le_journal() {
    let mut svc = service();
    assert_eq!(state_of(&svc, "widgets"), TweakState::NotApplied);
    let report = svc.run(&ids(&["widgets"]), Mode::Apply).unwrap();
    assert_eq!(report.items[0].outcome, Outcome::Done);
    assert_eq!(state_of(&svc, "widgets"), TweakState::Applied);
    assert!(svc.info().journal_len >= 2);
}

#[test]
fn rejouer_un_reglage_ne_fait_rien() {
    let mut svc = service();
    svc.run(&ids(&["copilot", "xbox"]), Mode::Apply).unwrap();
    let len = svc.info().journal_len;
    let again = svc.run(&ids(&["copilot", "xbox"]), Mode::Apply).unwrap();
    assert!(again.items.iter().all(|i| i.outcome == Outcome::Nothing));
    assert_eq!(svc.info().journal_len, len);
}

#[test]
fn annuler_restaure_registre_services_et_fonctionnalite() {
    let mut svc = service();
    let before = svc.statuses();
    svc.run(
        &ids(&["widgets", "xbox", "recall", "telemetry"]),
        Mode::Apply,
    )
    .unwrap();
    assert_eq!(state_of(&svc, "recall"), TweakState::Applied);
    let report = svc.revert().unwrap();
    assert_eq!(report.items[0].outcome, Outcome::Done);
    assert_eq!(svc.info().journal_len, 0);
    assert_eq!(state_of(&svc, "recall"), TweakState::NotApplied);
    assert_eq!(state_of(&svc, "telemetry"), TweakState::NotApplied);
    let after = svc.statuses();
    let widgets_before = before.iter().find(|t| t.id == "widgets").unwrap().state;
    let widgets_after = after.iter().find(|t| t.id == "widgets").unwrap().state;
    assert_ne!(widgets_before, TweakState::Applied);
    assert_ne!(widgets_after, TweakState::Applied);
}

#[test]
fn les_applications_supprimees_ne_reviennent_pas_a_l_annulation() {
    let mut svc = service();
    svc.run(&ids(&["apps-consumer"]), Mode::Apply).unwrap();
    assert_eq!(state_of(&svc, "apps-consumer"), TweakState::Applied);
    svc.revert().unwrap();
    assert_eq!(state_of(&svc, "apps-consumer"), TweakState::Applied);
}

#[test]
fn le_nettoyage_compte_l_espace_libere() {
    let mut svc = service();
    let preview = svc.run(&ids(&["temp-files"]), Mode::Preview).unwrap();
    assert!(
        preview.items[0]
            .lines
            .iter()
            .any(|l| l.level == Level::Info)
    );
    let report = svc.run(&ids(&["temp-files"]), Mode::Apply).unwrap();
    assert!(report.freed_bytes > 400 * 1024 * 1024);
    let again = svc.run(&ids(&["temp-files"]), Mode::Apply).unwrap();
    assert_eq!(again.freed_bytes, 0);
    assert_eq!(again.items[0].outcome, Outcome::Nothing);
}

#[test]
fn un_echec_partiel_est_signale_et_ne_bloque_pas_le_reste() {
    let mut backend = SimulationBackend::fresh_windows11();
    backend.deny_registry(
        Hive::Hkcu,
        "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",
        "TaskbarDa",
    );
    let mut svc = AppService::new(Catalog::builtin().unwrap(), backend);
    let report = svc.run(&ids(&["widgets"]), Mode::Apply).unwrap();
    assert_eq!(report.items[0].outcome, Outcome::Partial);
    assert!(
        report.items[0]
            .lines
            .iter()
            .any(|l| l.level == Level::Error)
    );
    assert_eq!(state_of(&svc, "widgets"), TweakState::Partial);
}

#[test]
fn un_seul_point_de_restauration_par_periode() {
    let mut svc = service();
    let first = svc.run(&ids(&["restore-point"]), Mode::Apply).unwrap();
    assert_eq!(first.items[0].outcome, Outcome::Done);
    let second = svc.run(&ids(&["restore-point"]), Mode::Apply).unwrap();
    assert_eq!(second.items[0].outcome, Outcome::Failed);
}

#[test]
fn onedrive_ne_touche_pas_au_dossier_utilisateur() {
    let catalog = Catalog::builtin().unwrap();
    let tweak = catalog.get("onedrive").unwrap();
    let text = serde_json::to_string(tweak).unwrap().to_lowercase();
    assert!(!text.contains("userprofile"));
}

#[test]
fn le_redemarrage_n_est_demande_que_si_necessaire() {
    let mut svc = service();
    let a = svc.run(&ids(&["widgets"]), Mode::Apply).unwrap();
    assert!(!a.restart_needed);
    let b = svc.run(&ids(&["recall"]), Mode::Apply).unwrap();
    assert!(b.restart_needed);
}

#[test]
fn selection_vide_ou_inconnue_refusee() {
    let mut svc = service();
    assert!(matches!(
        svc.run(&[], Mode::Apply),
        Err(EngineError::EmptySelection)
    ));
    assert!(matches!(
        svc.run(&ids(&["inexistant"]), Mode::Apply),
        Err(EngineError::UnknownTweak(_))
    ));
}

#[test]
fn les_profils_preselectionnent_des_reglages_differents() {
    let svc = service();
    let personal = svc.default_ids(Profile::Personal);
    let work = svc.default_ids(Profile::Workstation);
    assert!(personal.len() > work.len());
    assert!(personal.contains(&"onedrive".to_string()));
    assert!(!work.contains(&"onedrive".to_string()));
    assert!(!work.contains(&"apps-productivity".to_string()));
    assert!(work.contains(&"restore-point".to_string()));
}

#[test]
fn le_backend_de_simulation_respecte_le_contrat() {
    let mut sim = SimulationBackend::fresh_windows11();
    assert_eq!(
        sim.service_get("DiagTrack").unwrap(),
        Some(ServiceStart::Automatic)
    );
    assert_eq!(sim.service_get("Inconnu").unwrap(), None);
    assert!(sim.service_set("Inconnu", ServiceStart::Disabled).is_err());
    sim.registry_set(Hive::Hkcu, "A\\B", "C", &RegValue::Dword(3))
        .unwrap();
    assert_eq!(
        sim.registry_get(Hive::Hkcu, "a\\b", "c").unwrap(),
        Some(RegValue::Dword(3))
    );
    assert_eq!(sim.appx_find("Microsoft.BingNews").unwrap().len(), 1);
    assert!(sim.appx_find("Microsoft.Bing").unwrap().is_empty());
}

#[test]
fn la_reversibilite_ignore_les_actions_neutres() {
    use mute_core::Reversibility;
    let catalog = Catalog::builtin().unwrap();
    assert_eq!(
        catalog.get("restore-point").unwrap().reversibility(),
        Reversibility::Neutral
    );
    assert_eq!(
        catalog.get("temp-files").unwrap().reversibility(),
        Reversibility::Neutral
    );
    assert_eq!(
        catalog.get("ads").unwrap().reversibility(),
        Reversibility::Full
    );
    assert_eq!(
        catalog.get("xbox").unwrap().reversibility(),
        Reversibility::Partial
    );
    assert_eq!(
        catalog.get("apps-consumer").unwrap().reversibility(),
        Reversibility::None
    );
}
