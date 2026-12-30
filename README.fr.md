<h1 align="center">FM-RS (FinancialMarket-RS) : le tableau de bord Bourse natif</h1>

<p align="center"><b>Les marchés dans une vraie application Linux, dans le terminal et dans la barre.</b></p>

<p align="center"><a href="README.md">English</a> · <b>Français</b></p>

![La vue d'ensemble : indice principal, valeurs suivies, cartes et carte de chaleur des valeurs tech](docs/screenshots/dashboard-fr.png)

**FM-RS** (FinancialMarket-RS, anciennement marches-rs) est un tableau de bord des marchés qui tourne comme une vraie application Linux : un seul binaire Rust de 4 Mo qui ouvre une fenêtre WebKitGTK, répond en ligne de commande et alimente les barres de bureau. Il suit des indices, des actions, des cryptos, des matières premières, des devises et des taux, sans compte ni clé d'API.

| Un onglet par groupe de la liste suivie | Chercher, ajouter et retirer sans quitter l'appli |
|---|---|
| ![L'onglet Tech : une carte par valeur, triée par liste, variation ou capitalisation](docs/screenshots/tech.png) | ![L'éditeur de la liste suivie avec une recherche de LVMH](docs/screenshots/watchlist.png) |

## Fonctionnalités

- **Vue d'ensemble** : l'indice principal avec sa courbe sur 1 jour, 5 jours, 1 mois, 6 mois, 1 an ou 5 ans, les chiffres de la séance (ouverture, plus haut, plus bas, clôture précédente) et la position dans la fourchette sur 52 semaines. Un bandeau fait défiler toute la liste suivie.
- **Un onglet par groupe** : Tech, Crypto & énergie et Matières premières ont leur mise en page. Tout autre groupe que tu crées (actions, devises, obligations, un nom à toi) reçoit un onglet avec une carte par valeur, la moyenne du groupe, la plus forte hausse et la plus forte baisse. Les onglets des groupes vides sont masqués.
- **Éditeur de liste dans l'appli** : touche `L`, tape le nom d'une société, clique sur *Ajouter*. Aucun fichier à modifier.
- **Ligne de commande** : cotations dans le terminal avec mini-courbes, gestion de la liste suivie, recherche de symbole, titres d'actualité.
- **Barres de bureau** : un module Waybar prêt à l'emploi, et un instantané JSON complet pour toute autre barre ou tout autre widget.
- **Français et anglais**, selon la langue du système, avec un réglage pour en forcer une.
- **Flux d'actualités au choix** (RSS ou Atom) ; le flux Tech du Financial Times par défaut.
- **Continue de marcher quand la source hoquette** : un seul cache disque sert la fenêtre, la ligne de commande et la barre ; une cotation qui ne se rafraîchit pas garde sa dernière valeur et est signalée.
- **Clavier** : `1` à `9` changent d'onglet, `R` actualise, `L` ouvre la liste suivie, `←` `→` passent d'une valeur à l'autre dans une fiche, `Échap` la ferme.

## Installation

FM-RS demande Linux avec **WebKitGTK 4.1** (et GTK 3, qui vient avec).

| Distribution | Pour le lancer | Pour le compiler, ajouter |
|---|---|---|
| Arch, Omarchy, Manjaro | `sudo pacman -S --needed webkit2gtk-4.1 gtk3` | `base-devel rust` |
| Debian, Ubuntu, Mint | `sudo apt install libwebkit2gtk-4.1-0` | `libwebkit2gtk-4.1-dev libgtk-3-dev build-essential pkg-config` |
| Fedora | `sudo dnf install webkit2gtk4.1 gtk3` | `webkit2gtk4.1-devel gtk3-devel gcc pkgconf-pkg-config` |

Choisis ensuite une des trois méthodes. Aucune ne demande les droits d'administrateur : le binaire va dans `~/.local/bin`, le lanceur et l'icône dans `~/.local/share`.

**Le binaire publié** (x86-64) :

```sh
curl -fsSL https://raw.githubusercontent.com/PIWI10/FM-RS/main/install.sh | sh
```

**Depuis les sources** (Rust 1.88 ou plus récent) :

```sh
git clone https://github.com/PIWI10/FM-RS
cd FM-RS
./install.sh
```

**Avec cargo** :

```sh
cargo install --git https://github.com/PIWI10/FM-RS
fm-rs desktop install    # lanceur et icône
```

`./install.sh --prefix DOSSIER` installe ailleurs, `./install.sh --uninstall` retire tout sauf tes réglages. Le script contrôle la somme SHA-256 de l'archive qu'il télécharge.

**Si tu viens de marches-rs** (0.2 et avant) : le projet s'appelle FM-RS depuis la 0.3. Installe-le comme ci-dessus ; au premier lancement, `fm-rs` déplace `~/.config/marches-rs`, `~/.cache/marches-rs` et `~/.local/share/marches-rs` vers leurs noms `fm-rs`, `install.sh` remplace un binaire `marches-rs` installé par un lien vers `fm-rs`, et `fm-rs desktop install` remplace l'ancien lanceur. L'ancienne adresse du dépôt redirige ici.

## Utilisation

```sh
fm-rs                     # ouvrir le dashboard (ou ramener sa fenêtre s'il tourne déjà)
fm-rs quote               # la liste suivie dans le terminal
fm-rs quote NVDA EUR=     # n'importe quels symboles, suivis ou non
fm-rs news                # derniers titres
fm-rs crowd NVDA BTC.CM=  # humeur des messages publics, facultatif (voir Sources)
fm-rs --help              # tout le reste
```

![fm-rs quote dans un terminal : cours, variations et une mini-courbe par valeur](docs/screenshots/terminal.png)

`--json` donne du JSON au lieu du texte pour `quote`, `list`, `search` et `news`. Les couleurs disparaissent quand la sortie n'est pas un terminal, avec `--no-color`, ou si `NO_COLOR` est posée.

## Liste suivie

Dans le dashboard, touche `L` (ou le bouton liste en haut à droite) : cherche par nom ou par symbole, choisis un groupe ou laisse *auto*, ajoute. La croix à côté d'une valeur la retire.

La même chose depuis un terminal :

```sh
fm-rs search lvmh                 # trouver le symbole
fm-rs add MC-FR --label LVMH      # vérifié auprès de la source avant d'être enregistré
fm-rs add NFLX --group tech
fm-rs rm TSLA
fm-rs list
```

Les symboles sont ceux de CNBC :

| Nature | Exemples |
|---|---|
| Indices | `.SPX` `.NDX` `.DJI` `.FCHI` `.GDAXI` |
| Actions et fonds américains | `NVDA` `AAPL` `SPY` |
| Autres places | `TTE-FR` `MC-FR` `SAP-DE` (symbole, tiret, pays) |
| Crypto | `BTC.CM=` `ETH.CM=` |
| Contrats à terme | `@GC.1` or, `@CL.1` WTI, `@LCO.1` Brent |
| Devises, taux | `EUR=` `US10Y` |

La liste est dans `~/.config/fm-rs/watchlist.json` et se modifie aussi à la main :

```json
[
  { "symbol": "NVDA", "label": "NVIDIA", "group": "tech" },
  { "symbol": "MC-FR", "label": "LVMH", "group": "luxe" }
]
```

`group` décide de l'endroit où une valeur s'affiche. `indices`, `tech`, `crypto`, `energy` et `commodities` ont une mise en page à eux ; tout autre nom crée son propre onglet. Sans ce fichier, une liste par défaut de 19 valeurs est utilisée.

## Barres de bureau

### Waybar

```jsonc
"custom/markets": {
  "exec": "fm-rs waybar --rotate 10",
  "return-type": "json",
  "interval": 10,
  "on-click": "fm-rs",
  "on-click-right": "fm-rs fetch --force > /dev/null"
}
```

```css
#custom-markets.up   { color: #34d399; }
#custom-markets.down { color: #f87171; }
```

- `fm-rs waybar` montre la première valeur de la liste suivie.
- `fm-rs waybar NVDA BTC.CM=` montre ces valeurs de la liste suivie, côte à côte.
- `--rotate 10` en montre une à la fois et passe à la suivante toutes les 10 secondes.

L'infobulle liste toute la liste suivie. `class` vaut `up`, `down`, `flat` ou `offline` ; `percentage` ramène une variation de −5 % à +5 % sur 0–100. Le texte est échappé pour Pango : « S&P 500 » s'affiche correctement.

### Toute autre barre ou tout autre widget

`fm-rs fetch` écrit un instantané JSON : chaque groupe avec ses cotations et une mini-courbe de 80 points de la dernière séance, les titres d'actualité et les avertissements. `fm-rs chart NVDA 6M` écrit un historique de cours. Les deux passent par le cache partagé : une barre peut donc interroger souvent, le réseau n'est sollicité que si le cache a plus de 30 secondes.

```sh
fm-rs fetch | jq -r '.groups[].items[] | "\(.label)\t\(.price)\t\(.changePct)%"'
```

## Réglages

Tout est facultatif. `fm-rs info` affiche les fichiers utilisés.

`~/.config/fm-rs/config.json` :

```json
{
  "lang": "auto",
  "feeds": [
    { "name": "FT Tech", "url": "https://www.ft.com/technology?format=rss" },
    { "name": "Mon blog", "url": "https://example.org/feed.atom" }
  ]
}
```

- `lang` : `auto` (langue du système), `fr` ou `en`. `fm-rs lang fr` l'écrit pour toi. Pour une seule commande, `--lang en` ou la variable `FM_RS_LANG` passent avant.
- `feeds` : flux RSS 2.0 ou Atom, en https seulement. Une liste vide retire l'onglet Actualités.

| Fichier | Rôle |
|---|---|
| `~/.config/fm-rs/config.json` | langue, flux d'actualités |
| `~/.config/fm-rs/watchlist.json` | valeurs suivies |
| `~/.cache/fm-rs/` | cotations (30 s), mini-courbes (5 min), titres (10 min) |

## Sources de données

| Donnée | Source |
|---|---|
| Cotations, historiques, recherche de symbole | les points d'accès web publics de CNBC, ceux que son propre site appelle |
| Titres d'actualité | les flux de `config.json` |
| Humeur de la foule (`fm-rs crowd`, facultatif) | [AssetFeed](https://assetfeed.com/market-data/api?utm_source=github&utm_medium=pr&utm_campaign=integrations&utm_content=FM-RS) Sentiment Index, avec votre clé |

À part la commande facultative `crowd`, ni clé ni compte. Les points d'accès de CNBC ne sont pas une API documentée : ils peuvent changer sans préavis. C'est pour cela que chaque réponse passe par un analyseur testé sur des réponses enregistrées, et que la dernière cotation connue est gardée quand un rafraîchissement échoue. Yahoo Finance et Stooq ont été essayés d'abord ; aucun des deux ne répondait à un simple client HTTP (429 et 404 à l'époque).

`fm-rs crowd` lit `ASSETFEED_API_KEY` dans l'environnement et n'envoie rien sans elle. Pour chaque symbole : une valeur de 0 à 100, sa zone, la date et les 7 derniers jours en petite courbe ; le dernier jour peut avoir un ou deux jours de retard. Actions et ETF américains, cryptos (`BTC.CM=`) et devises (`EUR=`) ; ni indices, ni contrats à terme, ni places étrangères. Ce n'est pas un signal d'achat ou de vente.

## Fonctionnement

```
src/main.rs         point d'entrée : une commande, ou la fenêtre
src/cli.rs          arguments et commandes
src/data.rs         client HTTP, analyseurs (cotations, historiques, recherche, RSS/Atom), cache disque
src/config.rs       config.json et watchlist.json
src/i18n.rs         choix de la langue, format des nombres et des cours
src/term.rs         tableaux du terminal, mini-courbes, JSON Waybar
src/desktop.rs      lanceur et icône
src/gui.rs          fenêtre tao, webview wry, protocole fm://
src/dashboard.html  toute l'interface, embarquée dans le binaire
```

- La page est embarquée par `include_str!` et servie par un protocole maison `fm://`. Elle appelle une petite API JSON traitée en Rust (`api/snapshot`, `api/chart`, `api/search`, `api/watchlist`, `api/watch`) ; les appels réseau ne tournent jamais sur le fil de l'interface.
- La page ne navigue jamais et construit son DOM avec des nœuds texte : rien de ce qui vient d'un flux ou d'une cotation n'est interprété comme du HTML. Les liens d'articles s'ouvrent dans le navigateur par défaut.
- Un second lancement envoie `show` sur `$XDG_RUNTIME_DIR/fm-rs.sock` puis se termine : une seule fenêtre, quel que soit le nombre de lancements.
- Peu de dépendances : `tao`, `wry`, `ureq`, `serde`, `serde_json`, `roxmltree`, `dirs`, `anyhow`.

## Développement

```sh
cargo test          # analyseurs sur des réponses enregistrées (tests/fixtures), sans réseau
cargo clippy --all-targets -- -D warnings
cargo fmt --check
FM_RS_DEBUG=1 cargo run     # inspecteur web, erreurs de la page recopiées sur la sortie d'erreur
```

La CI lance ces commandes à chaque push, installe avec `install.sh` et valide le lanceur. Pousser un tag `vX.Y.Z` qui correspond à `Cargo.toml` construit l'archive de release et la publie ; voir [CHANGELOG.md](CHANGELOG.md).

## Dépannage

- **« symbole inconnu »** : les symboles sont ceux de CNBC, pas ceux de Yahoo. `fm-rs search NOM` trouve le bon.
- **La fenêtre reste vide** : avec NVIDIA sous Wayland, FM-RS pose déjà `__NV_DISABLE_EXPLICIT_SYNC=1` pour lui-même. Ailleurs, essayer `WEBKIT_DISABLE_DMABUF_RENDERER=1 fm-rs`.
- **`error while loading shared libraries: libwebkit2gtk-4.1.so.0`** : installer WebKitGTK 4.1 (tableau plus haut).
- **Mauvaise langue** : `fm-rs lang fr` ou `fm-rs lang en`.
- **Autre chose** : `fm-rs info` montre les fichiers utilisés ; `FM_RS_DEBUG=1 fm-rs` affiche les erreurs de la page.

## Avertissement

Les cours viennent de sources publiques et sont donnés à titre indicatif : ce n'est pas un conseil en investissement. CNBC et Financial Times sont des marques de leurs propriétaires.

## Licence

[MIT](LICENSE).
