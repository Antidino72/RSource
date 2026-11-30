# RSource

RSource est un prototype de runtime de jeu 3D écrit en Rust, inspiré des jeux Source. Il combine [Bevy](https://bevy.org/) pour le moteur, [Avian](https://github.com/Jondolf/avian) pour la physique et [Deno](https://deno.com/) pour exécuter des scripts JavaScript intégrés.

Le projet est en développement : certaines commandes de jeu sont encore des points d’extension et ne réalisent pas encore d’action.

## Fonctionnalités actuelles

- Scène 3D de démonstration chargée depuis `assets/playground.glb`, avec collisions statiques.
- Contrôleur FPS avec marche, course, saut, accroupissement et mode noclip.
- Script `scripts/game.js` exécuté au démarrage et API native limitée pour journaliser, saluer et modifier la vitesse du joueur.
- Manifeste JSON pour définir le nom, la version, les auteurs, la description et l’icône du jeu.
- Chargement des documents `.rsmap` et des archives `.rscmap`, résolution des prefabs imbriqués et instanciation des modèles glTF, lumières ponctuelles et collisions.
- Workspace Rust organisé en crates pour le runtime, le contrôleur, le scripting et les ressources.

## Prérequis

- Rust et Cargo, avec une version compatible avec l’édition Rust 2024 et les dépendances du projet.
- Les dépendances système nécessaires à Bevy pour ouvrir une fenêtre et utiliser le rendu 3D.

## Démarrage

Le runtime lit le manifeste dans le répertoire de données utilisateur `RSource/Game`. Créez-y un fichier `manifest.json` avant le premier lancement :

| Système | Chemin |
| --- | --- |
| Windows | `%LOCALAPPDATA%\RSource\Game\manifest.json` |
| macOS | `~/Library/Application Support/RSource/Game/manifest.json` |
| Linux | généralement `~/.local/share/RSource/Game/manifest.json` |

Exemple de manifeste minimal :

```json
{
  "name": "RSource",
  "version": "0.1.0"
}
```

Les autres champs (`authors`, `description` et `icon`) sont facultatifs. `icon`, si renseigné, est un chemin relatif au répertoire `Game`.

Depuis la racine du dépôt, lancez le prototype :

```sh
cargo run
```

Le lancement doit se faire depuis la racine du dépôt : le script est lu depuis `scripts/game.js`, et Bevy charge les ressources de démonstration depuis `assets/`.

## Contrôles

| Action | Commande |
| --- | --- |
| Déplacer | `W` `A` `S` `D` |
| Courir | `Maj gauche` |
| Sauter | `Espace` |
| S’accroupir | `Ctrl gauche` |
| Activer/désactiver le noclip | `F` |
| Monter/descendre en noclip | `Q` / `E` |
| Capturer le curseur | Clic gauche |
| Libérer le curseur | `Échap` |

En mode noclip, maintenir `Maj gauche` accélère le déplacement. Le curseur est capturé après un clic dans la fenêtre.

## Scripting JavaScript

Le script du jeu est exécuté par Deno au démarrage. Les opérations natives disponibles dans `Deno.core.ops` sont :

| Opération | Rôle |
| --- | --- |
| `op_log(message)` | Écrit un message dans la sortie du runtime. |
| `op_greet(name)` | Renvoie une salutation. |
| `op_addition(a, b)` | Renvoie la somme de deux nombres. |
| `op_speed(speed)` | Demande au contrôleur de modifier sa vitesse de marche. |

Exemple :

```js
const { op_log, op_greet, op_speed } = Deno.core.ops;

op_log(op_greet("RSource"));
op_speed(9);
```

Les opérations de commandes de position et d’entités existent dans le code, mais ne sont pas encore exposées au script ou implémentées dans le runtime.

## Maps

`rsource_core::maps::loader::PreparedMap::load(path)` charge un `.rsmap` ou un `.rscmap`, valide les références et développe les prefabs sans perdre leur hiérarchie de transformations. Les rotations sont exprimées en degrés. Les objets actuellement instanciés sont les modèles glTF, les prefabs et les lumières de type `point`.

Un `.rsmap` résout ses chemins relatifs depuis son dossier. Un `.rscmap` est une archive ZIP avec `map.json` à sa racine ; les modèles et prefabs sont lus directement depuis l’archive, sans extraction. Son format de contenu est identique à celui d’un `.rsmap`. Les cycles de prefabs, chemins non relatifs, fichiers manquants et archives invalides sont signalés comme erreurs.

Pour instancier une map dans une application Bevy, ajouter `MapAssetSourcePlugin` avant `DefaultPlugins`, ajouter `MapRuntimePlugin`, puis insérer le résultat de `PreparedMap::load(...)` comme ressource avant le démarrage de l’application. Le runtime de démonstration conserve sa scène `playground.glb` tant qu’aucune map n’est configurée.

## Organisation du dépôt

```text
.
├── assets/                      # Scène et ressources de démonstration
├── crates/
│   ├── rsource_controller/      # Contrôleur FPS et gestion du curseur
│   ├── rsource_core/            # Application Bevy, scène et commandes de jeu
│   ├── rsource_javascript/      # Runtime Deno et file de commandes
│   └── rsource_ressources/      # Manifeste et chemins de projet
├── scripts/game.js              # Script exécuté au démarrage
└── src/main.rs                   # Point d’entrée de l’application
```

> [!NOTE]
> Le manifeste est lu depuis le répertoire de données utilisateur ; les ressources de démonstration et le script restent chargés depuis le dépôt. Le chargement des maps est disponible via `PreparedMap`, mais aucun champ de manifeste ne sélectionne automatiquement une map.
