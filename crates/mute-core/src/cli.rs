use std::io::Write;
use std::path::PathBuf;

use crate::backend::Backend;
use crate::catalog::Profile;
use crate::engine::{Level, Mode, Outcome, Report};
use crate::error::CliError;
use crate::service::AppService;

// [CLI-01]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Help,
    List,
    Run(Mode),
    Revert,
}

// [CLI-02]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Profile(Profile),
    Ids(Vec<String>),
}

// [CLI-03]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub operation: Operation,
    pub selection: Selection,
    pub report: Option<PathBuf>,
    pub simulation: bool,
}

// [CLI-04]
pub const USAGE: &str = "Utilisation : black-lab-mute --cli <opération> [options]\n\
\n\
Opérations (une seule) :\n\
  --liste             affiche les réglages et leur état\n\
  --apercu            simule sans rien modifier\n\
  --appliquer         applique la sélection\n\
  --annuler           annule les changements du journal\n\
  --aide              affiche ce message\n\
\n\
Options :\n\
  --profil <p>        personnel (défaut) ou poste\n\
  --reglages <a,b>    liste d'identifiants, à la place du profil\n\
  --rapport <fichier> écrit le rapport complet au format JSON\n\
  --simulation        n'accède pas à Windows (essais)\n\
\n\
Codes de sortie : 0 réussi, 1 échec partiel, 2 erreur d'utilisation, 3 droits administrateur requis.\n";

// [CLI-05]
pub fn parse_args(args: &[String]) -> Result<Invocation, CliError> {
    let mut operation: Option<Operation> = None;
    let mut profile: Option<Profile> = None;
    let mut ids: Option<Vec<String>> = None;
    let mut report = None;
    let mut simulation = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--liste" => set_operation(&mut operation, Operation::List)?,
            "--apercu" => set_operation(&mut operation, Operation::Run(Mode::Preview))?,
            "--appliquer" => set_operation(&mut operation, Operation::Run(Mode::Apply))?,
            "--annuler" => set_operation(&mut operation, Operation::Revert)?,
            "--aide" | "-h" | "--help" => set_operation(&mut operation, Operation::Help)?,
            "--simulation" => simulation = true,
            "--profil" => {
                let value = value_of(&mut iter, arg)?;
                profile = Some(match value.as_str() {
                    "personnel" => Profile::Personal,
                    "poste" => Profile::Workstation,
                    other => return Err(CliError::UnknownProfile(other.to_string())),
                });
            }
            "--reglages" => {
                let value = value_of(&mut iter, arg)?;
                ids = Some(
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .collect(),
                );
            }
            "--rapport" => report = Some(PathBuf::from(value_of(&mut iter, arg)?)),
            other => return Err(CliError::UnknownOption(other.to_string())),
        }
    }
    let operation = operation.ok_or(CliError::NoOperation)?;
    let selection = match (profile, ids) {
        (Some(_), Some(_)) => return Err(CliError::SelectionConflict),
        (_, Some(ids)) => Selection::Ids(ids),
        (Some(profile), None) => Selection::Profile(profile),
        (None, None) => Selection::Profile(Profile::Personal),
    };
    Ok(Invocation {
        operation,
        selection,
        report,
        simulation,
    })
}

fn set_operation(slot: &mut Option<Operation>, value: Operation) -> Result<(), CliError> {
    if slot.is_some() {
        return Err(CliError::TooManyOperations);
    }
    *slot = Some(value);
    Ok(())
}

fn value_of<'a>(
    iter: &mut impl Iterator<Item = &'a String>,
    option: &str,
) -> Result<String, CliError> {
    iter.next()
        .cloned()
        .ok_or_else(|| CliError::MissingValue(option.to_string()))
}

// [CLI-06]
pub fn execute<B: Backend>(
    invocation: &Invocation,
    service: &mut AppService<B>,
    out: &mut dyn Write,
) -> i32 {
    match &invocation.operation {
        Operation::Help => emit(out, USAGE, 0),
        Operation::List => list(service, out),
        Operation::Run(mode) => {
            if *mode == Mode::Apply && !service.is_elevated() {
                return emit(out, "Droits administrateur requis pour appliquer.\n", 3);
            }
            let ids = match &invocation.selection {
                Selection::Ids(ids) => ids.clone(),
                Selection::Profile(profile) => service.default_ids(*profile),
            };
            match service.run(&ids, *mode) {
                Ok(report) => finish(&report, invocation, out),
                Err(error) => emit(out, &format!("Erreur : {error}\n"), 2),
            }
        }
        Operation::Revert => {
            if !service.is_elevated() {
                return emit(out, "Droits administrateur requis pour annuler.\n", 3);
            }
            match service.revert() {
                Ok(report) => finish(&report, invocation, out),
                Err(error) => emit(out, &format!("Erreur : {error}\n"), 2),
            }
        }
    }
}

fn emit(out: &mut dyn Write, text: &str, code: i32) -> i32 {
    let _ = out.write_all(text.as_bytes());
    code
}

fn list<B: Backend>(service: &AppService<B>, out: &mut dyn Write) -> i32 {
    let mut text = String::new();
    for status in service.statuses() {
        text.push_str(&format!(
            "{:<20} {:<12} {}\n",
            status.id,
            state_label(status.state),
            status.title
        ));
    }
    emit(out, &text, 0)
}

fn state_label(state: crate::engine::TweakState) -> &'static str {
    use crate::engine::TweakState;
    match state {
        TweakState::Applied => "appliqué",
        TweakState::Partial => "partiel",
        TweakState::NotApplied => "non appliqué",
        TweakState::OneShot => "ponctuel",
    }
}

fn finish(report: &Report, invocation: &Invocation, out: &mut dyn Write) -> i32 {
    let mut code = 0;
    let mut text = String::new();
    for item in &report.items {
        text.push_str(&format!(
            "{} : {}\n",
            item.title,
            outcome_label(item.outcome)
        ));
        for line in &item.lines {
            text.push_str(&format!("  {} {}\n", level_mark(line.level), line.text));
        }
        if item.outcome == Outcome::Failed || item.outcome == Outcome::Partial {
            code = 1;
        }
    }
    if report.freed_bytes > 0 {
        text.push_str(&format!(
            "Espace libéré : {}\n",
            crate::engine::human_size(report.freed_bytes)
        ));
    }
    if report.restart_needed {
        text.push_str("Un redémarrage est nécessaire.\n");
    }
    if let Some(path) = &invocation.report {
        let written = serde_json::to_string_pretty(report)
            .map_err(|e| e.to_string())
            .and_then(|json| std::fs::write(path, json).map_err(|e| e.to_string()));
        if let Err(reason) = written {
            text.push_str(&format!("Rapport non écrit : {reason}\n"));
            code = 2;
        }
    }
    emit(out, &text, code)
}

fn outcome_label(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Done => "fait",
        Outcome::Nothing => "rien à faire",
        Outcome::Partial => "partiel",
        Outcome::Failed => "échec",
    }
}

fn level_mark(level: Level) -> &'static str {
    match level {
        Level::Ok => "[ok]",
        Level::Skip => "[--]",
        Level::Info => "[i ]",
        Level::Error => "[!!]",
    }
}
