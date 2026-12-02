# RSource

![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Bevy](https://img.shields.io/badge/Bevy-232326?logo=bevy&logoColor=white)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?logo=javascript&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?logo=typescript&logoColor=white)
![Deno](https://img.shields.io/badge/Deno-000000?logo=deno&logoColor=white)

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

Exemple de manifeste :

```json
{
  "name": "Portal Rsource",
  "version": "0.1.0",
  "authors": ["Antidino" ,"Other author"],
  "description": "Portal made with Rsource",
  "icon": "assets/icon/icon.png",
  "script": "scripts/game.js",
}
```

Les autres champs (`authors`, `description` et `icon`) sont facultatifs. `icon`, si renseigné, est un chemin relatif au répertoire `Game`.

Depuis la racine du dépôt, lancez le prototype :

```sh
cd tools/rsource_build
npm ci
npm run typecheck
npm run build
cd ../..
cargo run
```

Le SDK TypeScript est compilé en bundle IIFE dans `tools/rsource_build/dist/game.bundle.js`; le runtime l’initialise avant de charger le script de jeu indiqué par le manifeste. Le lancement doit se faire depuis la racine du dépôt : le script est lu depuis `scripts/game.js`, et Bevy charge les ressources de démonstration depuis `assets/`.

## Tests

Le workflow GitHub Actions exécute les tests du SDK JavaScript et ceux du workspace Rust à chaque push et pull request. Pour les lancer localement :

```sh
cd tools/rsource_build
npm ci
npm run build
npm test
cd ../..
cargo test --workspace --all-targets
```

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

Le runtime Deno est créé une seule fois au démarrage et conservé comme ressource Bevy `NonSend`. Il appelle `globalThis.onStart()` une fois puis `globalThis.onUpdate(deltaSeconds)` à chaque mise à jour. Le bundle SDK est exécuté avant le module de jeu, lequel peut conserver son état global entre les appels. Les callbacks JavaScript sont synchrones sur le thread d’Update : un script qui effectue un long calcul bloque ce thread. Les exceptions JavaScript sont rapportées dans la sortie Rust sans arrêter le moteur.

Les scripts utilisent le namespace global typé `RSource`; les opérations natives Deno sont des détails internes du SDK. Les appels qui modifient l’état du moteur retournent des promesses. Ils ajoutent une commande à la file Rust, puis Bevy la traite et renvoie un résultat corrélé à la promesse. Le JavaScript n’accède ni au `World` Bevy ni aux entités.

```js
RSource.logger.info("Game script loaded");

globalThis.onStart = () => {
    void RSource.player.setSpeed(9).catch(error => {
        RSource.logger.error(`Unable to set player speed: ${error}`);
    });
};

globalThis.onUpdate = deltaSeconds => {
    // L’état JavaScript du module persiste entre les mises à jour.
};
```

Modules actuellement disponibles :

| API | Fonctionnalités |
| --- | --- |
| `RSource.logger` | `info`, `warn`, `error` et `debug`. |
| `RSource.player` | `setSpeed` (alias de `setWalkSpeed`) et `setRunSpeed`; les valeurs doivent être finies et positives. |
| `RSource.map` | `load(path)`, `unload()` et `current()`, tous asynchrones. Le chemin de chargement est relatif à `Game/maps/`. |
| `RSource.ui` | Chargement des HUD et mise à jour de leurs bindings, visibilité et cycle de vie (voir ci-dessous). |

Le SDK et ses déclarations sont compilés avec le tooling existant :

```sh
cd tools/rsource_build
npm run typecheck
npm run build
```

Le SDK et les scripts de jeu peuvent être écrits en TypeScript. Pour vérifier et compiler un script de jeu, passez son chemin au builder; le fichier JavaScript groupé est produit à côté du `.ts`. Le champ `script` du manifeste doit viser le `.js` généré. Les déclarations `RSource` sont produites dans `tools/rsource_build/dist/types/`.

```sh
cd tools/rsource_build
npm run build -- --script /chemin/vers/Game/game.ts
```

Le builder crée automatiquement un `tsconfig.json` dans `scripts/`, ou dans le dossier du script passé avec `--script`. Ce fichier référence les types générés de `RSource` et active l’autocomplétion TypeScript dans VS Code, y compris pour les scripts JavaScript. Un `tsconfig.json` déjà présent n’est jamais remplacé.

Les appels de position et de création/destruction d’entités présents dans la file Rust restent des points d’extension non implémentés; ils ne font pas partie de l’API publique.

## HUD dynamiques

Les HUD sont découverts au démarrage sous `RSource/Game/ui/`. Chaque HUD est un dossier contenant `manifest.json`, son template HTML (ou Markdown) et sa feuille CSS. Aucun HUD n’est instancié automatiquement.

Exemple de `Game/ui/combat/manifest.json` :

```json
{
  "id": "combat",
  "template": "hud.html",
  "stylesheet": "hud.css",
  "dependencies": ["images/health-icon.png"],
  "bindings": {
    "health": "number",
    "weapon_name": "string",
    "reloading": "boolean",
    "inventory": "json"
  }
}
```

Les chemins du template, de la feuille et des dépendances sont relatifs au dossier du manifeste. Ils doivent désigner des fichiers situés dans `Game/ui`; les chemins absolus, les traversées de répertoire et les dépendances manquantes invalident ce manifeste. Les IDs sont uniques et ne contiennent que des lettres ASCII, des chiffres, `_` ou `-`. Les erreurs sont écrites dans les diagnostics Rust; un manifeste invalide ne bloque pas le moteur.

Le template reçoit les bindings de son instance via `TemplateContext`. Seuls les bindings déclarés peuvent être mis à jour, et les valeurs `string`, `number`, `boolean` et `json` sont vérifiées côté Rust. Les inclusions et ressources référencées par HTML/CSS restent résolues par `bevy_markup` et l’AssetServer. Les fichiers de `dependencies` sont chargés eux aussi et leur état, ainsi que celui de leurs dépendances récursives, est attendu avant de résoudre le chargement du HUD.

```ts
RSource.ui.loadHud("combat").then(hud => {
    void hud.update({ health: 72, weapon_name: "Rifle", reloading: false })
        .catch(error => RSource.logger.error(String(error)));
    void hud.hide();
}).catch(error => RSource.logger.error(String(error)));
```

`loadHud(id)` retourne une `Promise<HudHandle>` sans bloquer l’exécution du script. Chaque chargement produit une instance distincte, y compris pour un même manifeste; l’identifiant numérique interne reste opaque au script. Le handle fournit `update(values)` (alias `set(values)`), `show()`, `hide()`, `setVisible(boolean)` et `unload()`. Ces opérations retournent des promesses corrélées à leurs résultats par un identifiant de requête dans la file de commandes existante. Les bindings et la visibilité peuvent être modifiés pendant le chargement; le HUD reste caché jusqu’à ce que son template, sa feuille et ses dépendances soient prêts, puis adopte la visibilité demandée. Les erreurs de manifeste inconnu, d’asset, de binding, de type ou de handle rejettent la promesse correspondante. `unload()` retire l’instance et despawn sa racine Bevy; les appels ultérieurs sur ce handle échouent comme instance inconnue.

Les tests ciblés du registre, du cycle de vie et de la file de commandes se lancent depuis la racine du dépôt :

```sh
cargo test -p rsource_core -p rsource_javascript
```

## Maps

L’API de jeu demande au runtime Rust de charger ou décharger les maps; le SDK ne parse pas les fichiers et n’instancie aucune entité. Les chemins transmis sont relatifs à `Game/maps/`, doivent rester dans ce répertoire et se terminer par `.rsmap` ou `.rscmap`.

```ts
const info = await RSource.map.load("test.rsmap");
RSource.logger.info(`Loaded ${info.name} (${info.version})`);
const current = await RSource.map.current();
await RSource.map.unload();
```

`load(path)` renvoie les métadonnées (`name`, `version`, `author`, `description`) après validation, préparation et montage des ressources. La lecture et la préparation JSON/prefab sont synchrones dans le système de commandes Rust et peuvent prendre une frame pour de grosses maps. L’instanciation Bevy est ensuite traitée par le système de map; le chargement asynchrone des modèles glTF continue en arrière-plan, et ses erreurs sont rapportées dans les diagnostics Rust. Les erreurs de chemin, de format, de JSON, de prefab et de montage rejettent la promesse. `current()` renvoie les métadonnées de la map active, ou `null`; `unload()` retire ses entités et ses ressources montées.

Le chargeur Rust existant `rsource_core::maps::loader::PreparedMap::load(path)` valide les références et développe les prefabs sans perdre leur hiérarchie de transformations. Les rotations sont exprimées en degrés. Les objets actuellement instanciés sont les modèles glTF, les prefabs et les lumières de type `point`.

Un `.rsmap` résout ses chemins relatifs depuis son dossier. Un `.rscmap` est une archive ZIP avec `map.json` à sa racine ; les modèles et prefabs sont lus directement depuis l’archive, sans extraction. Son format de contenu est identique à celui d’un `.rsmap`. Les cycles de prefabs, chemins non relatifs, fichiers manquants et archives invalides sont signalés comme erreurs.

Pour une application Rust autonome, ajouter `MapAssetSourcePlugin` avant `DefaultPlugins`, ajouter `MapRuntimePlugin`, puis insérer le résultat de `PreparedMap::load(...)` comme ressource avant le démarrage. Le runtime de démonstration conserve la scène `playground.glb` tant qu’aucune map n’est configurée.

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
> Le manifeste est lu depuis le répertoire de données utilisateur ; les ressources de démonstration et le script restent chargés depuis le dépôt. La sélection des maps se fait actuellement par `RSource.map`, pas par le manifeste.
