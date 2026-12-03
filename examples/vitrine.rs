//! Vitrine : chaque composant d'un thème tartan, dans ses états, dessiné
//! d'après le thème seul (rien n'est fonctionnel). Sert d'aperçu des thèmes
//! (captures du README) et de contrôle quand on écrit une feuille.
//!
//! ```bash
//! cargo run --example vitrine -- cde/classic   # thèmes de themes/
//! cargo run --example vitrine -- chicago/95 ~/.local/share/tartan
//! ```

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, CentralPanel, Color32, FontId, Frame, Painter, Pos2, Rect, Stroke, pos2, vec2,
};
use tartan::{ArrowShape, Catalog, ComponentStyle, Direction, ModalMode, Sides, Theme};

const WIDTH: f32 = 1240.0;
const HEIGHT: f32 = 720.0;
const TEXT: f32 = 14.0;

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let id = args.next().unwrap_or_else(|| "cde/classic".to_owned());
    let root = args.next().map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes"),
        PathBuf::from,
    );
    let catalog = Catalog::in_roots(&[root]);
    let Some(theme) = catalog.get(&id) else {
        let ids: Vec<&str> = catalog.themes().iter().map(|t| t.id.as_str()).collect();
        eprintln!("thème « {id} » introuvable ; thèmes : {}", ids.join(", "));
        std::process::exit(2);
    };
    for problem in &theme.problems {
        eprintln!("{} : {problem}", theme.id);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("Tartan — {}", theme.label()))
            .with_inner_size([WIDTH, HEIGHT])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "tartan-vitrine",
        options,
        Box::new(move |cc| {
            tartan::install(&cc.egui_ctx, Some(theme.clone()));
            Ok(Box::new(Vitrine { theme }))
        }),
    )
}

struct Vitrine {
    theme: Arc<Theme>,
}

impl eframe::App for Vitrine {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let kit = Kit {
                theme: &self.theme,
                painter: ui.painter().clone(),
            };
            kit.window(ui.max_rect());
        });
    }
}

/// De quoi dessiner : le thème et le pinceau.
struct Kit<'a> {
    theme: &'a Theme,
    painter: Painter,
}

impl Kit<'_> {
    fn style(&self, component: &str) -> ComponentStyle {
        self.theme.style(component)
    }

    fn state(&self, component: &str, state: &str) -> ComponentStyle {
        self.theme.state(component, state)
    }

    fn panel(&self) -> Color32 {
        self.style("panel").background.unwrap_or(Color32::GRAY)
    }

    fn ink(&self) -> Color32 {
        self.style("window").color.unwrap_or(Color32::BLACK)
    }

    fn weak(&self) -> Color32 {
        self.state("window", "disabled")
            .color
            .unwrap_or_else(|| self.ink().gamma_multiply(0.5))
    }

    /// Fond (tramé s'il le faut), contour et relief d'un composant.
    fn boxed(&self, rect: Rect, style: &ComponentStyle, fill: Color32) {
        let mut inner = rect;
        if let Some((width, color)) = style.border.filter(|(w, _)| *w > 0.0) {
            self.painter.rect_filled(rect, 0.0, color);
            inner = rect.shrink(width);
        }
        tartan::background(&self.painter, inner, style, fill);
        tartan::component_bevel(&self.painter, rect, style);
    }

    fn text(&self, pos: Pos2, align: Align2, text: &str, color: Color32) -> Rect {
        self.painter
            .text(pos, align, text, FontId::proportional(TEXT), color)
    }

    fn text_width(&self, text: &str) -> f32 {
        self.painter
            .layout_no_wrap(text.to_owned(), FontId::proportional(TEXT), Color32::BLACK)
            .size()
            .x
    }

    /// Titre d'une partie de la vitrine.
    fn caption(&self, pos: Pos2, text: &str) {
        self.text(pos, Align2::LEFT_TOP, text, self.weak());
    }

    fn window(&self, rect: Rect) {
        self.painter.rect_filled(rect, 0.0, self.panel());
        let bar = self.menu_bar(rect);
        // Trois colonnes : la première laisse la place au menu déroulé.
        let (a, b, c) = (rect.left() + 16.0, rect.left() + 330.0, rect.left() + 790.0);
        let tools = self.toolbar(pos2(b - 4.0, bar.bottom()), rect.width());
        let status = self.status_bar(rect);
        let top = tools.bottom() + 12.0;
        let bottom = status.top() - 12.0;
        self.column_a(Rect::from_min_max(
            pos2(a, top + 150.0),
            pos2(b - 24.0, bottom),
        ));
        self.column_b(Rect::from_min_max(pos2(b, top), pos2(c - 24.0, bottom)));
        self.right_column(Rect::from_min_max(
            pos2(c, top),
            pos2(rect.right() - 16.0, bottom),
        ));
        // Le menu ouvert, par-dessus le reste.
        self.open_menu(bar);
    }

    /// Barre de menus ; « Édition » est ouvert.
    fn menu_bar(&self, window: Rect) -> Rect {
        let style = self.style("menu-bar");
        let pad = sides(&style, 6.0, 3.0);
        let height = TEXT + 10.0 + pad.top + pad.bottom;
        let bar = Rect::from_min_size(window.min, vec2(window.width(), height));
        self.boxed(bar, &style, self.panel());
        let item = self.style("menu-bar-item");
        let item_pad = sides(&item, 8.0, 3.0);
        let open = self.state("menu-bar-item", "open");
        let ink = style.color.unwrap_or(self.ink());
        let mut x = bar.left() + pad.left;
        for (i, label) in ["Fichier", "Édition", "Affichage", "Aide"]
            .into_iter()
            .enumerate()
        {
            let width = self.text_width(label) + item_pad.left + item_pad.right;
            let rect = Rect::from_min_max(
                pos2(x, bar.top() + pad.top),
                pos2(x + width, bar.bottom() - pad.bottom),
            );
            let color = if i == 1 {
                self.boxed(rect, &open, style.background.unwrap_or(self.panel()));
                open.color.unwrap_or(ink)
            } else {
                ink
            };
            self.text(rect.center(), Align2::CENTER_CENTER, label, color);
            x += width;
        }
        bar
    }

    /// Menu « Édition » déroulé : entrées au repos, survolée, inactive,
    /// séparateur, sous-menu.
    fn open_menu(&self, bar: Rect) {
        let menu = self.style("menu");
        let pad = sides(&menu, 3.0, 3.0);
        let item = self.style("menu-item");
        let item_pad = sides(&item, 8.0, 3.0);
        let hover = self.state("menu-item", "hover");
        let fill = menu.background.unwrap_or(self.panel());
        let ink = menu.color.unwrap_or(self.ink());
        let row = TEXT + 6.0 + item_pad.top + item_pad.bottom;
        let width = 230.0;
        let left = bar.left() + 70.0;
        let entries = [
            ("Couper", "Ctrl+X", 0),
            ("Copier", "Ctrl+C", 1),
            ("Coller", "Ctrl+V", 2),
            ("", "", 3),
            ("Titre", "", 4),
            ("Paragraphe", "", 4),
        ];
        let rows: f32 = entries
            .iter()
            .map(|e| if e.2 == 3 { 8.0 } else { row })
            .sum();
        let frame = Rect::from_min_size(
            pos2(left, bar.bottom()),
            vec2(width, rows + pad.top + pad.bottom),
        );
        self.boxed(frame, &menu, fill);
        let mut y = frame.top() + pad.top;
        for (label, shortcut, kind) in entries {
            if kind == 3 {
                self.separator(frame.left() + pad.left, frame.right() - pad.right, y + 4.0);
                y += 8.0;
                continue;
            }
            let rect = Rect::from_min_max(
                pos2(frame.left() + pad.left, y),
                pos2(frame.right() - pad.right, y + row),
            );
            let (color, back) = match kind {
                1 => {
                    self.boxed(rect, &hover, fill);
                    (hover.color.unwrap_or(ink), hover.background.unwrap_or(fill))
                }
                2 => (self.weak(), fill),
                _ => (ink, fill),
            };
            self.text(
                pos2(rect.left() + item_pad.left, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                color,
            );
            if !shortcut.is_empty() {
                self.text(
                    pos2(rect.right() - item_pad.right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    shortcut,
                    color,
                );
            }
            if kind == 4 {
                self.submenu_arrow(rect, back, color);
            }
            y += row;
        }
    }

    fn separator(&self, left: f32, right: f32, y: f32) {
        let style = self.style("menu-separator");
        let y = y.round();
        match style.bevels().first() {
            Some(layer) => {
                let line = |y: f32, color| {
                    self.painter.rect_filled(
                        Rect::from_min_max(pos2(left, y), pos2(right, y + 1.0)),
                        0.0,
                        color,
                    );
                };
                line(y - 1.0, layer.top_left);
                line(y, layer.bottom_right);
            }
            None => {
                self.painter
                    .hline(left..=right, y, Stroke::new(1.0, self.weak()));
            }
        }
    }

    /// Flèche de sous-menu : celle du thème (`menu-arrow`), sinon un ▶.
    fn submenu_arrow(&self, row: Rect, fill: Color32, color: Color32) {
        let style = self.style("menu-arrow");
        let arrow =
            Rect::from_center_size(pos2(row.right() - 12.0, row.center().y), vec2(11.0, 11.0));
        if style == ComponentStyle::default() {
            triangle(&self.painter, arrow.center(), Direction::Right, color);
        } else {
            tartan::arrow(&self.painter, arrow, Direction::Right, &style, fill, color);
        }
    }

    /// Barre d'outils : boutons au repos, survolé, enfoncé.
    fn toolbar(&self, at: Pos2, width: f32) -> Rect {
        let base = self.style("toolbar-button");
        let pad = sides(&base, 0.0, 0.0);
        let height = 40.0 + pad.top + pad.bottom;
        let bar = Rect::from_min_size(at, vec2(width, height + 8.0));
        let mut x = at.x + 4.0;
        for (label, state) in [
            ("Repos", None),
            ("Survolé", Some("hover")),
            ("Enfoncé", Some("active")),
        ] {
            let style = state.map_or_else(|| base.clone(), |s| self.state("toolbar-button", s));
            let rect = Rect::from_min_size(pos2(x, at.y + 4.0), vec2(72.0, height));
            if style.background.is_some() || !style.bevels().is_empty() {
                self.boxed(rect, &style, self.panel());
            }
            let shift = if state == Some("active") {
                vec2(1.0, 1.0)
            } else {
                vec2(0.0, 0.0)
            };
            let icon = Rect::from_center_size(
                pos2(rect.center().x, rect.top() + pad.top + 13.0) + shift,
                vec2(16.0, 16.0),
            );
            self.painter.rect_filled(icon, 2.0, self.accent());
            self.text(
                pos2(rect.center().x, rect.bottom() - pad.bottom - 4.0) + shift,
                Align2::CENTER_BOTTOM,
                label,
                self.ink(),
            );
            x += 76.0;
        }
        bar
    }

    fn accent(&self) -> Color32 {
        self.style("progress")
            .color
            .or(self.state("list-item", "selected").background)
            .unwrap_or(Color32::from_rgb(0x30, 0x60, 0xa0))
    }

    fn status_bar(&self, window: Rect) -> Rect {
        let style = self.style("status-bar");
        let pad = sides(&style, 6.0, 3.0);
        let height = TEXT + 6.0 + pad.top + pad.bottom;
        let rect = Rect::from_min_max(pos2(window.left(), window.bottom() - height), window.max);
        self.boxed(rect, &style, self.panel());
        self.text(
            pos2(rect.left() + pad.left, rect.center().y),
            Align2::LEFT_CENTER,
            &format!("Thème {} ({})", self.theme.label(), self.theme.id),
            style.color.unwrap_or(self.ink()),
        );
        rect
    }

    /// Sous le menu déroulé : champ, barre horizontale, progression, lien,
    /// infobulle.
    fn column_a(&self, area: Rect) {
        let mut y = area.top();
        let x = area.left();
        let width = area.width();
        self.caption(pos2(x, y), "Champ de saisie");
        y += 22.0;
        let field = self.style("field");
        let rect = Rect::from_min_size(pos2(x, y), vec2(width, 26.0));
        self.boxed(rect, &field, Color32::WHITE);
        let end = self.text(
            pos2(rect.left() + 6.0, rect.center().y),
            Align2::LEFT_CENTER,
            "Texte saisi",
            field.color.unwrap_or(self.ink()),
        );
        self.painter.vline(
            end.right() + 2.0,
            (rect.top() + 5.0)..=(rect.bottom() - 5.0),
            Stroke::new(1.0, field.color.unwrap_or(self.ink())),
        );
        y += 40.0;

        self.caption(pos2(x, y), "Barre horizontale, fond et flèche maintenus");
        y += 22.0;
        let bar = Rect::from_min_size(pos2(x, y), vec2(width, 16.0));
        self.scrollbar(bar, 0, 0.55, 0.3, true);
        y += 30.0;

        self.caption(pos2(x, y), "Progression, lien, infobulle");
        y += 22.0;
        self.progress(
            Rect::from_min_size(pos2(x, y), vec2(width - 80.0, 18.0)),
            0.6,
        );
        let link = self.style("link").color.unwrap_or(Color32::BLUE);
        let r = self.text(
            pos2(x + width - 64.0, y + 9.0),
            Align2::LEFT_CENTER,
            "Un lien",
            link,
        );
        self.painter
            .hline(r.x_range(), r.bottom(), Stroke::new(1.0, link));
        y += 28.0;
        self.tooltip(pos2(x + 20.0, y), "Ouvre le dossier parent");
    }

    /// Boutons, liste, onglets.
    fn column_b(&self, area: Rect) {
        let mut y = area.top();
        let x = area.left();

        self.caption(pos2(x, y), "Boutons : repos, survolé, enfoncé, inactif");
        y += 22.0;
        let mut bx = x;
        for (label, state) in [
            ("Repos", None),
            ("Survolé", Some("hover")),
            ("Enfoncé", Some("active")),
            ("Inactif", Some("disabled")),
        ] {
            let style = state.map_or_else(|| self.style("button"), |s| self.state("button", s));
            let pad = sides(&style, 10.0, 4.0);
            let size = vec2(
                self.text_width(label) + pad.left + pad.right,
                TEXT + 6.0 + pad.top + pad.bottom,
            );
            let rect = Rect::from_min_size(pos2(bx, y), size.max(vec2(90.0, 0.0)));
            self.boxed(rect, &style, self.panel());
            let color = if state == Some("disabled") {
                self.weak()
            } else {
                style.color.unwrap_or(self.ink())
            };
            self.text(rect.center(), Align2::CENTER_CENTER, label, color);
            bx = rect.right() + 8.0;
        }
        y += 44.0;

        self.caption(pos2(x, y), "Liste, élément choisi, barre de défilement");
        y += 22.0;
        let list = Rect::from_min_size(pos2(x, y), vec2(area.width(), 120.0));
        self.list(list);
        y += 132.0;

        self.caption(pos2(x, y), "Onglets");
        y += 22.0;
        self.tabs(Rect::from_min_max(
            pos2(x, y),
            pos2(area.right(), area.bottom()),
        ));
    }

    fn list(&self, rect: Rect) {
        let list = self.style("list");
        let field = self.style("field");
        let fill = list
            .background
            .or(field.background)
            .unwrap_or(Color32::WHITE);
        self.boxed(rect, &field, fill);
        let inset = field.bevel_width();
        let bar_width = 16.0;
        let inner = rect.shrink(inset);
        let selected = self.state("list-item", "selected");
        let ink = field.color.unwrap_or(self.ink());
        for (i, label) in ["Documents", "Images", "Musique", "Projets", "Vidéos"]
            .into_iter()
            .enumerate()
        {
            let row = Rect::from_min_size(
                pos2(inner.left(), inner.top() + 2.0 + i as f32 * 22.0),
                vec2(inner.width() - bar_width, 22.0),
            );
            let color = if i == 1 {
                self.painter.rect_filled(
                    row.shrink2(vec2(2.0, 1.0)),
                    0.0,
                    selected.background.unwrap_or(self.accent()),
                );
                selected.color.unwrap_or(Color32::WHITE)
            } else {
                ink
            };
            self.text(
                pos2(row.left() + 8.0, row.center().y),
                Align2::LEFT_CENTER,
                label,
                color,
            );
        }
        let bar = Rect::from_min_max(pos2(inner.right() - bar_width, inner.top()), inner.max);
        self.scrollbar(bar, 1, 0.0, 0.45, false);
    }

    /// Barre de défilement le long de `axis` (0 horizontale, 1 verticale) ;
    /// `held` : fond maintenu derrière le curseur et flèche du bout enfoncée.
    fn scrollbar(&self, rect: Rect, axis: usize, start: f32, length: f32, held: bool) {
        let gutter = self.style("scrollbar");
        tartan::background(&self.painter, rect, &gutter, self.panel());
        tartan::component_bevel(&self.painter, rect, &gutter);
        let inset = gutter.bevel_width();
        let thickness = if axis == 0 {
            rect.height()
        } else {
            rect.width()
        };
        let (lo, hi) = if axis == 0 {
            (rect.left(), rect.right())
        } else {
            (rect.top(), rect.bottom())
        };
        let span = |a: f32, b: f32| {
            if axis == 0 {
                Rect::from_x_y_ranges(a..=b, rect.y_range()).shrink2(vec2(0.0, inset))
            } else {
                Rect::from_x_y_ranges(rect.x_range(), a..=b).shrink2(vec2(inset, 0.0))
            }
        };
        let track = (lo + thickness, hi - thickness);
        let room = track.1 - track.0;
        let thumb = (
            track.0 + room * start,
            track.0 + room * (start + length).min(1.0),
        );
        if held {
            let style = self.state("scrollbar", "active");
            tartan::background(&self.painter, span(thumb.1, track.1), &style, self.panel());
        }
        let thumb_style = self.style("scrollbar-thumb");
        self.boxed(span(thumb.0, thumb.1), &thumb_style, self.panel());
        let directions = if axis == 0 {
            [Direction::Left, Direction::Right]
        } else {
            [Direction::Up, Direction::Down]
        };
        for (i, direction) in directions.into_iter().enumerate() {
            let pressed = held && i == 1;
            let style = if pressed {
                self.state("scrollbar-arrow", "active")
            } else {
                self.style("scrollbar-arrow")
            };
            let button = if i == 0 {
                span(lo, lo + thickness)
            } else {
                span(hi - thickness, hi)
            };
            let mut glyph = button;
            if style.arrow_shape == Some(ArrowShape::Glyph) {
                self.boxed(button, &style, self.panel());
                if pressed {
                    glyph = button.translate(vec2(1.0, 1.0));
                }
            } else {
                glyph = button.shrink(inset.min(1.0));
            }
            tartan::arrow(
                &self.painter,
                glyph,
                direction,
                &style,
                self.panel(),
                self.ink(),
            );
        }
    }

    fn progress(&self, rect: Rect, fraction: f32) {
        let style = self.style("progress");
        self.boxed(rect, &style, self.panel());
        let inner = rect.shrink(style.bevel_width() + 1.0);
        let block = 8.0;
        let count = ((inner.width() + 2.0) / (block + 2.0)).floor() as usize;
        let lit = (count as f32 * fraction).round() as usize;
        for i in 0..lit {
            let left = inner.left() + i as f32 * (block + 2.0);
            self.painter.rect_filled(
                Rect::from_min_size(pos2(left, inner.top()), vec2(block, inner.height())),
                0.0,
                self.accent(),
            );
        }
    }

    fn tooltip(&self, at: Pos2, text: &str) {
        let style = self.style("tooltip");
        let pad = sides(&style, 4.0, 2.0);
        let size = vec2(
            self.text_width(text) + pad.left + pad.right,
            TEXT + 4.0 + pad.top + pad.bottom,
        );
        let rect = Rect::from_min_size(at, size);
        let fill = style.background.unwrap_or(Color32::from_gray(250));
        match style.border {
            Some(_) => self.boxed(rect, &style, fill),
            None => {
                self.painter.rect_filled(rect, 4.0, fill);
                self.painter.rect_stroke(
                    rect,
                    4.0,
                    Stroke::new(1.0, self.weak()),
                    egui::StrokeKind::Inside,
                );
            }
        }
        self.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            style.color.unwrap_or(Color32::BLACK),
        );
    }

    fn tabs(&self, area: Rect) {
        let tab = self.style("tab");
        let page = Rect::from_min_max(pos2(area.left(), area.top() + 26.0), area.max);
        self.boxed(page, &tab, self.panel());
        let mut x = area.left() + 2.0;
        for (i, label) in ["Thème", "Affichage", "Éditeur"].into_iter().enumerate() {
            let selected = i == 0;
            let style = if selected {
                self.state("tab", "selected")
            } else {
                tab.clone()
            };
            let lift = if selected { 0.0 } else { 3.0 };
            let rect = Rect::from_min_max(
                pos2(x, area.top() + lift),
                pos2(
                    x + self.text_width(label) + 20.0,
                    page.top() + if selected { 2.0 } else { 0.0 },
                ),
            );
            self.boxed(rect, &style, self.panel());
            if selected {
                // Ouvert sur la page.
                self.painter.rect_filled(
                    Rect::from_min_max(
                        pos2(rect.left() + 2.0, page.top() - 1.0),
                        pos2(rect.right() - 2.0, page.top() + 2.0),
                    ),
                    0.0,
                    style.background.unwrap_or(self.panel()),
                );
            }
            self.text(rect.center(), Align2::CENTER_CENTER, label, self.ink());
            x = rect.right();
        }
        self.text(
            page.min + vec2(14.0, 14.0),
            Align2::LEFT_TOP,
            "Contenu de l'onglet.",
            self.ink(),
        );
    }

    fn right_column(&self, area: Rect) {
        let mut y = area.top();
        let x = area.left();
        let mode = |m: Option<ModalMode>| match m {
            Some(ModalMode::System) => "fenêtre du système à part",
            _ => "dans la fenêtre",
        };
        self.caption(
            pos2(x, y),
            &format!(
                "Boîte de dialogue ({})",
                mode(self.theme.modal_mode("modal-confirm", "modal-confirm"))
            ),
        );
        y += 22.0;
        let dialog = Rect::from_min_size(pos2(x, y), vec2(area.width(), 118.0));
        self.dialog(dialog);
        y = dialog.bottom() + 14.0;

        self.caption(pos2(x, y), "Cracotte : document et lignes de mode");
        y += 22.0;
        let document = Rect::from_min_size(pos2(x, y), vec2(area.width(), 272.0));
        self.document(document);
        y = document.bottom() + 14.0;

        self.caption(pos2(x, y), "Wasabi : terminal");
        y += 22.0;
        self.terminal(Rect::from_min_max(
            pos2(x, y),
            pos2(area.right(), area.bottom()),
        ));
    }

    fn dialog(&self, rect: Rect) {
        let mut style = self.style("dialog");
        let mut title = self.style("dialog-title");
        // Fenêtre du système à part (`mode: system`) : le gestionnaire de
        // fenêtres l'encadre ; ici, cadre et barre de titre à sa façon
        // (relief des boutons, couleurs de la sélection).
        let system =
            self.theme.modal_mode("modal-confirm", "modal-confirm") == Some(ModalMode::System);
        if system {
            style = self.style("button");
            style.padding = Some(Sides::symmetric(3.0, 3.0));
            style.background = Some(self.panel());
            let selected = self.state("list-item", "selected");
            title = ComponentStyle {
                background: selected.background,
                color: selected.color,
                ..ComponentStyle::default()
            };
        }
        let fill = style.background.unwrap_or(self.panel());
        self.boxed(rect, &style, fill);
        let pad = sides(&style, 3.0, 3.0);
        let inner = Rect::from_min_max(
            rect.min + vec2(pad.left, pad.top),
            rect.max - vec2(pad.right, pad.bottom),
        );
        let strip = Rect::from_min_size(inner.min, vec2(inner.width(), 24.0));
        let ink = style.color.unwrap_or(self.ink());
        if title == ComponentStyle::default() {
            self.text(
                strip.left_center() + vec2(6.0, 0.0),
                Align2::LEFT_CENTER,
                "Modifications",
                ink,
            );
        } else {
            self.boxed(strip, &title, fill);
            self.text(
                strip.center(),
                Align2::CENTER_CENTER,
                "Modifications non enregistrées",
                title.color.unwrap_or(ink),
            );
        }
        self.text(
            pos2(inner.left() + 10.0, strip.bottom() + 18.0),
            Align2::LEFT_CENTER,
            "Enregistrer avant de fermer ?",
            ink,
        );
        let button = self.style("dialog-button").or(&self.style("button"));
        let pad = sides(&button, 10.0, 4.0);
        let mut bx = inner.left() + 10.0;
        for label in ["Enregistrer", "Abandonner", "Annuler"] {
            let size = vec2(
                (self.text_width(label) + pad.left + pad.right).max(80.0),
                TEXT + 6.0 + pad.top + pad.bottom,
            );
            let b = Rect::from_min_size(pos2(bx, inner.bottom() - size.y - 6.0), size);
            self.boxed(b, &button, self.panel());
            self.text(
                b.center(),
                Align2::CENTER_CENTER,
                label,
                button.color.unwrap_or(self.ink()),
            );
            bx = b.right() + 8.0;
        }
    }

    fn document(&self, rect: Rect) {
        let page = self.style("cracotte-document");
        let line = self.style("cracotte-mode-line");
        let line_pad = sides(&line, 6.0, 3.0);
        let line_height = TEXT + 4.0 + line_pad.top + line_pad.bottom;
        let text_area = Rect::from_min_max(
            rect.min,
            pos2(rect.right(), rect.bottom() - 2.0 * line_height),
        );
        self.painter
            .rect_filled(text_area, 0.0, page.background.unwrap_or(Color32::WHITE));
        let ink = page.color.unwrap_or(self.ink());
        let color = |c: &str, or: Color32| self.style(c).color.unwrap_or(or);
        let pad = sides(&page, 22.0, 16.0).min(12.0);
        let mut y = text_area.top() + pad.top;
        let x = text_area.left() + pad.left;
        let big = |y: f32, text: &str, size: f32, color: Color32| {
            self.painter.text(
                pos2(x, y),
                Align2::LEFT_TOP,
                text,
                FontId::proportional(size),
                color,
            )
        };
        big(y, "Titre du document", 22.0, color("cracotte-title", ink));
        y += 30.0;
        for level in 1..=4 {
            let c = color(&format!("cracotte-heading-{level}"), ink);
            triangle(&self.painter, pos2(x + 6.0, y + 11.0), Direction::Down, c);
            let size = 18.0 - level as f32 * 1.5;
            self.painter.text(
                pos2(x + 18.0, y),
                Align2::LEFT_TOP,
                format!("Titre {level}"),
                FontId::proportional(size),
                c,
            );
            if level == 1 {
                let count = self.style("cracotte-progress-count").color.unwrap_or(ink);
                self.text(
                    pos2(text_area.right() - 14.0, y + 2.0),
                    Align2::RIGHT_TOP,
                    "[1/2]",
                    count,
                );
            }
            y += 21.0;
        }
        // Cases : cochée (texte estompé, barré), à faire.
        let check = self.style("cracotte-checkbox");
        let done = self.state("cracotte-checkbox", "selected");
        let done_text = self
            .state("cracotte-item", "selected")
            .color
            .unwrap_or(self.weak());
        for (i, label) in ["Tâche terminée", "Tâche à faire"].into_iter().enumerate() {
            let square = Rect::from_min_size(pos2(x, y + 3.0), vec2(11.0, 11.0));
            self.painter.rect_stroke(
                square,
                0.0,
                Stroke::new(1.0, check.color.unwrap_or(ink)),
                egui::StrokeKind::Inside,
            );
            let text_color = if i == 0 {
                let mark = done.color.unwrap_or(ink);
                self.painter.line_segment(
                    [
                        square.left_center() + vec2(2.0, 0.0),
                        square.center_bottom() - vec2(0.0, 2.0),
                    ],
                    Stroke::new(2.0, mark),
                );
                self.painter.line_segment(
                    [
                        square.center_bottom() - vec2(0.0, 2.0),
                        square.right_top() + vec2(-1.0, 2.0),
                    ],
                    Stroke::new(2.0, mark),
                );
                done_text
            } else {
                ink
            };
            let r = self.text(pos2(x + 18.0, y), Align2::LEFT_TOP, label, text_color);
            if i == 0 {
                self.painter
                    .hline(r.x_range(), r.center().y, Stroke::new(1.0, text_color));
            }
            y += 20.0;
        }
        // Texte : lien, sélection, curseur, directive.
        let r = self.text(pos2(x, y), Align2::LEFT_TOP, "Un ", ink);
        let link = color("cracotte-link", ink);
        let l = self.text(r.right_top(), Align2::LEFT_TOP, "lien", link);
        self.painter
            .hline(l.x_range(), l.bottom(), Stroke::new(1.0, link));
        let r = self.text(l.right_top(), Align2::LEFT_TOP, ", du ", ink);
        let width = self.text_width("texte choisi");
        let selection = Rect::from_min_size(r.right_top(), vec2(width, r.height()));
        self.painter.rect_filled(
            selection,
            0.0,
            self.style("cracotte-selection")
                .background
                .unwrap_or(Color32::LIGHT_BLUE),
        );
        let s = self.text(selection.min, Align2::LEFT_TOP, "texte choisi", ink);
        let cursor = Rect::from_min_size(s.right_top() + vec2(2.0, 0.0), vec2(8.0, s.height()));
        self.painter.rect_filled(
            cursor,
            0.0,
            self.style("cracotte-cursor").background.unwrap_or(ink),
        );
        y += 22.0;
        self.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            "@title Directive",
            color("cracotte-directive", ink),
        );

        // Lignes de mode : zone qui a le clavier, puis l'autre.
        for (i, state) in [None, Some("inactive")].into_iter().enumerate() {
            let style = state.map_or_else(|| line.clone(), |s| self.state("cracotte-mode-line", s));
            let r = Rect::from_min_size(
                pos2(rect.left(), text_area.bottom() + i as f32 * line_height),
                vec2(rect.width(), line_height),
            );
            self.boxed(r, &style, self.panel());
            let label = if i == 0 {
                "--  notes.crac        Top  L4    (Cracotte)"
            } else {
                "%%  *Aide*            Top  L1    (Aide)"
            };
            self.painter.text(
                pos2(r.left() + line_pad.left, r.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::monospace(13.0),
                style.color.unwrap_or(ink),
            );
        }
    }

    fn terminal(&self, rect: Rect) {
        let style = self.style("wasabi-terminal");
        let selected = self.state("wasabi-terminal", "selected");
        // Sans `wasabi-terminal`, Wasabi prend les couleurs des champs.
        let field = self.style("field");
        let background = style
            .background
            .or(field.background)
            .unwrap_or(Color32::BLACK);
        let ink = style.color.or(field.color).unwrap_or(self.ink());
        self.painter.rect_filled(rect, 0.0, background);
        let font = FontId::monospace(13.0);
        let ansi = |n: usize| self.theme.var_color(&format!("ansi-{n}")).unwrap_or(ink);
        let put = |pos: &mut Pos2, text: &str, color: Color32, back: Option<Color32>| {
            let galley = self
                .painter
                .layout_no_wrap(text.to_owned(), font.clone(), color);
            if let Some(back) = back {
                self.painter
                    .rect_filled(Rect::from_min_size(*pos, galley.size()), 0.0, back);
            }
            let width = galley.size().x;
            self.painter.galley(*pos, galley, color);
            pos.x += width;
        };
        let mut pos = rect.min + vec2(8.0, 6.0);
        put(&mut pos, "alice@wasabi", ansi(2), None);
        put(&mut pos, ":", ink, None);
        put(&mut pos, "~/Projets", ansi(4), None);
        put(&mut pos, "$ ls --color", ink, None);
        pos = pos2(rect.left() + 8.0, pos.y + 18.0);
        put(&mut pos, "Cargo.toml  ", ink, None);
        put(&mut pos, "src/  ", ansi(12), None);
        put(&mut pos, "cible.sh  ", ansi(10), None);
        put(
            &mut pos,
            "sélection",
            selected.color.unwrap_or(background),
            selected.background,
        );
        pos = pos2(rect.left() + 8.0, pos.y + 22.0);
        if self.theme.var_color("ansi-0").is_none() {
            put(&mut pos, "(couleurs ANSI de Wasabi par défaut)", ink, None);
            return;
        }
        for n in 0..16 {
            let swatch = Rect::from_min_size(pos + vec2(n as f32 * 26.0, 0.0), vec2(22.0, 14.0));
            if swatch.right() > rect.right() - 4.0 {
                break;
            }
            self.painter.rect_filled(swatch, 0.0, ansi(n));
        }
    }
}

/// Marges d'un composant, `(x, y)` sans thème qui les donne.
fn sides(style: &ComponentStyle, x: f32, y: f32) -> Sides {
    style.padding.unwrap_or(Sides::symmetric(x, y))
}

/// Marges bornées (la vitrine est petite).
trait Clamp {
    fn min(self, max: f32) -> Self;
}

impl Clamp for Sides {
    fn min(self, max: f32) -> Self {
        Sides {
            top: self.top.min(max),
            right: self.right.min(max),
            bottom: self.bottom.min(max),
            left: self.left.min(max),
        }
    }
}

/// Petit triangle plein (repli des titres, flèche de sous-menu sans thème).
fn triangle(painter: &Painter, center: Pos2, direction: Direction, color: Color32) {
    let (a, b, c) = match direction {
        Direction::Down => (vec2(-5.0, -3.0), vec2(5.0, -3.0), vec2(0.0, 4.0)),
        _ => (vec2(-3.0, -5.0), vec2(4.0, 0.0), vec2(-3.0, 5.0)),
    };
    painter.add(egui::Shape::convex_polygon(
        vec![center + a, center + b, center + c],
        color,
        Stroke::NONE,
    ));
}
