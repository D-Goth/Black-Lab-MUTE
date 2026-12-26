# Black-Lab M.U.T.E.

*Minimize Unwanted Telemetry & Extras* : assainissement de Windows 11 : suppression des applications préinstallées, réduction de la télémétrie, des publicités et des fonctions d’IA, avec aperçu avant application et annulation des changements.

> Jalon 1 : l’interface et le moteur sont prêts, l’accès réel à Windows (registre, services, applications) arrive au jalon suivant. Pour l’instant, l’application fonctionne en **mode simulation** et ne modifie pas le système.

## Fonctions

- Treize réglages regroupés par catégorie : Xbox, applications grand public et de productivité, télémétrie, rapport d’erreurs, OneDrive, Widgets, recherche web, publicités, Copilot, Recall, fichiers temporaires, point de restauration.
- Deux profils : « Poste personnel » et « Poste de travail (prudent) », qui présélectionnent des réglages différents.
- Aperçu : chaque changement prévu est listé avant toute écriture.
- Confirmation avant application, avec les points sensibles (réglages non réversibles, risque élevé, point de restauration absent).
- Journal d’annulation : registre, services et fonctionnalités sont restaurés à leur valeur d’origine. Les applications supprimées ne sont pas restaurées.
- Verre fumé désactivable.

## Limites

- Sur Windows Famille et Pro, le niveau de télémétrie minimal reste « Requis » : seules les éditions Entreprise et Éducation descendent à 0.
- Sur un poste joint à un domaine, les stratégies de groupe peuvent annuler les réglages appliqués.
- Les dossiers OneDrive de l’utilisateur ne sont jamais supprimés.

## Compilation

Prérequis : Rust 1.85 ou plus récent, ainsi que les dépendances de Tauri 2 pour votre système.

```
cargo install tauri-cli --version "^2" --locked
cargo tauri dev
```

Tests du noyau : `cargo test -p mute-core`. Nomenclature : `python3 scripts/nomenclature.py --check`.

## Structure

```
crates/mute-core/   noyau : catalogue, moteur, journal, simulation
crates/mute-core/catalog/fr.json   catalogue des réglages
src-tauri/             commandes Tauri
ui/                    interface (HTML, CSS, JS sans dépendance)
docs/NOMENCLATURE.md   codes de référence du projet (généré)
scripts/               vérification de la nomenclature
```

## Ajouter un réglage

Un réglage est une entrée de `crates/mute-core/catalog/fr.json` : identifiant, titre, description, catégorie, risque, profils qui le présélectionnent et liste d’actions (registre, services, applications, fonctionnalité, désinstallation, nettoyage). Le chargement refuse les identifiants en double et les chemins de nettoyage qui ne commencent pas par une variable d’environnement.

## Licence

Ce logiciel est diffusé sous licence [Creative Commons Attribution - Pas d’Utilisation Commerciale 4.0 International](https://creativecommons.org/licenses/by-nc/4.0/deed.fr) (CC BY-NC 4.0). Vous pouvez l’utiliser, le copier et le modifier à des fins non commerciales, à condition de mentionner l’auteur (D-Goth) // Black-Lab.fr. Le texte complet figure dans le fichier `LICENSE`.
