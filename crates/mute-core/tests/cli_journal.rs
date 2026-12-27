use std::fs;
use std::path::PathBuf;

use mute_core::cli::{Invocation, Operation, Selection, execute, parse_args};
use mute_core::{AppService, Catalog, CliError, JournalStore, Mode, Profile, SimulationBackend};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mute-core-{name}-{}", std::process::id()));
    drop(fs::remove_dir_all(&dir));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn service() -> AppService<SimulationBackend> {
    AppService::new(
        Catalog::builtin().unwrap(),
        SimulationBackend::fresh_windows11(),
    )
}

#[test]
fn parses_operations_and_selection() {
    let inv = parse_args(&args(&[
        "--appliquer",
        "--profil",
        "poste",
        "--rapport",
        "r.json",
    ]))
    .unwrap();
    assert_eq!(inv.operation, Operation::Run(Mode::Apply));
    assert_eq!(inv.selection, Selection::Profile(Profile::Workstation));
    assert_eq!(inv.report, Some(PathBuf::from("r.json")));
    let inv = parse_args(&args(&["--apercu", "--reglages", "xbox, widgets"])).unwrap();
    assert_eq!(
        inv.selection,
        Selection::Ids(vec!["xbox".to_string(), "widgets".to_string()])
    );
    let inv = parse_args(&args(&["--liste", "--simulation"])).unwrap();
    assert!(inv.simulation);
    assert_eq!(inv.selection, Selection::Profile(Profile::Personal));
}

#[test]
fn rejects_bad_usage() {
    assert_eq!(parse_args(&args(&[])), Err(CliError::NoOperation));
    assert_eq!(
        parse_args(&args(&["--apercu", "--appliquer"])),
        Err(CliError::TooManyOperations)
    );
    assert_eq!(
        parse_args(&args(&["--apercu", "--profil", "x"])),
        Err(CliError::UnknownProfile("x".to_string()))
    );
    assert_eq!(
        parse_args(&args(&["--apercu", "--profil"])),
        Err(CliError::MissingValue("--profil".to_string()))
    );
    assert_eq!(
        parse_args(&args(&[
            "--apercu",
            "--profil",
            "poste",
            "--reglages",
            "xbox"
        ])),
        Err(CliError::SelectionConflict)
    );
    assert_eq!(
        parse_args(&args(&["--bizarre"])),
        Err(CliError::UnknownOption("--bizarre".to_string()))
    );
}

#[test]
fn execute_preview_apply_and_report_file() {
    let dir = scratch("cli");
    let report = dir.join("rapport.json");
    let mut svc = service();
    let mut out = Vec::new();
    let preview = Invocation {
        operation: Operation::Run(Mode::Preview),
        selection: Selection::Ids(vec!["widgets".to_string()]),
        report: None,
        simulation: true,
    };
    assert_eq!(execute(&preview, &mut svc, &mut out), 0);
    assert_eq!(svc.info().journal_len, 0);
    let apply = Invocation {
        operation: Operation::Run(Mode::Apply),
        report: Some(report.clone()),
        ..preview.clone()
    };
    assert_eq!(execute(&apply, &mut svc, &mut out), 0);
    assert!(svc.info().journal_len > 0);
    let json = fs::read_to_string(&report).unwrap();
    assert!(json.contains("\"mode\": \"apply\""));
    assert!(String::from_utf8(out).unwrap().contains(" : fait"));
    drop(fs::remove_dir_all(&dir));
}

#[test]
fn execute_unknown_id_is_usage_error() {
    let mut svc = service();
    let mut out = Vec::new();
    let inv = Invocation {
        operation: Operation::Run(Mode::Preview),
        selection: Selection::Ids(vec!["nope".to_string()]),
        report: None,
        simulation: true,
    };
    assert_eq!(execute(&inv, &mut svc, &mut out), 2);
}

#[test]
fn execute_list_and_help() {
    let mut svc = service();
    let mut out = Vec::new();
    let list = Invocation {
        operation: Operation::List,
        selection: Selection::Profile(Profile::Personal),
        report: None,
        simulation: true,
    };
    assert_eq!(execute(&list, &mut svc, &mut out), 0);
    assert!(String::from_utf8(out).unwrap().contains("widgets"));
}

#[test]
fn journal_survives_restart_and_reverts() {
    let dir = scratch("store");
    let store = JournalStore::new(dir.join("journal.json"));
    let ids = vec!["widgets".to_string()];
    let mut first = service().with_store(store.clone());
    first.run(&ids, Mode::Apply).unwrap();
    let written = first.info().journal_len;
    assert!(written > 0);
    assert!(store.path().exists());

    let mut second = service().with_store(store.clone());
    assert_eq!(second.info().journal_len, written);
    second.revert().unwrap();
    assert_eq!(second.info().journal_len, 0);
    assert_eq!(store.load().unwrap().len(), 0);
    drop(fs::remove_dir_all(&dir));
}

#[test]
fn corrupted_journal_is_quarantined() {
    let dir = scratch("corrupt");
    let path = dir.join("journal.json");
    fs::write(&path, "{ pas du json").unwrap();
    let svc = service().with_store(JournalStore::new(path.clone()));
    let info = svc.info();
    assert_eq!(info.journal_len, 0);
    assert!(info.notice.unwrap().contains("illisible"));
    assert!(dir.join("journal.json.corrompu").exists());
    assert!(!path.exists());
    drop(fs::remove_dir_all(&dir));
}

#[test]
fn preview_does_not_write_journal_file() {
    let dir = scratch("preview");
    let store = JournalStore::new(dir.join("journal.json"));
    let mut svc = service().with_store(store.clone());
    svc.run(&["widgets".to_string()], Mode::Preview).unwrap();
    assert!(!store.path().exists());
    drop(fs::remove_dir_all(&dir));
}
