//! Tartan : thèmes communs à Wasabi et Cracotte, écrits en mini-CSS.
//!
//! Un thème décrit la mise en forme des **composants** (menu, bouton,
//! champ…) : couleurs, reliefs (arêtes haut-gauche et bas-droite, couleur
//! et largeur), marges internes, rendu des modales. Les thèmes sont des
//! fichiers, lus à l'exécution (`catalog`) ; sans eux, une appli garde le
//! style d'egui, clair ou sombre.
//!
//! ```ignore
//! let catalog = tartan::Catalog::discover();
//! let theme = catalog.get("cde/classic");
//! tartan::install(ctx, theme.clone());
//! // Au moment de dessiner :
//! if let Some(theme) = tartan::current(ctx) {
//!     let menu = theme.state("menu-item", "hover");
//!     tartan::bevel(painter, rect, menu.bevels());
//! }
//! ```

pub mod catalog;
pub mod css;
pub mod modal;
pub mod paint;
pub mod style;

pub use catalog::Catalog;
pub use paint::{
    Direction, arrow, background, bevel, bevel_with, component_bevel, current, frame, install,
    set_app_name,
};
pub use style::{ArrowShape, Bevel, COMPONENTS, ComponentStyle, Corners, ModalMode, Sides, Theme};
