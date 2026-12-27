# Nomenclature de Black-Lab M.U.T.E.

Le code ne contient pas de commentaires explicatifs : chaque élément important porte un code de référence
(`// [MIX-12]` en Rust et en JavaScript, `/* [STY-03] */` en CSS, `<!-- [HTM-02] -->` en HTML).
Ce document associe chaque code à sa définition et à un extrait du code d'origine.

Fichier généré par `python3 scripts/nomenclature.py` à partir de `docs/nomenclature.toml` :
ne pas le modifier à la main.

## Règles

- Un code par unité : type, fonction, méthode métier, commande, module, section de style ou zone de page.
- Les accesseurs simples et les implémentations de traits standards (Display, Error, From, Default, Drop)
  relèvent du code de leur type.
- Un nouveau code prend le numéro suivant de son préfixe ; un code n'est jamais réattribué.
  Un élément supprimé garde sa définition dans `nomenclature.toml` avec `retire = true`.
- Les tests ne sont pas codés.
- `python3 scripts/nomenclature.py --check` vérifie que chaque code est défini, que chaque définition
  est utilisée, qu'aucun commentaire libre n'est présent et que ce document est à jour.

## Préfixes

| Préfixe | Périmètre | Codes |
|---|---|---|
| [`CAT`](#cat) | Catalogue de réglages (mute-core) | 11 |
| [`ERR`](#err) | Erreurs (mute-core) | 5 |
| [`BKD`](#bkd) | Accès au système : contrat du backend (mute-core) | 4 |
| [`ENG`](#eng) | Moteur : aperçu, application, état, annulation (mute-core) | 14 |
| [`SIM`](#sim) | Backend de simulation (mute-core) | 4 |
| [`SVC`](#svc) | Service applicatif (mute-core) | 2 |
| [`APP`](#app) | Démarrage de l’application et commandes Tauri | 11 |
| [`HTM`](#htm) | Interface : structure de la page | 1 |
| [`UI`](#ui) | Interface : module JavaScript | 9 |
| [`STO`](#sto) | Journal d’annulation sur disque (mute-core) | 1 |
| [`CLI`](#cli) | Mode silencieux en ligne de commande (mute-core) | 6 |
| [`WIN`](#win) | Accès natif à Windows (mute-win) | 34 |
| [`STY`](#sty) | Interface : feuille de style | 8 |

## CAT

Catalogue de réglages (mute-core)

### [CAT-01] Ruche du registre

Ruche du registre ciblée : HKCU (utilisateur) ou HKLM (machine).

`crates/mute-core/src/catalog.rs` ligne 7

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hive {
    Hkcu,
    Hklm,
}
```

### [CAT-02] Valeur de registre

Valeur de registre : entier 32 bits ou texte.

`crates/mute-core/src/catalog.rs` ligne 24

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RegValue {
    Dword(u32),
    Text(String),
}
```

### [CAT-03] Profil

Profil d’usage qui présélectionne des réglages : poste personnel ou poste de travail.

`crates/mute-core/src/catalog.rs` ligne 41

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    Personal,
    Workstation,
}
```

### [CAT-04] Niveau de risque

Niveau de risque affiché pour un réglage : faible, moyen ou élevé.

`crates/mute-core/src/catalog.rs` ligne 49

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    Low,
    Medium,
    High,
}
```

### [CAT-05] Action

Opération élémentaire d’un réglage : registre, suppression de valeur, applications, services, fonctionnalité, désinstallation, nettoyage, point de restauration.

`crates/mute-core/src/catalog.rs` ligne 58

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Registry {
        hive: Hive,
        path: String,
        values: BTreeMap<String, RegValue>,
    },
    RegistryDelete {
        hive: Hive,
        path: String,
        names: Vec<String>,
…
```

### [CAT-06] Réversibilité

Réversibilité d’un réglage : totale, partielle, nulle ou sans objet.

`crates/mute-core/src/catalog.rs` ligne 93

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Reversibility {
    Full,
    Partial,
    None,
    Neutral,
}
```

### [CAT-07] Réglage

Réglage du catalogue : identifiant, titre, description, catégorie, risque, profils présélectionnés et actions.

`crates/mute-core/src/catalog.rs` ligne 103

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tweak {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub risk: Risk,
    #[serde(default)]
    pub restart: bool,
    pub profiles: Vec<Profile>,
    pub actions: Vec<Action>,
}
```

### [CAT-08] Catalogue

Catalogue de réglages chargé depuis un fichier JSON puis validé.

`crates/mute-core/src/catalog.rs` ligne 150

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub tweaks: Vec<Tweak>,
}
```

### [CAT-09] Validation du catalogue

Valide le catalogue : non vide, identifiants uniques, chaque réglage et chaque action valides.

`crates/mute-core/src/catalog.rs` ligne 171

```rust
pub fn validate(&self) -> Result<(), CatalogError> {
    if self.tweaks.is_empty() {
        return Err(CatalogError::Empty);
    }
    let mut seen = HashSet::new();
    for tweak in &self.tweaks {
        if !seen.insert(tweak.id.as_str()) {
            return Err(CatalogError::DuplicateId(tweak.id.clone()));
        }
        validate_tweak(tweak)?;
    }
    Ok(())
…
```

### [CAT-10] Validation d’un identifiant

Valide un identifiant de réglage : minuscules, chiffres et tirets, 1 à 48 caractères.

`crates/mute-core/src/catalog.rs` ligne 194

```rust
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
```

### [CAT-11] Chemin de nettoyage autorisé

Autorise uniquement les chemins commençant par une variable d’environnement, sans « .. » ni segment vide ; %TEMP% et %TMP% seuls sont admis sans sous-dossier.

`crates/mute-core/src/catalog.rs` ligne 244

```rust
pub fn is_safe_clean_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('%') else {
        return false;
    };
    let Some((var, tail)) = rest.split_once('%') else {
        return false;
    };
    let var_ok = !var.is_empty() && var.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !var_ok {
        return false;
    }
    if tail.is_empty() {
…
```


## ERR

Erreurs (mute-core)

### [ERR-01] Erreurs de catalogue

Erreurs de lecture et de validation du catalogue.

`crates/mute-core/src/error.rs` ligne 3

```rust
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("catalogue illisible : {0}")]
    Json(#[from] serde_json::Error),
    #[error("réglage « {id} » : {reason}")]
    Invalid { id: String, reason: String },
    #[error("identifiant en double : {0}")]
    DuplicateId(String),
    #[error("catalogue vide")]
    Empty,
}
```

### [ERR-02] Erreur du backend

Erreur remontée par l’accès au système (registre, services, applications…).

`crates/mute-core/src/error.rs` ligne 16

```rust
#[derive(Debug, Error)]
#[error("{0}")]
pub struct BackendError(pub String);
```

### [ERR-03] Erreurs du moteur

Erreurs du moteur : réglage inconnu ou sélection vide.

`crates/mute-core/src/error.rs` ligne 21

```rust
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("réglage inconnu : {0}")]
    UnknownTweak(String),
    #[error("aucun réglage sélectionné")]
    EmptySelection,
    #[error("{0}")]
    Journal(#[from] StoreError),
}
```

### [ERR-04] Erreurs du journal

Erreurs de lecture ou d’écriture du journal d’annulation sur disque : accès impossible ou contenu illisible.

`crates/mute-core/src/error.rs` ligne 32

```rust
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("journal « {path} » inaccessible : {reason}")]
    Io { path: String, reason: String },
    #[error("journal « {path} » illisible : {reason}")]
    Format { path: String, reason: String },
}
```

### [ERR-05] Erreurs de la ligne de commande

Erreurs d’utilisation du mode silencieux : option inconnue, valeur manquante, profil inconnu, opération absente ou en double, sélection ambiguë.

`crates/mute-core/src/error.rs` ligne 41

```rust
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CliError {
    #[error("option inconnue : {0}")]
    UnknownOption(String),
    #[error("valeur manquante pour {0}")]
    MissingValue(String),
    #[error("profil inconnu : {0} (personnel ou poste)")]
    UnknownProfile(String),
    #[error("indiquer une opération : --liste, --apercu, --appliquer ou --annuler")]
    NoOperation,
    #[error("une seule opération à la fois")]
    TooManyOperations,
…
```


## BKD

Accès au système : contrat du backend (mute-core)

### [BKD-01] Démarrage d’un service

Mode de démarrage d’un service : automatique, manuel ou désactivé.

`crates/mute-core/src/backend.rs` ligne 6

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStart {
    Automatic,
    Manual,
    Disabled,
}
```

### [BKD-02] Contexte du poste

Contexte du poste : droits administrateur, jonction à un domaine, édition de Windows.

`crates/mute-core/src/backend.rs` ligne 15

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub admin: bool,
    pub domain_joined: bool,
    pub edition: String,
}
```

### [BKD-03] Contrat du backend

Contrat entre le moteur et le système : lecture et écriture du registre, applications, services, fonctionnalités, désinstallation, nettoyage, point de restauration.

`crates/mute-core/src/backend.rs` ligne 24

```rust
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
…
```

### [BKD-04] Backend dynamique

Implémentation du contrat de backend pour un backend boxé, ce qui permet de choisir au démarrage entre l’accès réel à Windows et la simulation.

`crates/mute-core/src/backend.rs` ligne 55

```rust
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
…
```


## ENG

Moteur : aperçu, application, état, annulation (mute-core)

### [ENG-01] Mode d’exécution

Mode d’exécution : aperçu (aucune écriture) ou application.

`crates/mute-core/src/engine.rs` ligne 7

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Preview,
    Apply,
}
```

### [ENG-02] Niveau d’une ligne

Niveau d’une ligne de journal : réussi, ignoré, information ou erreur.

`crates/mute-core/src/engine.rs` ligne 15

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Skip,
    Info,
    Error,
}
```

### [ENG-03] Ligne de journal

Ligne de journal : niveau et texte.

`crates/mute-core/src/engine.rs` ligne 25

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub level: Level,
    pub text: String,
}
```

### [ENG-04] Résultat d’un réglage

Résultat d’un réglage : terminé, rien à faire, partiel ou échec.

`crates/mute-core/src/engine.rs` ligne 32

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Done,
    Nothing,
    Partial,
    Failed,
}
```

### [ENG-05] Rapport d’un réglage

Rapport d’un réglage : identifiant, titre, résultat et lignes.

`crates/mute-core/src/engine.rs` ligne 42

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemReport {
    pub id: String,
    pub title: String,
    pub outcome: Outcome,
    pub lines: Vec<Line>,
}
```

### [ENG-06] Rapport d’exécution

Rapport d’une exécution : mode, réglages traités, espace libéré, redémarrage nécessaire.

`crates/mute-core/src/engine.rs` ligne 52

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub mode: Mode,
    pub items: Vec<ItemReport>,
    pub freed_bytes: u64,
    pub restart_needed: bool,
}
```

### [ENG-07] Entrée du journal d’annulation

Entrée du journal d’annulation : ancienne valeur de registre, ancien démarrage d’un service ou ancien état d’une fonctionnalité.

`crates/mute-core/src/engine.rs` ligne 62

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JournalEntry {
    Registry {
        hive: Hive,
        path: String,
        name: String,
        previous: Option<RegValue>,
    },
    Service {
        name: String,
        previous: ServiceStart,
…
```

### [ENG-08] Journal d’annulation

Journal des changements appliqués, rejoué à l’envers pour les annuler.

`crates/mute-core/src/engine.rs` ligne 82

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub entries: Vec<JournalEntry>,
}
```

### [ENG-09] État d’un réglage

État d’un réglage sur le poste : appliqué, partiel, à appliquer ou action ponctuelle.

`crates/mute-core/src/engine.rs` ligne 98

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TweakState {
    Applied,
    Partial,
    NotApplied,
    OneShot,
}
```

### [ENG-10] Statut d’un réglage

Statut d’un réglage envoyé à l’interface : description, risque, profils, réversibilité et état.

`crates/mute-core/src/engine.rs` ligne 108

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakStatus {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub risk: Risk,
    pub restart: bool,
    pub profiles: Vec<Profile>,
    pub reversibility: Reversibility,
    pub state: TweakState,
…
```

### [ENG-11] Taille lisible

Formate un nombre d’octets en o, Ko, Mo ou Go avec une virgule décimale.

`crates/mute-core/src/engine.rs` ligne 123

```rust
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["o", "Ko", "Mo", "Go"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} o")
    } else {
        format!("{value:.1} {}", UNITS[unit]).replace('.', ",")
…
```

### [ENG-12] Inspection de l’état

Lit l’état actuel du poste pour chaque réglage du catalogue, sans rien modifier.

`crates/mute-core/src/engine.rs` ligne 143

```rust
pub fn inspect(catalog: &Catalog, backend: &dyn Backend) -> Vec<TweakStatus> {
    catalog
        .tweaks
        .iter()
        .map(|tweak| TweakStatus {
            id: tweak.id.clone(),
            title: tweak.title.clone(),
            description: tweak.description.clone(),
            category: tweak.category.clone(),
            risk: tweak.risk,
            restart: tweak.restart,
            profiles: tweak.profiles.clone(),
…
```

### [ENG-13] Exécution d’une sélection

Exécute les réglages choisis dans l’ordre du catalogue, en aperçu ou en application, en alimentant le journal d’annulation.

`crates/mute-core/src/engine.rs` ligne 272

```rust
pub fn run_selected(
    catalog: &Catalog,
    ids: &[String],
    mode: Mode,
    backend: &mut dyn Backend,
    journal: &mut Journal,
) -> Result<Report, EngineError> {
    if ids.is_empty() {
        return Err(EngineError::EmptySelection);
    }
    for id in ids {
        if catalog.get(id).is_none() {
…
```

### [ENG-14] Annulation

Rejoue le journal à l’envers pour restaurer registre, services et fonctionnalités ; les entrées en échec restent dans le journal.

`crates/mute-core/src/engine.rs` ligne 580

```rust
pub fn revert(backend: &mut dyn Backend, journal: &mut Journal) -> Report {
    let mut tally = Tally::new();
    let entries = std::mem::take(&mut journal.entries);
    let mut remaining = Vec::new();
    for entry in entries.into_iter().rev() {
        match revert_entry(&entry, backend) {
            Ok(text) => tally.push(Level::Ok, text),
            Err(text) => {
                tally.push(Level::Error, text);
                remaining.push(entry);
            }
        }
…
```


## SIM

Backend de simulation (mute-core)

### [SIM-01] Backend de simulation

Backend en mémoire qui imite un Windows 11 neuf : registre, applications, services, fonctionnalités, dossiers.

`crates/mute-core/src/simulation.rs` ligne 13

```rust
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
```

### [SIM-02] Windows 11 neuf simulé

Crée l’état de départ d’un Windows 11 fraîchement installé.

`crates/mute-core/src/simulation.rs` ligne 28

```rust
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
…
```

### [SIM-03] Refus d’accès simulé

Simule un accès refusé sur une valeur de registre, pour tester les échecs partiels.

`crates/mute-core/src/simulation.rs` ligne 120

```rust
pub fn deny_registry(&mut self, hive: Hive, path: &str, name: &str) {
    self.denied.insert(reg_key(hive, path, name));
}
```

### [SIM-04] Domaine simulé

Simule un poste joint à un domaine.

`crates/mute-core/src/simulation.rs` ligne 125

```rust
pub fn set_domain_joined(&mut self, joined: bool) {
    self.context.domain_joined = joined;
}
```


## SVC

Service applicatif (mute-core)

### [SVC-01] Informations de l’application

Nom, version, backend, contexte du poste et taille du journal d’annulation.

`crates/mute-core/src/service.rs` ligne 9

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub backend: String,
    pub context: Context,
    pub journal_len: usize,
    pub notice: Option<String>,
}
```

### [SVC-02] Service applicatif

Assemble catalogue, backend et journal ; expose état, exécution et annulation.

`crates/mute-core/src/service.rs` ligne 21

```rust
pub struct AppService<B: Backend> {
    catalog: Catalog,
    backend: B,
    journal: Journal,
    store: Option<JournalStore>,
    notice: Option<String>,
}
```


## APP

Démarrage de l’application et commandes Tauri

### [APP-01] Démarrage

Point d’entrée : construit l’état et enregistre les commandes Tauri.

`src-tauri/src/main.rs` ligne 9

```rust
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--cli") {
        let rest: Vec<String> = args.into_iter().filter(|arg| arg != "--cli").collect();
        std::process::exit(cli::run(&rest));
    }
    let simulation = args.iter().any(|arg| arg == "--simulation")
        || std::env::var_os("MUTE_SIMULATION").is_some();
    let state = AppState::new(simulation)?;
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
…
```

### [APP-02] État de l’application

État partagé : le service applicatif derrière un verrou.

`src-tauri/src/commands.rs` ligne 13

```rust
pub struct AppState {
    service: Arc<Mutex<Service>>,
}
```

### [APP-03] Erreurs de commande

Erreurs renvoyées à l’interface : moteur ou verrou indisponible.

`src-tauri/src/commands.rs` ligne 36

```rust
#[derive(Debug, Error)]
pub enum CmdError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("état interne indisponible")]
    Lock,
    #[error("tâche interrompue")]
    Task,
}
```

### [APP-04] Sélections par défaut

Identifiants présélectionnés pour chaque profil.

`src-tauri/src/commands.rs` ligne 53

```rust
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Defaults {
    personal: Vec<String>,
    workstation: Vec<String>,
}
```

### [APP-05] État envoyé à l’interface

Informations, statut des réglages et sélections par défaut.

`src-tauri/src/commands.rs` ligne 61

```rust
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateDto {
    info: AppInfo,
    tweaks: Vec<TweakStatus>,
    defaults: Defaults,
}
```

### [APP-06] Résultat d’une exécution

Rapport d’exécution et état rafraîchi.

`src-tauri/src/commands.rs` ligne 70

```rust
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunDto {
    report: Report,
    state: StateDto,
}
```

### [APP-07] Commande get_state

Renvoie l’état courant des réglages.

`src-tauri/src/commands.rs` ligne 89

```rust
#[tauri::command]
pub async fn get_state(state: State<'_, AppState>) -> Result<StateDto, CmdError> {
    let service = state.handle();
    tauri::async_runtime::spawn_blocking(move || {
        let guard = service.lock().map_err(|_| CmdError::Lock)?;
        Ok(state_of(&guard))
    })
    .await
    .map_err(|_| CmdError::Task)?
}
```

### [APP-08] Commande run_tweaks

Prévisualise ou applique les réglages choisis.

`src-tauri/src/commands.rs` ligne 101

```rust
#[tauri::command]
pub async fn run_tweaks(
    state: State<'_, AppState>,
    ids: Vec<String>,
    mode: Mode,
) -> Result<RunDto, CmdError> {
    let service = state.handle();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = service.lock().map_err(|_| CmdError::Lock)?;
        let report = guard.run(&ids, mode)?;
        Ok(RunDto {
            report,
…
```

### [APP-09] Commande revert_changes

Annule les changements du journal.

`src-tauri/src/commands.rs` ligne 121

```rust
#[tauri::command]
pub async fn revert_changes(state: State<'_, AppState>) -> Result<RunDto, CmdError> {
    let service = state.handle();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = service.lock().map_err(|_| CmdError::Lock)?;
        let report = guard.revert()?;
        Ok(RunDto {
            report,
            state: state_of(&guard),
        })
    })
    .await
…
```

### [APP-10] Sortie console

Choix de la sortie du mode silencieux : console du processus parent si elle existe, sinon sortie standard.

`src-tauri/src/cli.rs` ligne 6

```rust
fn output() -> Box<dyn Write> {
    #[cfg(windows)]
    if let Some(console) = mute_win::console::attach_parent() {
        return Box::new(console);
    }
    Box::new(std::io::stdout())
}
```

### [APP-11] Mode silencieux

Point d’entrée du mode silencieux : analyse, création du service avec le backend choisi et du journal persistant, exécution.

`src-tauri/src/cli.rs` ligne 15

```rust
pub fn run(args: &[String]) -> i32 {
    let mut out = output();
    let invocation = match parse_args(args) {
        Ok(invocation) => invocation,
        Err(error) => {
            drop(write!(out, "{error}\n\n{USAGE}"));
            return 2;
        }
    };
    let catalog = match Catalog::builtin() {
        Ok(catalog) => catalog,
        Err(error) => {
…
```


## HTM

Interface : structure de la page

### [HTM-01] Structure de la page

En-tête, options, bandeau d’information, liste des réglages, panneau de sélection et journal, boîte de confirmation.

`ui/index.html` ligne 11

```html
<main class="app">
  <header class="bar glass">
    <h1>Black-Lab <span>M.U.T.E.</span></h1>
    <div class="controls">
      <select id="profile" class="pill" aria-label="Profil">
        <option value="personal">Poste personnel</option>
```


## UI

Interface : module JavaScript

### [UI-01] Références et état

Appel des commandes, références DOM, libellés et état de la vue.

`ui/app.js` ligne 3

```js
const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);
```

### [UI-02] Préférences locales

Lecture et écriture des préférences (verre fumé, profil) dans le stockage local.

`ui/app.js` ligne 40

```js
const prefs = {
  get(name, fallback) {
    try {
      const value = window.localStorage.getItem(`mute.${name}`);
      return value === null ? fallback : value;
    } catch (_) {
      return fallback;
    }
  },
  set(name, value) {
    try {
      window.localStorage.setItem(`mute.${name}`, String(value));
…
```

### [UI-03] Liste des réglages

Construit les lignes de réglages groupées par catégorie.

`ui/app.js` ligne 66

```js
function buildRow(tweak) {
  const row = element('label', `row ${tweak.state}`);
  const box = document.createElement('input');
  box.type = 'checkbox';
  box.checked = view.selected.has(tweak.id);
  box.addEventListener('change', () => {
    if (box.checked) view.selected.add(tweak.id);
    else view.selected.delete(tweak.id);
    renderSummary();
  });
  const body = element('div', 'row-body');
  const head = element('div', 'row-head');
…
```

### [UI-04] Sélection et résumé

Calcule la sélection, le résumé et l’état des boutons ; applique le profil.

`ui/app.js` ligne 107

```js
function selectedTweaks() {
  return view.data.tweaks.filter((t) => view.selected.has(t.id));
}
```

### [UI-05] Bandeau d’information

Affiche le mode simulation, l’absence de droits administrateur et la jonction à un domaine.

`ui/app.js` ligne 134

```js
function renderBanner() {
  const { info } = view.data;
  const notes = [];
  if (info.backend === 'simulation') {
    notes.push('Mode simulation : aucun réglage de ce système n’est modifié. L’accès réel à Windows arrive au prochain jalon.');
  }
  if (!info.context.admin) notes.push('Les droits administrateur sont nécessaires pour appliquer ces réglages.');
  if (info.context.domainJoined) {
    notes.push('Ce poste est joint à un domaine : les stratégies de groupe peuvent annuler ces réglages. Voyez avec votre service informatique.');
  }
  els.banner.replaceChildren(...notes.map((text) => element('p', '', text)));
  els.banner.hidden = notes.length === 0;
…
```

### [UI-06] Journal d’exécution

Affiche le rapport d’aperçu ou d’application dans le journal.

`ui/app.js` ligne 149

```js
function renderReport(report) {
  const showSkipped = els.optSkipped.checked;
  const fragment = document.createDocumentFragment();
  const prefix = report.mode === 'preview' ? 'Aperçu' : 'Résultat';
  for (const item of report.items) {
    fragment.append(element('p', 'log-item', `${prefix} — ${item.title} : ${(report.mode === 'preview' ? LABELS.preview : LABELS.outcome)[item.outcome]}`));
    for (const line of item.lines) {
      if (line.level === 'skip' && !showSkipped) continue;
      fragment.append(element('p', `log-line ${line.level}`, line.text));
    }
  }
  if (report.freedBytes > 0) {
…
```

### [UI-07] Exécution et confirmation

Lance une commande, rafraîchit la vue, ouvre la confirmation avant application.

`ui/app.js` ligne 186

```js
async function execute(command, args) {
  view.busy = true;
  renderSummary();
  try {
    const result = await invoke(command, args);
    view.data = result.state;
    view.selected = new Set([...view.selected].filter((id) => view.data.tweaks.some((t) => t.id === id && t.state !== 'applied')));
    renderBanner();
    renderList();
    renderReport(result.report);
  } catch (error) {
    showError(error);
…
```

### [UI-08] Contrôles

Verre fumé, options, profil, boutons et boîte de confirmation.

`ui/app.js` ligne 230

```js
function setGlass(enabled) {
  document.body.classList.toggle('no-glass', !enabled);
  prefs.set('glass', enabled);
}
```

### [UI-09] Démarrage de l’interface

Charge les préférences et l’état puis affiche la liste.

`ui/app.js` ligne 254

```js
async function start() {
  els.optGlass.checked = prefs.get('glass', 'true') === 'true';
  setGlass(els.optGlass.checked);
  els.profile.value = prefs.get('profile', 'personal');
  bindControls();
  try {
    view.data = await invoke('get_state');
  } catch (error) {
    showError(error);
    return;
  }
  renderBanner();
…
```


## STO

Journal d’annulation sur disque (mute-core)

### [STO-01] Magasin du journal

Fichier JSON du journal d’annulation : chargement (avec mise en quarantaine d’un fichier corrompu sous le nom journal.json.corrompu) et enregistrement atomique par fichier temporaire puis renommage.

`crates/mute-core/src/store.rs` ligne 8

```rust
#[derive(Debug, Clone)]
pub struct JournalStore {
    path: PathBuf,
}
```


## CLI

Mode silencieux en ligne de commande (mute-core)

### [CLI-01] Opération

Opération demandée en ligne de commande : aide, liste, aperçu, application ou annulation.

`crates/mute-core/src/cli.rs` ligne 10

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Help,
    List,
    Run(Mode),
    Revert,
}
```

### [CLI-02] Sélection

Réglages visés en ligne de commande : un profil ou une liste d’identifiants.

`crates/mute-core/src/cli.rs` ligne 19

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Profile(Profile),
    Ids(Vec<String>),
}
```

### [CLI-03] Invocation

Demande complète analysée : opération, sélection, fichier de rapport éventuel et mode simulation.

`crates/mute-core/src/cli.rs` ligne 26

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub operation: Operation,
    pub selection: Selection,
    pub report: Option<PathBuf>,
    pub simulation: bool,
}
```

### [CLI-04] Aide

Texte d’aide du mode silencieux, avec les opérations, les options et les codes de sortie.

`crates/mute-core/src/cli.rs` ligne 35

```rust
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
…
```

### [CLI-05] Analyse des arguments

Analyse des arguments du mode silencieux en une invocation, ou en erreur d’utilisation.

`crates/mute-core/src/cli.rs` ligne 53

```rust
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
…
```

### [CLI-06] Exécution

Exécute une invocation sur le service applicatif, écrit le compte rendu et le rapport JSON, et renvoie le code de sortie : 0 réussi, 1 échec partiel, 2 erreur d’utilisation, 3 droits administrateur requis.

`crates/mute-core/src/cli.rs` ligne 124

```rust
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
…
```


## WIN

Accès natif à Windows (mute-win)

### [WIN-01] Expansion des variables

Remplace les variables d’environnement %NOM% d’un chemin ; renvoie rien si une variable est inconnue ou mal formée.

`crates/mute-win/src/paths.rs` ligne 3

```rust
pub fn expand_with(input: &str, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find('%')?;
        let name = &after[..end];
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '(' | ')'));
…
```

### [WIN-02] Expansion système

Expansion des variables d’environnement avec l’environnement du processus.

`crates/mute-win/src/paths.rs` ligne 26

```rust
pub fn expand(input: &str) -> Option<String> {
    expand_with(input, |name| std::env::var(name).ok())
}
```

### [WIN-03] Dossier de données

Dossier de données de l’application : %LOCALAPPDATA%\Black-Lab\MUTE sous Windows, ~/.local/share/black-lab/mute ailleurs. Il contient le journal d’annulation.

`crates/mute-win/src/paths.rs` ligne 31

```rust
#[cfg(windows)]
pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Black-Lab").join("MUTE"))
}
```

### [WIN-04] Garde-fou de racine

Refuse tout nettoyage dont le dossier est trop proche de la racine du disque (moins de trois composants), en plus de la validation du catalogue.

`crates/mute-win/src/clean.rs` ligne 14

```rust
pub fn check_root(root: PathBuf) -> Result<PathBuf, BackendError> {
    if root.components().count() < 3 {
        return Err(BackendError(format!(
            "dossier trop proche de la racine, nettoyage refusé : {}",
            root.display()
        )));
    }
    Ok(root)
}
```

### [WIN-05] Taille d’une arborescence

Taille cumulée des fichiers d’une arborescence, sans suivre les liens symboliques ni les jonctions.

`crates/mute-win/src/clean.rs` ligne 25

```rust
pub fn tree_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(meta) = fs::symlink_metadata(&current) else {
            continue;
        };
        if meta.is_dir() && !meta.file_type().is_symlink() {
            if let Ok(entries) = fs::read_dir(&current) {
                stack.extend(entries.flatten().map(|entry| entry.path()));
            }
        } else if meta.is_file() {
…
```

### [WIN-06] Vidage d’un dossier

Supprime le contenu d’un dossier sans toucher au dossier lui-même ni suivre les liens ; les fichiers verrouillés sont ignorés et seule la taille réellement libérée est comptée.

`crates/mute-win/src/clean.rs` ligne 44

```rust
pub fn clear(root: &Path) -> Result<u64, BackendError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => {
            return Err(BackendError(format!(
                "lecture de {} impossible : {e}",
                root.display()
            )));
        }
    };
    let mut freed = 0u64;
…
```

### [WIN-07] Mesure d’un nettoyage

Mesure l’espace récupérable pour un chemin du catalogue après expansion des variables.

`crates/mute-win/src/clean.rs` ligne 80

```rust
pub fn measure_pattern(pattern: &str) -> Result<u64, BackendError> {
    Ok(tree_size(&resolve(pattern)?))
}
```

### [WIN-08] Nettoyage d’un chemin

Vide le dossier désigné par un chemin du catalogue après expansion et garde-fou.

`crates/mute-win/src/clean.rs` ligne 85

```rust
pub fn clear_pattern(pattern: &str) -> Result<u64, BackendError> {
    clear(&resolve(pattern)?)
}
```

### [WIN-09] Nom de famille d’un paquet

Déduit le nom de famille d’une application (nom_éditeur) de son nom complet, utilisé pour retirer l’application des futurs comptes.

`crates/mute-win/src/convert.rs` ligne 3

```rust
pub fn family_name(full_name: &str) -> Option<String> {
    let parts: Vec<&str> = full_name.split('_').collect();
    if parts.len() != 5 || parts[0].is_empty() || parts[4].is_empty() {
        return None;
    }
    Some(format!("{}_{}", parts[0], parts[4]))
}
```

### [WIN-10] Libellé d’édition

Compose le libellé de l’édition (Windows 11 Pro, Famille…) à partir de EditionID et du numéro de build ; la build 22000 et au-delà est Windows 11.

`crates/mute-win/src/convert.rs` ligne 12

```rust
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
…
```

### [WIN-11] Démarrage de service lu

Convertit la valeur brute de démarrage d’un service (2, 3, 4) en mode automatique, manuel ou désactivé.

`crates/mute-win/src/convert.rs` ligne 32

```rust
pub fn start_from_raw(raw: u32) -> Option<ServiceStart> {
    match raw {
        2 => Some(ServiceStart::Automatic),
        3 => Some(ServiceStart::Manual),
        4 => Some(ServiceStart::Disabled),
        _ => None,
    }
}
```

### [WIN-12] Démarrage de service écrit

Convertit un mode de démarrage en valeur brute pour le gestionnaire de services.

`crates/mute-win/src/convert.rs` ligne 42

```rust
pub fn start_to_raw(start: ServiceStart) -> u32 {
    match start {
        ServiceStart::Automatic => 2,
        ServiceStart::Manual => 3,
        ServiceStart::Disabled => 4,
    }
}
```

### [WIN-13] Résultat de processus

Code de sortie et texte d’un programme externe lancé par l’application.

`crates/mute-win/src/process.rs` ligne 5

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub code: i32,
    pub output: String,
}
```

### [WIN-14] Lancement sans fenêtre

Lance un programme externe (dism.exe, désinstalleur) sans fenêtre, sans shell ni interpréteur de scripts, avec des arguments séparés.

`crates/mute-win/src/process.rs` ligne 12

```rust
pub fn run_hidden(program: &str, args: &[String]) -> Result<Finished, BackendError> {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::null());
    hide_window(&mut command);
    let output = command
        .output()
        .map_err(|e| BackendError(format!("lancement de {program} impossible : {e}")))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(Finished {
        code: output.status.code().unwrap_or(-1),
        output: text,
…
```

### [WIN-15] Statut DISM

Issue d’une commande DISM : terminée (avec ou sans redémarrage), fonctionnalité inconnue ou échec avec son code.

`crates/mute-win/src/dism.rs` ligne 6

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DismStatus {
    Done { restart: bool },
    UnknownFeature,
    Failed(u32),
}
```

### [WIN-16] Code de sortie DISM

Classe le code de sortie de DISM : 0 réussi, 3010 redémarrage requis, 0x800F080C fonctionnalité inconnue.

`crates/mute-win/src/dism.rs` ligne 14

```rust
pub fn classify_exit(code: i32) -> DismStatus {
    match code as u32 {
        0 => DismStatus::Done { restart: false },
        3010 => DismStatus::Done { restart: true },
        0x800f_080c => DismStatus::UnknownFeature,
        other => DismStatus::Failed(other),
    }
}
```

### [WIN-17] État d’une fonctionnalité

Lit la ligne State de la sortie DISM (forcée en anglais avec /English) : activée ou désactivée, en comptant les états en attente.

`crates/mute-win/src/dism.rs` ligne 24

```rust
pub fn parse_feature_state(output: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        if !key.trim().eq_ignore_ascii_case("state") {
            return None;
        }
        match value.trim().to_ascii_lowercase().as_str() {
            "enabled" | "enable pending" => Some(true),
            "disabled" | "disable pending" | "disabled with payload removed" => Some(false),
            _ => None,
        }
    })
…
```

### [WIN-18] Nom de fonctionnalité valide

Valide le nom d’une fonctionnalité : lettres, chiffres, tiret, tiret bas et point, 128 caractères au plus.

`crates/mute-win/src/dism.rs` ligne 39

```rust
pub fn valid_feature_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
```

### [WIN-19] Lecture d’une fonctionnalité

État d’une fonctionnalité facultative via dism.exe /Get-FeatureInfo ; absent si elle n’existe pas sur ce système.

`crates/mute-win/src/dism.rs` ligne 62

```rust
pub fn feature_get(name: &str) -> Result<Option<bool>, BackendError> {
    check_name(name)?;
    let args = vec![
        "/Online".to_string(),
        "/English".to_string(),
        "/Get-FeatureInfo".to_string(),
        format!("/FeatureName:{name}"),
    ];
    let finished = run_hidden(&dism_path(), &args)?;
    match classify_exit(finished.code) {
        DismStatus::UnknownFeature => Ok(None),
        DismStatus::Failed(code) => Err(BackendError(format!(
…
```

### [WIN-20] Écriture d’une fonctionnalité

Active ou désactive une fonctionnalité via dism.exe, sans redémarrage forcé.

`crates/mute-win/src/dism.rs` ligne 83

```rust
pub fn feature_set(name: &str, enabled: bool) -> Result<(), BackendError> {
    check_name(name)?;
    let verb = if enabled {
        "/Enable-Feature"
    } else {
        "/Disable-Feature"
    };
    let args = vec![
        "/Online".to_string(),
        "/English".to_string(),
        verb.to_string(),
        format!("/FeatureName:{name}"),
…
```

### [WIN-21] Désinstalleur trouvé

Premier programme de désinstallation existant parmi les candidats du catalogue, après expansion des variables.

`crates/mute-win/src/uninstall.rs` ligne 6

```rust
pub fn find_installer(candidates: &[String]) -> Option<String> {
    candidates
        .iter()
        .filter_map(|candidate| paths::expand(candidate))
        .find(|path| std::path::Path::new(path).is_file())
}
```

### [WIN-22] Découpage des arguments

Découpe la chaîne d’arguments d’un désinstalleur en arguments séparés.

`crates/mute-win/src/uninstall.rs` ligne 14

```rust
pub fn split_args(args: &str) -> Vec<String> {
    args.split_whitespace().map(str::to_string).collect()
}
```

### [WIN-23] Lancement du désinstalleur

Lance le désinstalleur et attend sa fin ; un code non nul est une erreur.

`crates/mute-win/src/uninstall.rs` ligne 19

```rust
pub fn run_installer(program: &str, args: &str) -> Result<(), BackendError> {
    let finished = run_hidden(program, &split_args(args))?;
    if finished.code == 0 {
        Ok(())
    } else {
        Err(BackendError(format!(
            "le programme de désinstallation a renvoyé le code {}",
            finished.code
        )))
    }
}
```

### [WIN-24] Choix du backend

Choisit l’accès réel à Windows ou la simulation ; hors Windows, toujours la simulation.

`crates/mute-win/src/select.rs` ligne 3

```rust
#[cfg(windows)]
pub fn default_backend(simulation: bool) -> Box<dyn Backend + Send> {
    if simulation {
        Box::new(SimulationBackend::fresh_windows11())
    } else {
        Box::new(crate::windows_backend::WindowsBackend::new())
    }
}
```

### [WIN-25] Rattachement à la console

Rattache le processus à la console du processus parent pour que le mode silencieux puisse écrire dans un terminal, bien que l’application soit une application fenêtrée.

`crates/mute-win/src/console.rs` ligne 5

```rust
pub fn attach_parent() -> Option<File> {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.ok()?;
    OpenOptions::new().write(true).open("CONOUT$").ok()
}
```

### [WIN-26] Backend Windows

Backend natif : registre (winreg), services (gestionnaire de services), applications (API WinRT PackageManager), fonctionnalités (dism.exe), point de restauration (SRSetRestorePointW), nettoyage de fichiers. Les blocs unsafe sont limités aux appels Win32 dont les pointeurs et tailles sont locaux.

`crates/mute-win/src/windows_backend.rs` ligne 37

```rust
pub struct WindowsBackend {
    context: Context,
    packages: RefCell<Option<Vec<(String, String)>>>,
}
```

### [WIN-27] Erreur WinRT/Win32

Convertit une erreur de l’API Windows en erreur de backend avec son contexte.

`crates/mute-win/src/windows_backend.rs` ligne 89

```rust
fn win_error(action: &'static str) -> impl Fn(windows::core::Error) -> BackendError {
    move |e| BackendError(format!("{action} : {e}"))
}
```

### [WIN-28] Erreur d’entrée-sortie

Convertit une erreur d’entrée-sortie en erreur de backend avec le chemin concerné.

`crates/mute-win/src/windows_backend.rs` ligne 94

```rust
fn io_error(action: &str, path: &str, e: &io::Error) -> BackendError {
    BackendError(format!("{action} {path} : {e}"))
}
```

### [WIN-29] Droits administrateur

Teste si le processus est élevé en lisant l’élévation du jeton du processus.

`crates/mute-win/src/windows_backend.rs` ligne 105

```rust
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
…
```

### [WIN-30] Poste joint à un domaine

Teste si le poste est joint à un domaine Active Directory (NetGetJoinInformation).

`crates/mute-win/src/windows_backend.rs` ligne 127

```rust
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
…
```

### [WIN-31] Édition lue

Lit l’édition et le numéro de build de Windows dans le registre pour composer le libellé affiché.

`crates/mute-win/src/windows_backend.rs` ligne 142

```rust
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
```

### [WIN-32] Poignée de service

Poignée du gestionnaire de services refermée automatiquement à la sortie de portée.

`crates/mute-win/src/windows_backend.rs` ligne 163

```rust
struct ScHandle(SC_HANDLE);
```

### [WIN-33] Dossier de données hors Windows

Dossier de données sur les autres systèmes (essais sous Linux) : $XDG_DATA_HOME ou ~/.local/share, puis black-lab/mute.

`crates/mute-win/src/paths.rs` ligne 37

```rust
#[cfg(not(windows))]
pub fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
        })?;
    Some(base.join("black-lab").join("mute"))
}
```

### [WIN-34] Choix du backend hors Windows

Hors Windows, l’application n’a aucun accès réel au système : elle utilise toujours la simulation.

`crates/mute-win/src/select.rs` ligne 13

```rust
#[cfg(not(windows))]
pub fn default_backend(_simulation: bool) -> Box<dyn Backend + Send> {
    Box::new(SimulationBackend::fresh_windows11())
}
```


## STY

Interface : feuille de style

### [STY-01] Variables de la charte

Couleurs, rayon et jetons de la charte Black-Lab.

`ui/style.css` ligne 1

```css
:root {
  --accent: #ff1654;
  --bg: #222222;
  --bg-solid: #18181b;
  --text: #f2f2f4;
  --muted: #9a9aa6;
  --line: rgba(255, 255, 255, 0.1);
  --ok: #4ade80;
  --warn: #fbbf24;
  --err: #ff5470;
  --radius: 14px;
}
```

### [STY-02] Polices hébergées

Bebas Neue, DM Sans et DM Mono servies depuis le dossier local.

`ui/style.css` ligne 15

```css
@font-face {
  font-family: "Bebas Neue";
  src: url("fonts/BebasNeue-Regular.ttf") format("truetype");
  font-display: swap;
}
```

### [STY-03] Base et verre fumé

Réinitialisation, fond, verre fumé et version désactivée.

`ui/style.css` ligne 36

```css
* {
  box-sizing: border-box;
}
```

### [STY-04] Boutons et commutateurs

Boutons arrondis, liste déroulante, cases et commutateurs.

`ui/style.css` ligne 133

```css
.pill {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 9px 16px;
  color: var(--text);
  font: inherit;
  font-size: 0.9rem;
  background: rgba(255, 255, 255, 0.07);
  border: 1px solid var(--line);
  border-radius: 999px;
  cursor: pointer;
…
```

### [STY-05] Liste des réglages

Bandeau, disposition à deux colonnes, groupes, lignes et pastilles.

`ui/style.css` ligne 192

```css
.banner {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 10px 18px;
  border-color: rgba(251, 191, 36, 0.4);
  font-size: 0.88rem;
}
```

### [STY-06] Panneau de sélection et journal

Panneau latéral, boutons d’action et journal.

`ui/style.css` ligne 299

```css
.side {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 16px 18px;
}
```

### [STY-07] Boîte de confirmation

Boîte de dialogue de confirmation.

`ui/style.css` ligne 361

```css
.dialog {
  max-width: 460px;
  padding: 20px 22px;
  color: var(--text);
  background: var(--bg-solid);
}
```

### [STY-08] Adaptation aux fenêtres étroites

Réduit la colonne latérale sur les petites largeurs.

`ui/style.css` ligne 393

```css
@media (max-width: 1000px) {
  .layout {
    grid-template-columns: minmax(0, 1fr) 320px;
  }
}
```
