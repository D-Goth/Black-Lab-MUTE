# Black-Lab M.U.T.E.

*Minimize Unwanted Telemetry & Extras* : assainissement de Windows 11 : suppression des applications préinstallées, réduction de la télémétrie, des publicités et des fonctions d’IA, avec aperçu avant application et annulation des changements.

> Jalon 2 : l’application agit désormais sur Windows (registre, services, applications, fonctionnalités, point de restauration, nettoyage), sans PowerShell. Elle demande les droits administrateur au lancement. Cette version n’a pas encore été éprouvée sur un poste réel : lancez d’abord un aperçu, et créez un point de restauration avant d’appliquer.

## Fonctions

- Treize réglages regroupés par catégorie : Xbox, applications grand public et de productivité, télémétrie, rapport d’erreurs, OneDrive, Widgets, recherche web, publicités, Copilot, Recall, fichiers temporaires, point de restauration.
- Deux profils : « Poste personnel » et « Poste de travail (prudent) », qui présélectionnent des réglages différents.
- Aperçu : chaque changement prévu est listé avant toute écriture.
- Confirmation avant application, avec les points sensibles (réglages non réversibles, risque élevé, point de restauration absent).
- Journal d’annulation : registre, services et fonctionnalités sont restaurés à leur valeur d’origine. Les applications supprimées ne sont pas restaurées.
- Journal d’annulation enregistré sur disque (`%LOCALAPPDATA%\Black-Lab\MUTE\journal.json`) : l’annulation reste possible après un redémarrage de l’application.
- Mode silencieux en ligne de commande, avec rapport JSON, pour la remise en état de plusieurs postes.
- Verre fumé désactivable.

## Mode silencieux

```
lancer-mute.bat --apercu --profil poste
lancer-mute.bat --appliquer --profil personnel --rapport rapport.json
lancer-mute.bat --appliquer --reglages xbox,widgets,copilot
lancer-mute.bat --annuler
lancer-mute.bat --liste
```

Sans argument, `lancer-mute.bat` ouvre l’interface. Le lanceur demande les droits administrateur si besoin. Codes de sortie : 0 réussi, 1 échec partiel, 2 erreur d’utilisation, 3 droits administrateur requis. L’option `--simulation` n’accède pas à Windows, pour essayer sans risque.

## Limites

- Sur Windows Famille et Pro, le niveau de télémétrie minimal reste « Requis » : seules les éditions Entreprise et Éducation descendent à 0.
- Sur un poste joint à un domaine, les stratégies de groupe peuvent annuler les réglages appliqués.
- Les dossiers OneDrive de l’utilisateur ne sont jamais supprimés.
- La suppression d’une application s’applique à tous les comptes et empêche sa réinstallation pour les nouveaux comptes ; elle ne peut pas être annulée par l’application.
- Windows ne crée qu’un point de restauration toutes les 24 heures, et seulement si la protection du système est activée.
- L’installateur n’est pas signé : SmartScreen peut afficher un avertissement au premier lancement. Choisissez « Informations complémentaires », puis « Exécuter quand même ».

## Compilation

Prérequis : Rust 1.85 ou plus récent, ainsi que les dépendances de Tauri 2 pour votre système.

```
cargo install tauri-cli --version "^2" --locked
cargo tauri dev
```

Tests : `cargo test -p mute-core -p mute-win`. L’option `--simulation` (ou la variable d’environnement `MUTE_SIMULATION`) lance l’application sans accès réel à Windows, y compris sous Linux. Nomenclature : `python3 scripts/nomenclature.py --check`.

## Structure

```
crates/mute-core/   noyau : catalogue, moteur, journal, simulation, ligne de commande
crates/mute-win/    accès natif à Windows : registre, services, applications, DISM, nettoyage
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
