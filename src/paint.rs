//! Ce que les applis dessinent de la même façon : reliefs, cadres, et le
//! thème en cours, rangé dans le contexte d'egui.

use std::sync::Arc;

use egui::{
    Color32, ColorImage, Context, CornerRadius, Frame, Id, Mesh, Painter, Rect, Shape, Stroke,
    TextureHandle, TextureOptions, pos2,
};

use crate::style::{ArrowShape, Bevel, ComponentStyle, Corners, Theme};

fn theme_id() -> Id {
    Id::unique("tartan-theme")
}

fn app_id() -> Id {
    Id::unique("tartan-app")
}

/// Range le thème dans le contexte (`None` : egui clair ou sombre, sans
/// thème tartan).
pub fn install(ctx: &Context, theme: Option<Arc<Theme>>) {
    ctx.data_mut(|d| match theme {
        Some(theme) => {
            d.insert_temp(theme_id(), theme);
        }
        None => d.remove::<Arc<Theme>>(theme_id()),
    });
}

/// Le thème tartan en cours, s'il y en a un.
pub fn current(ctx: &Context) -> Option<Arc<Theme>> {
    ctx.data(|d| d.get_temp(theme_id()))
}

/// Nom de l'application, ajouté au titre des modales en fenêtre à part.
pub fn set_app_name(ctx: &Context, name: &str) {
    ctx.data_mut(|d| d.insert_temp(app_id(), Arc::<str>::from(name)));
}

pub(crate) fn app_name(ctx: &Context) -> Option<Arc<str>> {
    ctx.data(|d| d.get_temp(app_id()))
}

/// Peint les couches de relief autour de `rect`, de l'extérieur vers
/// l'intérieur. Chaque pixel de largeur est un cadre d'un pixel : arêtes du
/// haut et de gauche, puis du bas et de droite (qui ne recouvrent pas le
/// coin haut-droit ni bas-gauche du haut-gauche ; voir [`bevel_with`]).
pub fn bevel(painter: &Painter, rect: Rect, bevels: &[Bevel]) {
    bevel_with(painter, rect, bevels, Corners::TopLeft);
}

/// Relief d'un composant : ses couches et `bevel-corners`.
pub fn component_bevel(painter: &Painter, rect: Rect, style: &ComponentStyle) {
    bevel_with(
        painter,
        rect,
        style.bevels(),
        style.bevel_corners.unwrap_or_default(),
    );
}

/// [`bevel`], en choisissant à quelle arête vont les coins opposés.
pub fn bevel_with(painter: &Painter, rect: Rect, bevels: &[Bevel], corners: Corners) {
    let mut inset = 0.0;
    for layer in bevels {
        for _ in 0..layer.width.round() as i32 {
            edges(
                painter,
                rect.shrink(inset),
                layer.top_left,
                layer.bottom_right,
                corners,
            );
            inset += 1.0;
        }
    }
}

fn edges(painter: &Painter, r: Rect, top_left: Color32, bottom_right: Color32, corners: Corners) {
    let fill = |min: (f32, f32), max: (f32, f32), c| {
        painter.rect_filled(
            Rect::from_min_max(pos2(min.0, min.1), pos2(max.0, max.1)),
            0.0,
            c,
        );
    };
    fill((r.left(), r.top()), (r.right(), r.top() + 1.0), top_left);
    fill((r.left(), r.top()), (r.left() + 1.0, r.bottom()), top_left);
    // Coins opposés : laissés à l'arête haut-gauche, ou recouverts.
    let skip = match corners {
        Corners::TopLeft => 1.0,
        Corners::BottomRight => 0.0,
    };
    fill(
        (r.left() + skip, r.bottom() - 1.0),
        (r.right(), r.bottom()),
        bottom_right,
    );
    fill(
        (r.right() - 1.0, r.top() + skip),
        (r.right(), r.bottom()),
        bottom_right,
    );
}

/// Sens d'une flèche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Axe de la flèche : 0 horizontal, 1 vertical.
    fn axis(self) -> usize {
        match self {
            Self::Left | Self::Right => 0,
            Self::Up | Self::Down => 1,
        }
    }

    /// Pointe vers le haut ou la gauche.
    fn back(self) -> bool {
        matches!(self, Self::Up | Self::Left)
    }
}

/// Rectangle d'un pixel de large le long de `axis` (`along`), étendu en
/// travers (`across`).
fn line_rect(axis: usize, along: f32, across: (f32, f32)) -> Rect {
    let (a, b) = (pos2(along, across.0), pos2(along + 1.0, across.1));
    if axis == 0 {
        Rect::from_min_max(a, b)
    } else {
        Rect::from_min_max(pos2(a.y, a.x), pos2(b.y, b.x))
    }
}

/// Flèche (barre de défilement, sous-menu) au centre de `rect`, de la forme
/// du composant (`arrow-shape`) :
///
/// - `glyph` : petite flèche pleine de la couleur `color` (sinon `text`) ;
///   le bouton autour (fond, relief) est à dessiner avant ;
/// - `relief` (défaut) : triangle de Motif, au pixel près, plein du fond du
///   composant (sinon `fill`), arêtes de la première couche de `bevel` :
///   éclairées si elles regardent vers le haut ou la gauche.
pub fn arrow(
    painter: &Painter,
    rect: Rect,
    direction: Direction,
    style: &ComponentStyle,
    fill: Color32,
    text: Color32,
) {
    // Maillage sans anticrénelage : egui n'affiche pas un `rect_filled`
    // d'un pixel sur un pixel (son lissage le réduit à rien).
    let mut mesh = Mesh::default();
    for (pixels, color) in arrow_pixels(rect, direction, style, fill, text) {
        mesh.add_colored_rect(pixels, color);
    }
    painter.add(Shape::mesh(mesh));
}

/// Rectangles d'un pixel d'épaisseur qui dessinent la flèche, dans l'ordre.
fn arrow_pixels(
    rect: Rect,
    direction: Direction,
    style: &ComponentStyle,
    fill: Color32,
    text: Color32,
) -> Vec<(Rect, Color32)> {
    let axis = direction.axis();
    let back = direction.back();
    let center = rect.center();
    let (along, across) = (center[axis].floor(), center[1 - axis].floor());
    let mut out = Vec::new();
    let mut put = |along: f32, from: f32, to: f32, color: Color32| {
        out.push((line_rect(axis, along, (from, to)), color));
    };
    if style.arrow_shape == Some(ArrowShape::Glyph) {
        let color = style.color.unwrap_or(text);
        for i in 0..4 {
            let i = i as f32;
            let row = if back {
                along - 2.0 + i
            } else {
                along + 1.0 - i
            };
            put(row, across - 1.0 - i, across + i, color);
        }
        return out;
    }
    let face = style.background.unwrap_or(fill);
    let (lit, dark) = style
        .bevels()
        .first()
        .map_or((face, face), |b| (b.top_left, b.bottom_right));
    // Hauteur : la moitié du côté ; la base fait deux fois la hauteur moins un.
    let height = (rect.width().min(rect.height()) * 0.5).round().max(3.0) as i32;
    let half = (height / 2) as f32;
    let tip = if back { along - half } else { along + half };
    // La base regarde vers le bas ou la droite (sombre) si la flèche monte
    // ou va à gauche ; vers le haut ou la gauche (éclairée) sinon.
    let base = if back { dark } else { lit };
    for r in 0..height {
        let last = r + 1 == height;
        let r = r as f32;
        let row = if back { tip + r } else { tip - r };
        let (from, to) = (across - r, across + r + 1.0);
        if last {
            put(row, from, to, base);
            continue;
        }
        put(row, from, to, face);
        // Côté du haut ou de gauche : éclairé ; l'autre : dans l'ombre.
        put(row, from, from + 1.0, lit);
        if r > 0.0 {
            put(row, to - 1.0, to, dark);
        }
    }
    out
}

/// Fond d'un composant : `background`, tramé de `pattern` s'il en a un (un
/// pixel sur deux, la couleur `pattern` sur les pixels pairs de l'écran).
pub fn background(painter: &Painter, rect: Rect, style: &ComponentStyle, or: Color32) {
    let fill = style.background.unwrap_or(or);
    match style.pattern {
        Some(pattern) if rect.width() > 0.0 && rect.height() > 0.0 => {
            let texture = pattern_texture(painter.ctx(), pattern, fill);
            // Un texel par pixel : coordonnées de texture en demi-pixels.
            let scale = painter.ctx().pixels_per_point() / 2.0;
            let uv = Rect::from_min_max(
                pos2(rect.min.x * scale, rect.min.y * scale),
                pos2(rect.max.x * scale, rect.max.y * scale),
            );
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        }
        _ => {
            painter.rect_filled(rect, 0.0, fill);
        }
    }
}

fn pattern_texture(ctx: &Context, a: Color32, b: Color32) -> TextureHandle {
    let id = Id::unique(("tartan-pattern", a.to_array(), b.to_array()));
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let image = ColorImage::new([2, 2], vec![a, b, b, a]);
    let texture = ctx.load_texture("tartan-pattern", image, TextureOptions::NEAREST_REPEAT);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// Cadre egui d'un composant : fond, marges internes, bordure, arrondi.
pub fn frame(style: &ComponentStyle) -> Frame {
    let mut frame = Frame::new();
    if let Some(fill) = style.background {
        frame = frame.fill(fill);
    }
    if let Some(padding) = style.padding {
        frame = frame.inner_margin(padding.margin());
    }
    if let Some((width, color)) = style.border {
        frame = frame.stroke(Stroke::new(width, color));
    }
    if let Some(radius) = style.radius {
        frame = frame.corner_radius(CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8));
    }
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relief_arrow_is_a_shaded_triangle() {
        let theme = Theme::from_sheets(
            "t/t",
            &[crate::css::parse(
                "menu-arrow { background: #4992a7; bevel: 1px #adced7 #244953; }",
                "t.css",
            )],
        );
        let style = theme.style("menu-arrow");
        let rect = Rect::from_min_size(pos2(100.0, 100.0), egui::vec2(11.0, 11.0));
        let pixels = arrow_pixels(rect, Direction::Right, &style, Color32::RED, Color32::RED);
        let at = |x: f32, y: f32| {
            pixels
                .iter()
                .rev()
                .find(|(r, _)| r.contains(pos2(x + 0.5, y + 0.5)))
                .map(|(_, c)| *c)
        };
        let lit = Color32::from_rgb(0xad, 0xce, 0xd7);
        let dark = Color32::from_rgb(0x24, 0x49, 0x53);
        let face = Color32::from_rgb(0x49, 0x92, 0xa7);
        // Centre (105, 105), hauteur 6 : pointe en x = 108, base en x = 103.
        assert_eq!(at(108.0, 105.0), Some(lit));
        assert_eq!(at(103.0, 100.0), Some(lit));
        assert_eq!(at(103.0, 110.0), Some(lit));
        assert_eq!(at(105.0, 102.0), Some(lit), "arête du haut");
        assert_eq!(at(105.0, 108.0), Some(dark), "arête du bas");
        assert_eq!(at(105.0, 105.0), Some(face));
        assert_eq!(at(109.0, 105.0), None);
    }

    #[test]
    fn a_frame_takes_the_component_properties() {
        let theme = Theme::from_sheets(
            "t/t",
            &[crate::css::parse(
                "dialog { background: #c4b4a8; padding: 3px 8px; border: 1px #000; radius: 2; }",
                "t.css",
            )],
        );
        let frame = frame(&theme.style("dialog"));
        assert_eq!(frame.fill, Color32::from_rgb(0xc4, 0xb4, 0xa8));
        assert_eq!(frame.inner_margin.left, 8);
        assert_eq!(frame.inner_margin.top, 3);
        assert_eq!(frame.stroke.width, 1.0);
        assert_eq!(frame.corner_radius, CornerRadius::same(2));
    }
}
