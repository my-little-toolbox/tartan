//! Modales communes. Le thème choisit le rendu de chacune (`mode`) :
//!
//! - `web` : boîte d'egui dans la fenêtre ; cadre du composant `dialog`,
//!   bandeau `dialog-title` s'il est décrit (sinon le titre d'egui), fond
//!   assombri `modal { background }` ;
//! - `system` : fenêtre du système à part, de taille fixe (celle de son
//!   contenu, mesurée à chaque image), sans bouton pour la réduire ni
//!   l'agrandir, centrée sur la fenêtre principale, qui reste bloquée ; un
//!   clic dessus ramène la boîte au premier plan.
//!
//! Le mode se cherche dans la modale (`cracotte-modal-open`), puis sa
//! famille (`modal-prompt`), puis `modal`, puis le défaut de l'appli.

use egui::{
    CentralPanel, Color32, Context, Frame, Id, Key, Margin, Modal, Pos2, RichText, Ui, Vec2,
    ViewportBuilder, ViewportCommand, ViewportId, X11WindowType, vec2,
};

use crate::paint;
use crate::style::ModalMode;

/// Marge d'une boîte en fenêtre à part, sans thème qui la décrive.
const SYSTEM_MARGIN: f32 = 12.0;
/// Hauteur supposée avant la première mesure du contenu.
const FIRST_HEIGHT: f32 = 120.0;

/// Une modale : son sélecteur, sa famille, son titre, sa largeur.
#[derive(Debug, Clone, Copy)]
pub struct Spec<'a> {
    /// `cracotte-modal-open`, `wasabi-modal-delete`…
    pub selector: &'a str,
    /// `modal-message`, `modal-confirm` ou `modal-prompt`.
    pub family: &'a str,
    pub title: &'a str,
    pub width: f32,
    /// Mode sans thème, ou si le thème n'en dit rien.
    pub default: ModalMode,
}

/// Ce qu'a donné une image de la boîte.
pub struct Shown<R> {
    pub inner: R,
    /// Échap, clic hors de la boîte (`web`), fermeture par le gestionnaire
    /// de fenêtres (`system`).
    pub close: bool,
    /// Entrée pressée dans la boîte.
    pub enter: bool,
}

/// Mode de rendu de la modale.
pub fn mode(ctx: &Context, spec: &Spec<'_>) -> ModalMode {
    paint::current(ctx)
        .and_then(|t| t.modal_mode(spec.selector, spec.family))
        .unwrap_or(spec.default)
}

pub fn show<R>(ctx: &Context, spec: Spec<'_>, add: impl FnOnce(&mut Ui) -> R) -> Shown<R> {
    match mode(ctx, &spec) {
        ModalMode::Web => web(ctx, &spec, add),
        ModalMode::System => system(ctx, &spec, add),
    }
}

fn web<R>(ctx: &Context, spec: &Spec<'_>, add: impl FnOnce(&mut Ui) -> R) -> Shown<R> {
    let theme = paint::current(ctx);
    let dialog = theme
        .as_ref()
        .map(|t| t.style("dialog"))
        .unwrap_or_default();
    let title_style = theme
        .as_ref()
        .filter(|t| t.describes("dialog-title"))
        .map(|t| t.style("dialog-title"));
    let mut modal = Modal::new(Id::unique(("tartan-modal", spec.selector)));
    if let Some(theme) = &theme
        && theme.describes("dialog")
    {
        modal = modal.frame(paint::frame(&dialog));
    }
    if let Some(backdrop) = theme.as_ref().and_then(|t| t.style("modal").background) {
        modal = modal.backdrop_color(backdrop);
    }
    let response = modal.show(ctx, |ui| {
        ui.set_width(spec.width);
        match &title_style {
            Some(style) => title_strip(ui, spec.title, style),
            None => {
                ui.heading(spec.title);
            }
        }
        add(ui)
    });
    paint::component_bevel(
        &ctx.layer_painter(response.response.layer_id),
        response.response.rect,
        &dialog,
    );
    Shown {
        close: response.should_close(),
        enter: ctx.input(|i| i.key_pressed(Key::Enter)),
        inner: response.inner,
    }
}

/// Bandeau de titre, comme la barre de titre d'un gestionnaire de fenêtres.
fn title_strip(ui: &mut Ui, title: &str, style: &crate::style::ComponentStyle) {
    let width = ui.available_width();
    let padding = style.padding.unwrap_or_default();
    let mut text = RichText::new(title);
    if let Some(color) = style.color {
        text = text.color(color);
    }
    paint::frame(style).show(ui, |ui| {
        ui.set_width(width - padding.left - padding.right);
        ui.vertical_centered(|ui| {
            ui.label(text);
        });
    });
}

/// Place de la boîte, retenue d'une image à l'autre.
#[derive(Clone, Copy)]
struct Placement {
    /// Centre de la fenêtre principale à l'ouverture.
    center: Option<Pos2>,
    /// Taille du contenu mesurée à l'image précédente, marges comprises.
    size: Vec2,
    /// Image (de la fenêtre principale) où la boîte a été affichée.
    frame: u64,
}

fn system<R>(ctx: &Context, spec: &Spec<'_>, add: impl FnOnce(&mut Ui) -> R) -> Shown<R> {
    let viewport = ViewportId::from_hash_of(("tartan-modal", spec.selector));
    let memory = Id::unique(("tartan-modal-placement", spec.selector));
    let frame_nr = ctx.cumulative_frame_nr_for(ViewportId::ROOT);
    let theme = paint::current(ctx);
    let dialog = theme
        .as_ref()
        .map(|t| t.style("dialog"))
        .unwrap_or_default();
    let margin = dialog.padding.map_or(
        Margin::same(SYSTEM_MARGIN as i8),
        crate::style::Sides::margin,
    );
    let margins = vec2(
        f32::from(margin.left) + f32::from(margin.right),
        f32::from(margin.top) + f32::from(margin.bottom),
    );
    // Une boîte fermée puis rouverte repart de zéro.
    let previous = ctx
        .data(|d| d.get_temp::<Placement>(memory))
        .filter(|p| frame_nr <= p.frame + 1);
    let opening = previous.is_none();
    let placement = previous.unwrap_or_else(|| Placement {
        center: ctx.input(|i| i.viewport().outer_rect).map(|r| r.center()),
        size: vec2(spec.width, FIRST_HEIGHT) + margins,
        frame: frame_nr,
    });

    let title = match paint::app_name(ctx) {
        Some(app) => format!("{} - {app}", spec.title),
        None => spec.title.to_owned(),
    };
    let mut builder = ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(placement.size)
        .with_resizable(false)
        .with_minimize_button(false)
        .with_maximize_button(false)
        .with_window_type(X11WindowType::Dialog);
    if let Some(center) = placement.center {
        builder = builder.with_position(center - placement.size / 2.0);
    }

    let fill = dialog
        .background
        .unwrap_or_else(|| ctx.global_style().visuals.panel_fill);
    // egui veut une `FnMut`, mais n'appelle le contenu qu'une fois par image.
    let mut add = Some(add);
    let width = spec.width;
    let (inner, size, close, enter) = ctx.show_viewport_immediate(viewport, builder, |ui, _| {
        if opening {
            ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
        }
        let panel = Frame::new().fill(fill).inner_margin(margin);
        let (inner, size) = CentralPanel::default()
            .frame(panel)
            .show(ui, |ui| {
                // Mesuré dans un groupe : le panneau, lui, prend toute la
                // fenêtre.
                let shown = ui.vertical(|ui| {
                    ui.set_width(width);
                    let add = add.take().expect("contenu affiché une fois par image");
                    add(ui)
                });
                (shown.inner, shown.response.rect.size())
            })
            .inner;
        let (close, enter) = ui.input(|i| {
            (
                i.key_pressed(Key::Escape) || i.viewport().close_requested(),
                i.key_pressed(Key::Enter),
            )
        });
        (inner, size, close, enter)
    });

    let size = (size + margins).ceil();
    // La fenêtre prend sa taille à l'image suivante : la demander, même si
    // l'appli ne redessine que sur un événement.
    if size != placement.size {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| {
        d.insert_temp(
            memory,
            Placement {
                size,
                frame: frame_nr,
                ..placement
            },
        );
    });
    block_main_window(ctx, spec.selector, viewport);
    Shown {
        inner,
        close,
        enter,
    }
}

/// Rend la fenêtre principale inerte ; un clic dessus ramène la boîte au
/// premier plan.
fn block_main_window(ctx: &Context, selector: &str, viewport: ViewportId) {
    let blocker = Modal::new(Id::unique(("tartan-modal-blocker", selector)))
        .backdrop_color(Color32::TRANSPARENT)
        .frame(Frame::NONE)
        .show(ctx, |_| {});
    if blocker.backdrop_response.clicked() {
        ctx.send_viewport_cmd_to(viewport, ViewportCommand::Focus);
    }
}
