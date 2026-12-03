# AGENTS.md — Tartan

Thèmes en mini-CSS communs à Wasabi (`../wasabi`) et Cracotte
(`../cracotte`), et le crate Rust qui les lit (egui 0.37 seulement, pas
d'eframe). Le `README.md` décrit le format et les composants.

## Attentes de l'utilisateur

- Lui répondre **en français** ; commentaires et README en français,
  identifiants en anglais.
- Un **seul endroit** pour l'apparence : une modification d'un thème se
  voit dans les deux applications. Aucune apparence figée dans une appli
  quand un thème la décrit.
- Familles (forme) et variantes (couleurs) : `cde/classic`, `cde/emacs`,
  `chicago/95` livrés. Chicago 98 et Sport viendront plus tard, d'après
  un dépôt GTK3 de l'utilisateur.
- Un sélecteur propre à une appli porte son nom en préfixe
  (`cracotte-…`, `wasabi-…`). Une boîte de dialogue = un sélecteur, rendu
  `web` ou `system` au choix du thème.
- egui clair et sombre restent intégrés aux applis : elles compilent et
  tournent sans thème installé.

## Commandes

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
./install.sh --prefix "$(mktemp -d)"   # jamais dans le ~/.local de l'utilisateur pour un essai
cargo run --example vitrine -- cde/classic
outils/captures.sh                    # aperçus du README (docs/apercu/), sous Xvfb
```

## Règles

1. Un composant ou une propriété s'ajoute à `src/style.rs` (`COMPONENTS`,
   `apply`), au `README.md`, et à la page de configuration du manuel de
   l'appli qui s'en sert (`cracotte/manual/configuration.crac`,
   `wasabi/manuel/`).
2. `chicago/95` reproduit **au pixel** l'apparence de Wasabi d'avant
   tartan ; `cde/*` celle de Cracotte d'avant tartan, validée par
   l'utilisateur : reliefs de **2 pixels**, menus et barre de menus bleu
   canard dans les deux variantes, entrée choisie **enfoncée** et plus
   sombre ; flèches en triangles en relief (`paint::arrow`), boutons de
   barre d'outils en relief. CDE Emacs garde l'habillage de CDE et ne
   change que le document de Cracotte (test `cde_emacs_keeps_the_cde_chrome`).
   `tests/themes.rs` en vérifie les valeurs ; un changement de rendu se
   contrôle par captures avant/après (`compare -metric AE`, Xvfb) dans les
   deux applis. Un dessin au pixel près passe par un maillage
   (`paint::arrow`) : egui n'affiche pas un `rect_filled` d'un pixel sur un.
3. Lecture tolérante : rien d'inconnu ne fait planter, tout est signalé
   avec fichier et ligne (`Theme::problems`, `Catalog::problems`).
4. Dossiers XDG (`catalog.rs`) : fichiers bornés en taille, imports dans la
   famille seulement, pas de cycle. Les tests utilisent des dossiers
   temporaires, jamais ceux de l'utilisateur.
5. Changer l'API publique oblige à adapter Cracotte et Wasabi dans la même
   livraison.
6. **Vitrine** (`examples/vitrine.rs`, demandée par l'utilisateur) : tout
   composant de `COMPONENTS` y est dessiné, dans ses états, d'après le
   thème seul (rien de fonctionnel). Un composant, un état ou un thème
   livré nouveau y entre ; un changement de rendu d'un thème livré refait
   les aperçus du README (`outils/captures.sh`, PNG 8 bits dans
   `docs/apercu/`).

## Dépôt

`git init` fait, aucun commit, pas de dépôt distant (l'utilisateur
l'ajoutera ; les applis passeront alors à une dépendance git). Ne pas
committer sans demande.
