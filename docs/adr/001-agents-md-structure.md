# ADR 001 : Structure et Emplacements des Fichiers AGENTS.md

- **Status** : Proposed
- **Date** : 2025-12-30
- **Décideur** : Assistant IA
- **Contexte** : Le projet `tui-core` nécessite des guides clairs pour que les agents IA puissent comprendre et étendre le framework efficacement. Ces guides sont formalisés dans des fichiers `AGENTS.md`.

## Contexte et Problème

Le framework est modulaire et contient des exemples d'implémentation distincts. Un seul fichier à la racine ne suffit pas à couvrir les spécificités techniques de chaque exemple.

## Décision

Nous allons implémenter une hiérarchie de fichiers `AGENTS.md` :
1. **Racine (`/AGENTS.md`)** : Focus sur le cœur du framework (App, Tui, Event, Action, trait Component).
2. **Exemple File Explorer (`implementation-examples/file-explorer/AGENTS.md`)** : Focus sur la navigation FS, les prévisualisations et les composants spécifiques à cet exemple.
3. **Exemple Fractal Generator (`implementation-examples/fractal-generator/AGENTS.md`)** : Focus sur les calculs mathématiques, les types de fractales et les contrôles UI spécifiques.

## Conséquences

- **Positives** : Meilleure séparation des responsabilités, lecture simplifiée pour les agents travaillant sur un sous-module, documentation au plus proche du code.
- **Négatives** : Légère duplication possible des commandes globales (ex: `cargo run`), nécessité de maintenir plusieurs fichiers.

## Proposition de Solution

Utiliser le template standardisé des agents IA en l'adaptant à l'écosystème Rust/Cargo.

**Voulez-vous valider cette proposition ou avez-vous des modifications à suggérer pour cette ADR ?**
