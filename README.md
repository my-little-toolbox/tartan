# Tartan

Thèmes communs à [Wasabi](../wasabi) et [Cracotte](../cracotte), écrits en
**mini-CSS** : un seul endroit où décrire l'apparence, qui se répercute sur
les deux applications. Chacune garde son propre choix de thème.

Un thème décrit toute la mise en forme des **composants** (menu, bouton,
champ…) : couleurs, reliefs, marges, bordures, taille du texte, et le rendu
de chaque boîte de dialogue (dans la fenêtre, ou dans une fenêtre du système
à part). Sans thème installé, une application garde le style d'egui, clair
ou sombre, intégré.

## Familles et variantes

Une **famille** fixe la forme (`style.css`), une **variante** importe la
forme et change des couleurs. Identifiant : `famille/variante`.

| Identifiant | Nom | |
|---|---|---|
| `cde/classic` | CDE Classic | sable et bleu canard |
| `cde/emacs` | CDE Emacs | même habillage, document de Cracotte aux couleurs d'Emacs |
| `chicago/95` | Chicago 95 | Windows 95/98 (celui de Wasabi) |

## Aperçu

Chaque thème livré dans la **vitrine** (`examples/vitrine.rs`) : tous les
composants, dans leurs états (menu ouvert et entrée survolée, boutons au
repos, survolés, enfoncés, inactifs, barres de défilement, boîte de
dialogue, document de Cracotte, terminal de Wasabi…), dessinés d'après le
thème seul.

### CDE Classic

![CDE Classic](docs/apercu/cde-classic.png)

### CDE Emacs

![CDE Emacs](docs/apercu/cde-emacs.png)

### Chicago 95

![Chicago 95](docs/apercu/chicago-95.png)

```bash
cargo run --example vitrine -- cde/classic             # thèmes du dépôt
cargo run --example vitrine -- chicago/ocean ~/.local/share/tartan
outils/captures.sh                                     # refait docs/apercu/ (Xvfb, xdotool, ImageMagick)
```

## Installation

```bash
./install.sh                 # ~/.local/share/tartan (root : /usr/local/share/tartan)
./install.sh --prefix /opt   # ailleurs
./install.sh --uninstall
```

Les thèmes se cherchent dans `$XDG_DATA_HOME/tartan/<famille>/` (par défaut
`~/.local/share/tartan/`), puis dans chaque dossier de `$XDG_DATA_DIRS`
(`/usr/local/share/tartan/`, `/usr/share/tartan/`). Une variante de
l'utilisateur peut importer la forme d'une famille installée ailleurs :

```css
/* ~/.local/share/tartan/cde/ocean.css → cde/ocean */
@import "style.css";
@variant "Océan";
:root { --page: #102030; --ink: #dce6ee; }
```

## Format

- Commentaires `/* … */` ; `@import "fichier";` (même famille) ;
  `@theme "Nom";` (famille), `@variant "Nom";` ; variables
  `:root { --nom: valeur; }` et `var(--nom)`.
- Règles `composant { … }` ou `composant:état { … }`, sélecteurs séparés par
  des virgules. États : `hover`, `active`, `open`, `focus`, `selected`,
  `disabled`, `inactive`. Un état hérite du composant ; la dernière règle
  l'emporte.
- Propriétés :
  - `background`, `color` : `#rgb`, `#rrggbb`, `#rrggbbaa`, `transparent` ;
  - `padding`, `margin` : 1 à 4 longueurs (`3px` ou `3`), comme en CSS ;
  - `border: 1px #000` ou `none` ; `radius` ; `font-size` ;
  - `bevel` : couches de relief, de l'extérieur vers l'intérieur, séparées
    par des virgules, chacune `largeur haut-gauche bas-droite`
    (`bevel: 1px #fff #0a0a0a, 1px #dfdfdf #808080`), ou `none` ;
    `bevel-width`, `bevel-top-left`, `bevel-bottom-right` (première couche) ;
  - `bevel-corners: top-left | bottom-right` : à quelle arête reviennent
    les coins haut-droit et bas-gauche (Motif ou Windows 95) ;
  - `pattern` : fond tramé, damier d'un pixel sur deux de cette couleur et
    de `background` (gouttière des barres de Windows 95) ;
  - `arrow-shape: relief | glyph` (`scrollbar-arrow`, `menu-arrow`) :
    triangle en relief de Motif (fond `background`, arêtes de `bevel`), ou
    petite flèche de la couleur `color` sur un bouton carré, décalée d'un
    pixel une fois enfoncé (Windows 95) ; dessinées par `tartan::arrow` ;
  - `mode: web | system` : rendu d'une boîte de dialogue.
- Tolérant : une valeur ou un composant inconnu est ignoré et signalé
  (fichier et ligne).

## Composants

Communs : `window`, `panel`, `menu-bar`, `menu-bar-item`, `menu`,
`menu-item`, `menu-separator`, `menu-arrow`, `button`, `dialog-button`,
`toolbar-button`, `field`, `list`, `list-item`, `scrollbar`,
`scrollbar-thumb`, `scrollbar-arrow`, `tooltip`, `tab`, `status-bar`,
`progress`, `dialog`, `dialog-title`, `link`.

Propres à une application, préfixés par son nom : `cracotte-document`,
`cracotte-heading-1`…, `cracotte-code` (blocs de code) et
`cracotte-code-keyword`, `-type`, `-string`, `-comment`, `-number`,
`-function` (coloration syntaxique) ; `wasabi-terminal` (`:selected`, couleurs
`--ansi-0` à `--ansi-15`, `--terminal-cursor`). La liste complète, avec une description, est
`tartan::COMPONENTS` (`src/style.rs`).

**Boîtes de dialogue** : `modal` (toutes), puis les familles
`modal-message`, `modal-confirm`, `modal-prompt`, puis une par boîte
(`cracotte-modal-open`, `wasabi-modal-delete`…). Le mode se cherche dans la
boîte, sa famille, puis `modal`. `web` : boîte d'egui dans la fenêtre
(cadre `dialog`, bandeau `dialog-title`, fond `modal { background }`) ;
`system` : fenêtre du système à part, de la taille de son contenu, fenêtre
principale bloquée.

## Le crate

```toml
tartan = { path = "../tartan" }   # dépendance git une fois le dépôt publié
```

```rust
let catalog = tartan::Catalog::discover();
tartan::install(ctx, catalog.get("cde/classic"));
if let Some(theme) = tartan::current(ctx) {
    let item = theme.state("menu-item", "hover");
    tartan::component_bevel(painter, rect, &item);
}
let shown = tartan::modal::show(ctx, spec, |ui| { /* contenu */ });
```

`src/css.rs` lit le mini-CSS, `style.rs` résout la cascade, `catalog.rs`
trouve les thèmes, `paint.rs` dessine reliefs et cadres, `modal.rs` affiche
les boîtes de dialogue.
