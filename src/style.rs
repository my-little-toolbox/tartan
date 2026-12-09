//! Styles des composants : les feuilles d'un thème réunies (variables,
//! cascade, états), et les valeurs interprétées.
//!
//! Un état (`menu-item:hover`) hérite des propriétés du composant
//! (`menu-item`) ; la dernière règle l'emporte, propriété par propriété.

use std::collections::HashMap;

use egui::{Color32, Margin};

use crate::css::{ROOT, Sheet};

/// Composants qu'un thème peut décrire, et ce qu'ils sont. Les communs
/// d'abord, puis ceux d'une seule appli (préfixe `cracotte-`, `wasabi-`).
pub const COMPONENTS: &[(&str, &str)] = &[
    ("window", "fenêtre : fond et texte par défaut"),
    ("panel", "panneaux et barres"),
    ("menu-bar", "barre de menus"),
    ("menu-bar-item", "menu de la barre (états hover, open)"),
    ("menu", "menu déroulant et sous-menu"),
    ("menu-item", "entrée de menu (états hover, disabled)"),
    ("menu-separator", "séparateur de menu"),
    ("menu-arrow", "flèche de sous-menu"),
    ("button", "bouton (états hover, active, disabled)"),
    (
        "dialog-button",
        "bouton d'une boîte de dialogue (hérite de button)",
    ),
    (
        "toolbar-button",
        "bouton de barre d'outils (hover, active ; padding : marges en haut et en bas)",
    ),
    ("field", "champ de saisie, zone de texte"),
    ("list", "liste"),
    ("list-item", "élément de liste (états hover, selected)"),
    ("scrollbar", "gouttière de barre de défilement"),
    ("scrollbar-thumb", "curseur de barre de défilement"),
    ("scrollbar-arrow", "flèche de barre de défilement"),
    ("tooltip", "infobulle"),
    ("tab", "onglet (état selected)"),
    ("status-bar", "barre d'état"),
    ("progress", "barre de progression"),
    ("dialog", "boîte de dialogue"),
    (
        "dialog-title",
        "bandeau de titre d'une boîte dans la fenêtre",
    ),
    ("link", "lien"),
    ("modal", "toutes les modales : propriété mode"),
    ("modal-message", "modales qui informent"),
    ("modal-confirm", "modales qui demandent confirmation"),
    ("modal-prompt", "modales qui demandent une saisie"),
    ("cracotte-document", "Cracotte : page du document"),
    ("cracotte-title", "Cracotte : titre du document"),
    ("cracotte-heading-1", "Cracotte : titres de niveau 1 (et 5)"),
    ("cracotte-heading-2", "Cracotte : titres de niveau 2 (et 6)"),
    ("cracotte-heading-3", "Cracotte : titres de niveau 3"),
    ("cracotte-heading-4", "Cracotte : titres de niveau 4"),
    ("cracotte-checkbox", "Cracotte : case (selected : coche)"),
    (
        "cracotte-item",
        "Cracotte : texte d'une case (selected : cochée)",
    ),
    (
        "cracotte-progress-count",
        "Cracotte : avancement [1/3] (selected : complet)",
    ),
    (
        "cracotte-todo-keyword",
        "Cracotte : état À FAIRE d'un titre (selected : FAIT)",
    ),
    (
        "cracotte-priority",
        "Cracotte : dates d'un titre (prévu, échéance)",
    ),
    (
        "cracotte-priority-a",
        "Cracotte : pastille de la priorité A (fond, lettre)",
    ),
    (
        "cracotte-priority-b",
        "Cracotte : pastille de la priorité B (fond, lettre)",
    ),
    (
        "cracotte-priority-c",
        "Cracotte : pastille de la priorité C (fond, lettre)",
    ),
    (
        "cracotte-tag",
        "Cracotte : badges des étiquettes d'un titre (inactive : héritées)",
    ),
    ("cracotte-directive", "Cracotte : directives"),
    ("cracotte-link", "Cracotte : liens"),
    ("cracotte-code", "Cracotte : bloc de code (fond, texte)"),
    ("cracotte-code-keyword", "Cracotte : code, mots-clés"),
    (
        "cracotte-code-type",
        "Cracotte : code, types (et registres, variables $, clefs)",
    ),
    ("cracotte-code-string", "Cracotte : code, chaînes"),
    ("cracotte-code-comment", "Cracotte : code, commentaires"),
    (
        "cracotte-code-number",
        "Cracotte : code, nombres et constantes",
    ),
    (
        "cracotte-code-function",
        "Cracotte : code, fonctions et étiquettes",
    ),
    ("cracotte-cursor", "Cracotte : curseur"),
    ("cracotte-selection", "Cracotte : sélection"),
    (
        "cracotte-mode-line",
        "Cracotte : ligne de mode (inactive : zone sans le clavier)",
    ),
    ("cracotte-modal-open", "Cracotte : Ouvrir (modal-prompt)"),
    (
        "cracotte-modal-save-as",
        "Cracotte : Enregistrer sous (modal-prompt)",
    ),
    (
        "cracotte-modal-discard",
        "Cracotte : abandonner les modifications (modal-confirm)",
    ),
    (
        "cracotte-modal-overwrite",
        "Cracotte : remplacer un fichier (modal-confirm)",
    ),
    ("cracotte-modal-error", "Cracotte : erreur (modal-message)"),
    (
        "wasabi-terminal",
        "Wasabi : terminal (:selected ; couleurs --ansi-0 … --ansi-15, --terminal-cursor)",
    ),
    ("wasabi-modal-about", "Wasabi : À propos (modal-message)"),
    ("wasabi-modal-error", "Wasabi : erreur (modal-message)"),
    (
        "wasabi-modal-delete",
        "Wasabi : suppression (modal-confirm)",
    ),
    (
        "wasabi-modal-paste",
        "Wasabi : coller sur des noms déjà pris (modal-confirm)",
    ),
    (
        "wasabi-modal-empty-trash",
        "Wasabi : vider la corbeille (modal-confirm)",
    ),
    (
        "wasabi-modal-delete-branch",
        "Wasabi : suppression d'une branche Git (modal-confirm)",
    ),
    (
        "wasabi-modal-gitignore",
        "Wasabi : .wasabicfg et Git (modal-confirm)",
    ),
    (
        "wasabi-modal-new-folder",
        "Wasabi : nouveau dossier (modal-prompt)",
    ),
];

/// Marges d'un composant, comme en CSS : haut, droite, bas, gauche.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sides {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Sides {
    pub const fn symmetric(x: f32, y: f32) -> Self {
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }

    pub fn margin(self) -> Margin {
        let p = |v: f32| v.round().clamp(0.0, f32::from(i8::MAX)) as i8;
        Margin {
            left: p(self.left),
            right: p(self.right),
            top: p(self.top),
            bottom: p(self.bottom),
        }
    }

    pub fn vec2(self) -> egui::Vec2 {
        egui::vec2(self.left.max(self.right), self.top.max(self.bottom))
    }
}

/// Une couche de relief : arêtes du haut et de gauche, du bas et de droite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bevel {
    pub width: f32,
    pub top_left: Color32,
    pub bottom_right: Color32,
}

impl Bevel {
    /// Le même relief, inversé (en creux s'il était en saillie).
    pub fn inverted(self) -> Self {
        Self {
            top_left: self.bottom_right,
            bottom_right: self.top_left,
            ..self
        }
    }
}

/// À qui reviennent les coins haut-droit et bas-gauche d'un relief.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Corners {
    /// À l'arête haut-gauche (Motif, CDE).
    #[default]
    TopLeft,
    /// À l'arête bas-droite (Windows 95).
    BottomRight,
}

/// Forme d'une flèche (barre de défilement, sous-menu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowShape {
    /// Triangle plein en relief (Motif) : `background`, arêtes de `bevel`.
    Relief,
    /// Bouton carré (`background`, `bevel`, `border`) portant une petite
    /// flèche de la couleur `color`, décalée d'un pixel une fois enfoncé
    /// (Windows 95).
    Glyph,
}

/// Rendu d'une modale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalMode {
    /// Boîte d'egui dans la fenêtre.
    Web,
    /// Fenêtre du système à part.
    System,
}

/// Propriétés d'un composant ; `None` : non définie par le thème.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComponentStyle {
    pub background: Option<Color32>,
    /// Fond tramé : damier d'un pixel sur deux, de cette couleur et de
    /// `background`, fixé à l'écran.
    pub pattern: Option<Color32>,
    pub color: Option<Color32>,
    pub padding: Option<Sides>,
    pub margin: Option<Sides>,
    pub border: Option<(f32, Color32)>,
    pub radius: Option<f32>,
    /// Taille du texte, en points.
    pub font_size: Option<f32>,
    /// Couches de relief, de l'extérieur vers l'intérieur ; vide : aucun.
    pub bevels: Option<Vec<Bevel>>,
    /// `bevel-corners: top-left | bottom-right`.
    pub bevel_corners: Option<Corners>,
    /// `arrow-shape: relief | glyph`.
    pub arrow_shape: Option<ArrowShape>,
    pub mode: Option<ModalMode>,
}

impl ComponentStyle {
    /// `self`, complété par `base` là où il ne dit rien.
    pub fn or(self, base: &Self) -> Self {
        Self {
            background: self.background.or(base.background),
            pattern: self.pattern.or(base.pattern),
            color: self.color.or(base.color),
            padding: self.padding.or(base.padding),
            margin: self.margin.or(base.margin),
            border: self.border.or(base.border),
            radius: self.radius.or(base.radius),
            font_size: self.font_size.or(base.font_size),
            bevels: self.bevels.or_else(|| base.bevels.clone()),
            bevel_corners: self.bevel_corners.or(base.bevel_corners),
            arrow_shape: self.arrow_shape.or(base.arrow_shape),
            mode: self.mode.or(base.mode),
        }
    }

    pub fn bevels(&self) -> &[Bevel] {
        self.bevels.as_deref().unwrap_or(&[])
    }

    /// Épaisseur totale du relief.
    pub fn bevel_width(&self) -> f32 {
        self.bevels().iter().map(|b| b.width).sum()
    }
}

/// Un thème prêt à l'emploi : une variante et les feuilles qu'elle importe.
#[derive(Debug, Clone, Default)]
pub struct Theme {
    /// `famille/variante`, enregistré dans les préférences des applis.
    pub id: String,
    /// Nom de la famille (`@theme`).
    pub family: String,
    /// Nom de la variante (`@variant`).
    pub variant: String,
    styles: HashMap<(String, Option<String>), ComponentStyle>,
    variables: HashMap<String, String>,
    /// Ce qui a été ignoré en lisant le thème.
    pub problems: Vec<String>,
}

impl Theme {
    /// Réunit des feuilles déjà lues, dans l'ordre (importées d'abord).
    pub fn from_sheets(id: &str, sheets: &[Sheet]) -> Self {
        let mut theme = Self {
            id: id.to_owned(),
            ..Self::default()
        };
        for sheet in sheets {
            theme.problems.extend(sheet.problems.iter().cloned());
            if let Some(name) = &sheet.theme {
                theme.family.clone_from(name);
            }
            if let Some(name) = &sheet.variant {
                theme.variant.clone_from(name);
            }
            for rule in sheet
                .rules
                .iter()
                .filter(|r| r.selectors.iter().any(|s| s.component == ROOT))
            {
                for declaration in &rule.declarations {
                    match declaration.property.strip_prefix("--") {
                        Some(name) => {
                            theme
                                .variables
                                .insert(name.to_owned(), declaration.value.clone());
                        }
                        None => theme.problems.push(format!(
                            "{} : seules des variables (--nom) vont dans :root",
                            declaration.origin
                        )),
                    }
                }
            }
        }
        for sheet in sheets {
            for rule in &sheet.rules {
                for selector in rule.selectors.iter().filter(|s| s.component != ROOT) {
                    if !COMPONENTS.iter().any(|(c, _)| *c == selector.component) {
                        theme.problems.push(format!(
                            "{} : composant « {} » inconnu",
                            rule.declarations.first().map_or("?", |d| d.origin.as_str()),
                            selector.component
                        ));
                        continue;
                    }
                    let key = (selector.component.clone(), selector.state.clone());
                    for declaration in &rule.declarations {
                        let value = match theme.substitute(&declaration.value) {
                            Ok(value) => value,
                            Err(message) => {
                                theme
                                    .problems
                                    .push(format!("{} : {message}", declaration.origin));
                                continue;
                            }
                        };
                        let style = theme.styles.entry(key.clone()).or_default();
                        if let Err(message) = apply(style, &declaration.property, &value) {
                            theme
                                .problems
                                .push(format!("{} : {message}", declaration.origin));
                        }
                    }
                }
            }
        }
        theme
    }

    /// « CDE Classic », « Chicago 95 ».
    pub fn label(&self) -> String {
        match (self.family.is_empty(), self.variant.is_empty()) {
            (false, false) => format!("{} {}", self.family, self.variant),
            (false, true) => self.family.clone(),
            (true, false) => self.variant.clone(),
            (true, true) => self.id.clone(),
        }
    }

    /// Style d'un composant ; vide s'il n'est pas décrit.
    pub fn style(&self, component: &str) -> ComponentStyle {
        self.styles
            .get(&(component.to_owned(), None))
            .cloned()
            .unwrap_or_default()
    }

    /// Style d'un composant dans un état : l'état, puis le composant.
    pub fn state(&self, component: &str, state: &str) -> ComponentStyle {
        let base = self.style(component);
        match self
            .styles
            .get(&(component.to_owned(), Some(state.to_owned())))
        {
            Some(style) => style.clone().or(&base),
            None => base,
        }
    }

    /// Le composant est-il décrit (lui ou l'un de ses états) ?
    pub fn describes(&self, component: &str) -> bool {
        self.styles.keys().any(|(c, _)| c == component)
    }

    /// Couleur d'une variable (`--ansi-0` : `var_color("ansi-0")`).
    pub fn var_color(&self, name: &str) -> Option<Color32> {
        let value = self.substitute(self.variables.get(name)?).ok()?;
        parse_color(&value)
    }

    /// Mode d'une modale : la sienne, puis celle de sa famille
    /// (`modal-confirm`…), puis `modal`.
    pub fn modal_mode(&self, modal: &str, family: &str) -> Option<ModalMode> {
        [modal, family, "modal"]
            .iter()
            .find_map(|c| self.style(c).mode)
    }

    /// Remplace les `var(--nom)`, jusqu'à dix niveaux.
    fn substitute(&self, value: &str) -> Result<String, String> {
        let mut value = value.to_owned();
        for _ in 0..10 {
            let Some(start) = value.find("var(") else {
                return Ok(value);
            };
            let end = value[start..]
                .find(')')
                .map(|i| start + i)
                .ok_or("var( non fermé")?;
            let name = value[start + 4..end].trim();
            let name = name
                .strip_prefix("--")
                .ok_or(format!("« {name} » : var(--nom) attendu"))?;
            let replacement = self
                .variables
                .get(name)
                .ok_or(format!("variable --{name} inconnue"))?;
            value.replace_range(start..=end, replacement);
        }
        Err("variables qui se citent l'une l'autre".to_owned())
    }
}

/// Applique une déclaration (valeur déjà sans variables) à un style.
fn apply(style: &mut ComponentStyle, property: &str, value: &str) -> Result<(), String> {
    let color = |v: &str| parse_color(v).ok_or(format!("couleur « {v} » invalide"));
    match property {
        "background" => style.background = Some(color(value)?),
        "pattern" => {
            style.pattern = if value == "none" {
                None
            } else {
                Some(color(value)?)
            };
        }
        "arrow-shape" => {
            style.arrow_shape = Some(match value {
                "relief" => ArrowShape::Relief,
                "glyph" => ArrowShape::Glyph,
                _ => return Err(format!("arrow-shape « {value} » inconnu (relief ou glyph)")),
            });
        }
        "color" => style.color = Some(color(value)?),
        "padding" => style.padding = Some(parse_sides(value)?),
        "margin" => style.margin = Some(parse_sides(value)?),
        "radius" => style.radius = Some(parse_length(value)?),
        "font-size" => style.font_size = Some(parse_length(value)?),
        "border" => {
            style.border = if value == "none" {
                Some((0.0, Color32::TRANSPARENT))
            } else {
                let (width, c) = value
                    .split_once(char::is_whitespace)
                    .ok_or(format!("border « {value} » : largeur couleur attendues"))?;
                Some((parse_length(width)?, color(c.trim())?))
            };
        }
        "bevel" => {
            style.bevels = Some(if value == "none" {
                Vec::new()
            } else {
                value
                    .split(',')
                    .map(parse_bevel)
                    .collect::<Result<Vec<_>, _>>()?
            });
        }
        "bevel-width" | "bevel-top-left" | "bevel-bottom-right" => {
            let bevels = style.bevels.get_or_insert_with(Vec::new);
            if bevels.is_empty() {
                bevels.push(Bevel {
                    width: 1.0,
                    top_left: Color32::TRANSPARENT,
                    bottom_right: Color32::TRANSPARENT,
                });
            }
            let first = &mut bevels[0];
            match property {
                "bevel-width" => first.width = parse_length(value)?,
                "bevel-top-left" => first.top_left = color(value)?,
                _ => first.bottom_right = color(value)?,
            }
        }
        "bevel-corners" => {
            style.bevel_corners = Some(match value {
                "top-left" => Corners::TopLeft,
                "bottom-right" => Corners::BottomRight,
                _ => {
                    return Err(format!(
                        "bevel-corners « {value} » inconnu (top-left ou bottom-right)"
                    ));
                }
            });
        }
        "mode" => {
            style.mode = Some(match value {
                "web" => ModalMode::Web,
                "system" => ModalMode::System,
                _ => return Err(format!("mode « {value} » inconnu (web ou system)")),
            });
        }
        _ => return Err(format!("propriété « {property} » inconnue")),
    }
    Ok(())
}

fn parse_bevel(layer: &str) -> Result<Bevel, String> {
    let parts: Vec<&str> = layer.split_whitespace().collect();
    let [width, top_left, bottom_right] = parts[..] else {
        return Err(format!(
            "bevel « {} » : largeur haut-gauche bas-droite attendues",
            layer.trim()
        ));
    };
    let color = |v: &str| parse_color(v).ok_or(format!("couleur « {v} » invalide"));
    Ok(Bevel {
        width: parse_length(width)?,
        top_left: color(top_left)?,
        bottom_right: color(bottom_right)?,
    })
}

/// 1 à 4 longueurs, comme `padding` en CSS.
fn parse_sides(value: &str) -> Result<Sides, String> {
    let v = value
        .split_whitespace()
        .map(parse_length)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(match v[..] {
        [all] => Sides {
            top: all,
            right: all,
            bottom: all,
            left: all,
        },
        [y, x] => Sides::symmetric(x, y),
        [top, x, bottom] => Sides {
            top,
            right: x,
            bottom,
            left: x,
        },
        [top, right, bottom, left] => Sides {
            top,
            right,
            bottom,
            left,
        },
        _ => return Err(format!("« {value} » : 1 à 4 longueurs attendues")),
    })
}

/// `12px` ou `12`, positif.
pub fn parse_length(value: &str) -> Result<f32, String> {
    let number = value.strip_suffix("px").unwrap_or(value);
    match number.parse::<f32>() {
        Ok(n) if n.is_finite() && n >= 0.0 => Ok(n),
        _ => Err(format!("longueur « {value} » invalide")),
    }
}

/// `#rgb`, `#rrggbb`, `#rrggbbaa` ou `transparent`.
pub fn parse_color(value: &str) -> Option<Color32> {
    if value == "transparent" {
        return Some(Color32::TRANSPARENT);
    }
    let hex = value.strip_prefix('#')?;
    if !hex.is_ascii() {
        return None;
    }
    let byte = |s: &str| u8::from_str_radix(s, 16).ok();
    let (r, g, b, a) = match hex.len() {
        3 => {
            let d = |i: usize| byte(&hex[i..=i].repeat(2));
            (d(0)?, d(1)?, d(2)?, 255)
        }
        6 => (byte(&hex[0..2])?, byte(&hex[2..4])?, byte(&hex[4..6])?, 255),
        8 => (
            byte(&hex[0..2])?,
            byte(&hex[2..4])?,
            byte(&hex[4..6])?,
            byte(&hex[6..8])?,
        ),
        _ => return None,
    };
    Some(Color32::from_rgba_unmultiplied(r, g, b, a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css::parse;

    fn theme(sheets: &[&str]) -> Theme {
        let sheets: Vec<Sheet> = sheets.iter().map(|s| parse(s, "t.css")).collect();
        Theme::from_sheets("famille/variante", &sheets)
    }

    #[test]
    fn variables_cascade_and_states() {
        let t = theme(&[
            "@theme \"CDE\";\n:root { --face: #c4b4a8; --light: #ecE2da; }\n\
             button { background: var(--face); padding: 4px 10px; bevel: 2px var(--light) #6e625a; }\n\
             button:active { bevel: 2px #6e625a var(--light); }\nbutton { padding: 5px; }",
            "@variant \"Classic\";\n:root { --face: #ffffff; }",
        ]);
        assert!(t.problems.is_empty(), "{:?}", t.problems);
        assert_eq!(t.label(), "CDE Classic");
        let button = t.style("button");
        // La variante redéfinit la variable ; la dernière règle l'emporte.
        assert_eq!(button.background, Some(Color32::WHITE));
        assert_eq!(
            button.padding,
            Some(Sides {
                top: 5.0,
                right: 5.0,
                bottom: 5.0,
                left: 5.0
            })
        );
        let active = t.state("button", "active");
        assert_eq!(active.background, Some(Color32::WHITE), "hérité");
        assert_eq!(
            active.bevels()[0].top_left,
            Color32::from_rgb(0x6e, 0x62, 0x5a)
        );
        assert_eq!(active.bevel_width(), 2.0);
        assert_eq!(t.state("button", "hover"), button);
    }

    #[test]
    fn double_bevels_sides_and_modes() {
        let t = theme(&[
            "button { bevel: 1px #fff #0a0a0a, 1px #dfdfdf #808080; padding: 1px 2px 3px; }\n\
             modal { mode: web; }\nmodal-confirm { mode: system; }\ncracotte-modal-error { mode: system; }",
        ]);
        assert!(t.problems.is_empty(), "{:?}", t.problems);
        let b = t.style("button");
        assert_eq!(b.bevels().len(), 2);
        assert_eq!(
            b.bevels()[1].bottom_right,
            Color32::from_rgb(0x80, 0x80, 0x80)
        );
        assert_eq!(b.padding.unwrap().left, 2.0);
        assert_eq!(b.padding.unwrap().bottom, 3.0);
        assert_eq!(
            t.modal_mode("cracotte-modal-discard", "modal-confirm"),
            Some(ModalMode::System)
        );
        assert_eq!(
            t.modal_mode("cracotte-modal-open", "modal-prompt"),
            Some(ModalMode::Web)
        );
        assert_eq!(
            t.modal_mode("cracotte-modal-error", "modal-message"),
            Some(ModalMode::System)
        );
        assert_eq!(theme(&[""]).modal_mode("x", "y"), None);
    }

    #[test]
    fn bad_values_are_reported_and_skipped() {
        let t = theme(&[":root { --a: var(--b); --b: var(--a); face: #fff; }\n\
             button { background: bleu; padding: 1 2 3 4 5; mode: popup; bevel: 2px #fff; frob: 1; color: var(--a); }\n\
             gadget { color: #000; }"]);
        assert_eq!(t.problems.len(), 8, "{:?}", t.problems);
        assert_eq!(t.style("button"), ComponentStyle::default());
    }

    #[test]
    fn colors_and_lengths() {
        assert_eq!(
            parse_color("#abc"),
            Some(Color32::from_rgb(0xaa, 0xbb, 0xcc))
        );
        assert_eq!(parse_color("#00000080").unwrap().a(), 0x80);
        for bad in ["", "#", "abc", "#12345", "#gggggg", "#éé"] {
            assert_eq!(parse_color(bad), None, "{bad}");
        }
        assert_eq!(parse_length("12px"), Ok(12.0));
        assert!(parse_length("-1").is_err());
    }
}
