# Nomenclature de Black-Lab Windows CleanUp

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
| [`CAT`](#cat) | Catalogue de réglages (cleanup-core) | 11 |
| [`ERR`](#err) | Erreurs (cleanup-core) | 3 |
| [`BKD`](#bkd) | Accès au système : contrat du backend (cleanup-core) | 3 |
| [`ENG`](#eng) | Moteur : aperçu, application, état, annulation (cleanup-core) | 14 |
| [`SIM`](#sim) | Backend de simulation (cleanup-core) | 4 |
| [`SVC`](#svc) | Service applicatif (cleanup-core) | 2 |
| [`APP`](#app) | Démarrage de l’application et commandes Tauri | 9 |
| [`HTM`](#htm) | Interface : structure de la page | 1 |
| [`UI`](#ui) | Interface : module JavaScript | 9 |
| [`STY`](#sty) | Interface : feuille de style | 8 |

## CAT

Catalogue de réglages (cleanup-core)

### [CAT-01] Ruche du registre

Ruche du registre ciblée : HKCU (utilisateur) ou HKLM (machine).

`crates/cleanup-core/src/catalog.rs` ligne 7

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

`crates/cleanup-core/src/catalog.rs` ligne 24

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

`crates/cleanup-core/src/catalog.rs` ligne 41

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

`crates/cleanup-core/src/catalog.rs` ligne 49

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

`crates/cleanup-core/src/catalog.rs` ligne 58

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

`crates/cleanup-core/src/catalog.rs` ligne 93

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

`crates/cleanup-core/src/catalog.rs` ligne 103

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

`crates/cleanup-core/src/catalog.rs` ligne 150

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub tweaks: Vec<Tweak>,
}
```

### [CAT-09] Validation du catalogue

Valide le catalogue : non vide, identifiants uniques, chaque réglage et chaque action valides.

`crates/cleanup-core/src/catalog.rs` ligne 171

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

`crates/cleanup-core/src/catalog.rs` ligne 194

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

`crates/cleanup-core/src/catalog.rs` ligne 244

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

Erreurs (cleanup-core)

### [ERR-01] Erreurs de catalogue

Erreurs de lecture et de validation du catalogue.

`crates/cleanup-core/src/error.rs` ligne 3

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

`crates/cleanup-core/src/error.rs` ligne 16

```rust
#[derive(Debug, Error)]
#[error("{0}")]
pub struct BackendError(pub String);
```

### [ERR-03] Erreurs du moteur

Erreurs du moteur : réglage inconnu ou sélection vide.

`crates/cleanup-core/src/error.rs` ligne 21

```rust
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("réglage inconnu : {0}")]
    UnknownTweak(String),
    #[error("aucun réglage sélectionné")]
    EmptySelection,
}
```


## BKD

Accès au système : contrat du backend (cleanup-core)

### [BKD-01] Démarrage d’un service

Mode de démarrage d’un service : automatique, manuel ou désactivé.

`crates/cleanup-core/src/backend.rs` ligne 6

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

`crates/cleanup-core/src/backend.rs` ligne 15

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

`crates/cleanup-core/src/backend.rs` ligne 24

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


## ENG

Moteur : aperçu, application, état, annulation (cleanup-core)

### [ENG-01] Mode d’exécution

Mode d’exécution : aperçu (aucune écriture) ou application.

`crates/cleanup-core/src/engine.rs` ligne 7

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

`crates/cleanup-core/src/engine.rs` ligne 15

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

`crates/cleanup-core/src/engine.rs` ligne 25

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub level: Level,
    pub text: String,
}
```

### [ENG-04] Résultat d’un réglage

Résultat d’un réglage : terminé, rien à faire, partiel ou échec.

`crates/cleanup-core/src/engine.rs` ligne 32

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

`crates/cleanup-core/src/engine.rs` ligne 42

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

`crates/cleanup-core/src/engine.rs` ligne 52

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

`crates/cleanup-core/src/engine.rs` ligne 62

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

`crates/cleanup-core/src/engine.rs` ligne 82

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub entries: Vec<JournalEntry>,
}
```

### [ENG-09] État d’un réglage

État d’un réglage sur le poste : appliqué, partiel, à appliquer ou action ponctuelle.

`crates/cleanup-core/src/engine.rs` ligne 98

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

`crates/cleanup-core/src/engine.rs` ligne 108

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

`crates/cleanup-core/src/engine.rs` ligne 123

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

`crates/cleanup-core/src/engine.rs` ligne 143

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

`crates/cleanup-core/src/engine.rs` ligne 272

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

`crates/cleanup-core/src/engine.rs` ligne 580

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

Backend de simulation (cleanup-core)

### [SIM-01] Backend de simulation

Backend en mémoire qui imite un Windows 11 neuf : registre, applications, services, fonctionnalités, dossiers.

`crates/cleanup-core/src/simulation.rs` ligne 13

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

`crates/cleanup-core/src/simulation.rs` ligne 28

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

`crates/cleanup-core/src/simulation.rs` ligne 120

```rust
pub fn deny_registry(&mut self, hive: Hive, path: &str, name: &str) {
    self.denied.insert(reg_key(hive, path, name));
}
```

### [SIM-04] Domaine simulé

Simule un poste joint à un domaine.

`crates/cleanup-core/src/simulation.rs` ligne 125

```rust
pub fn set_domain_joined(&mut self, joined: bool) {
    self.context.domain_joined = joined;
}
```


## SVC

Service applicatif (cleanup-core)

### [SVC-01] Informations de l’application

Nom, version, backend, contexte du poste et taille du journal d’annulation.

`crates/cleanup-core/src/service.rs` ligne 8

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub backend: String,
    pub context: Context,
    pub journal_len: usize,
}
```

### [SVC-02] Service applicatif

Assemble catalogue, backend et journal ; expose état, exécution et annulation.

`crates/cleanup-core/src/service.rs` ligne 19

```rust
pub struct AppService<B: Backend> {
    catalog: Catalog,
    backend: B,
    journal: Journal,
}
```


## APP

Démarrage de l’application et commandes Tauri

### [APP-01] Démarrage

Point d’entrée : construit l’état et enregistre les commandes Tauri.

`src-tauri/src/main.rs` ligne 8

```rust
fn main() -> anyhow::Result<()> {
    let state = AppState::new()?;
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::run_tweaks,
            commands::revert_changes,
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
```

### [APP-02] État de l’application

État partagé : le service applicatif derrière un verrou.

`src-tauri/src/commands.rs` ligne 13

```rust
pub struct AppState {
    service: Mutex<Service>,
}
```

### [APP-03] Erreurs de commande

Erreurs renvoyées à l’interface : moteur ou verrou indisponible.

`src-tauri/src/commands.rs` ligne 33

```rust
#[derive(Debug, Error)]
pub enum CmdError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("état interne indisponible")]
    Lock,
}
```

### [APP-04] Sélections par défaut

Identifiants présélectionnés pour chaque profil.

`src-tauri/src/commands.rs` ligne 48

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

`src-tauri/src/commands.rs` ligne 56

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

`src-tauri/src/commands.rs` ligne 65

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

`src-tauri/src/commands.rs` ligne 84

```rust
#[tauri::command]
pub fn get_state(state: State<'_, AppState>) -> Result<StateDto, CmdError> {
    let service = state.service()?;
    Ok(state_of(&service))
}
```

### [APP-08] Commande run_tweaks

Prévisualise ou applique les réglages choisis.

`src-tauri/src/commands.rs` ligne 91

```rust
#[tauri::command]
pub fn run_tweaks(
    state: State<'_, AppState>,
    ids: Vec<String>,
    mode: Mode,
) -> Result<RunDto, CmdError> {
    let mut service = state.service()?;
    let report = service.run(&ids, mode)?;
    Ok(RunDto {
        report,
        state: state_of(&service),
    })
…
```

### [APP-09] Commande revert_changes

Annule les changements du journal.

`src-tauri/src/commands.rs` ligne 106

```rust
#[tauri::command]
pub fn revert_changes(state: State<'_, AppState>) -> Result<RunDto, CmdError> {
    let mut service = state.service()?;
    let report = service.revert();
    Ok(RunDto {
        report,
        state: state_of(&service),
    })
}
```


## HTM

Interface : structure de la page

### [HTM-01] Structure de la page

En-tête, options, bandeau d’information, liste des réglages, panneau de sélection et journal, boîte de confirmation.

`ui/index.html` ligne 11

```html
<main class="app">
  <header class="bar glass">
    <h1>Black-Lab <span>Windows CleanUp</span></h1>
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
      const value = window.localStorage.getItem(`cleanup.${name}`);
      return value === null ? fallback : value;
    } catch (_) {
      return fallback;
    }
  },
  set(name, value) {
    try {
      window.localStorage.setItem(`cleanup.${name}`, String(value));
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
