//! Les thèmes livrés (`themes/`) se lisent sans problème et reproduisent
//! l'apparence d'avant tartan.

use egui::Color32;
use tartan::{ArrowShape, Catalog, Corners, ModalMode, Sides};

fn catalog() -> Catalog {
    Catalog::in_roots(&[std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("themes")])
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

#[test]
fn every_shipped_theme_reads_cleanly() {
    let catalog = catalog();
    let ids: Vec<&str> = catalog.themes().iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["cde/classic", "cde/emacs", "chicago/95"]);
    assert!(catalog.problems().is_empty(), "{:?}", catalog.problems());
}

/// Habillage CDE de Cracotte avant tartan (`cde.rs`, `menu.rs`), validé par
/// l'utilisateur : reliefs de 2 pixels, menus bleu canard, entrée choisie
/// enfoncée et plus sombre ; flèches en triangles en relief.
#[test]
fn cde_keeps_the_former_cracotte_chrome() {
    let catalog = catalog();
    let layer = |style: &tartan::ComponentStyle| {
        let b = style.bevels()[0];
        (b.width, b.top_left, b.bottom_right)
    };
    for id in ["cde/classic", "cde/emacs"] {
        let t = catalog.get(id).unwrap();
        let menu = t.style("menu");
        assert_eq!(menu.background, Some(rgb(0x5496a8)), "{id}");
        assert_eq!(menu.color, Some(rgb(0x000000)), "{id}");
        assert_eq!(layer(&menu), (2.0, rgb(0x9cc8d4), rgb(0x2a5561)));
        assert_eq!(menu.padding, Some(Sides::symmetric(3.0, 3.0)));
        let hover = t.state("menu-item", "hover");
        assert_eq!(hover.background, Some(rgb(0x488495)), "{id}");
        assert_eq!(layer(&hover), (2.0, rgb(0x2a5561), rgb(0x9cc8d4)));
        assert_eq!(
            t.style("menu-item").padding,
            Some(Sides::symmetric(8.0, 3.0))
        );
        assert_eq!(t.style("menu-bar").background, Some(rgb(0x5496a8)));
        assert_eq!(
            t.state("menu-bar-item", "open").background,
            Some(rgb(0x488495))
        );
        assert_eq!(t.style("button").bevels()[0].width, 2.0, "{id}");
        assert_eq!(t.style("toolbar-button").bevels()[0].width, 2.0, "{id}");
        assert_eq!(t.style("menu-arrow").arrow_shape, Some(ArrowShape::Relief));
        assert_eq!(
            t.style("scrollbar-arrow").arrow_shape,
            Some(ArrowShape::Relief)
        );
        assert_eq!(
            t.style("dialog-title").padding,
            Some(Sides::symmetric(8.0, 3.0))
        );
        assert_eq!(
            t.modal_mode("cracotte-modal-open", "modal-prompt"),
            Some(ModalMode::Web)
        );
        assert_eq!(
            t.style("modal").background,
            Some(Color32::from_black_alpha(60))
        );
    }
    let t = catalog.get("cde/classic").unwrap();
    assert_eq!(t.style("panel").background, Some(rgb(0xc4b4a8)));
    assert_eq!(t.state("button", "hover").background, Some(rgb(0xd2c4ba)));
    assert_eq!(t.state("button", "active").background, Some(rgb(0xa89a90)));
    assert_eq!(
        layer(&t.style("button")),
        (2.0, rgb(0xece2da), rgb(0x6e625a))
    );
    assert_eq!(t.style("field").background, Some(rgb(0xdcd0c6)));
}

/// CDE Emacs garde l'habillage de CDE ; seul le document change.
#[test]
fn cde_emacs_keeps_the_cde_chrome() {
    let catalog = catalog();
    let classic = catalog.get("cde/classic").unwrap();
    let emacs = catalog.get("cde/emacs").unwrap();
    for (component, _) in tartan::COMPONENTS
        .iter()
        .filter(|(c, _)| !c.starts_with("cracotte-"))
    {
        assert_eq!(
            classic.style(component),
            emacs.style(component),
            "{component}"
        );
    }
    assert_ne!(
        classic.style("cracotte-document"),
        emacs.style("cracotte-document")
    );
}

/// Valeurs de `cracotte::theme::DocTheme::{cde, emacs_classic}` avant tartan.
#[test]
fn the_variants_keep_the_former_document_colors() {
    let catalog = catalog();
    let classic = catalog.get("cde/classic").unwrap();
    assert_eq!(classic.label(), "CDE Classic");
    assert_eq!(
        classic.style("cracotte-document").background,
        Some(rgb(0xdcd0c6))
    );
    assert_eq!(
        classic.style("cracotte-heading-2").color,
        Some(rgb(0x7a3e1a))
    );
    let emacs = catalog.get("cde/emacs").unwrap();
    assert_eq!(emacs.label(), "CDE Emacs");
    assert_eq!(
        emacs.style("cracotte-document").background,
        Some(rgb(0x2f4f4f))
    );
    assert_eq!(
        emacs.style("cracotte-cursor").background,
        Some(rgb(0xda70d6))
    );
    assert_eq!(
        emacs.state("cracotte-mode-line", "inactive").background,
        Some(rgb(0x4d4d4d))
    );
    assert_eq!(
        emacs.state("cracotte-mode-line", "inactive").padding,
        Some(Sides::symmetric(6.0, 3.0))
    );
}

/// Valeurs de Wasabi en « Chicago 95 » avant tartan : `theme.conf`,
/// `bevel.rs` (reliefs doubles), `bevel_layout`, `chrome.rs`.
#[test]
fn chicago_95_keeps_the_former_wasabi_look() {
    let catalog = catalog();
    let t = catalog.get("chicago/95").unwrap();
    assert_eq!(t.label(), "Chicago 95");
    assert_eq!(t.style("panel").background, Some(rgb(0xc0c0c0)));
    assert_eq!(t.style("window").font_size, Some(12.5));
    assert_eq!(t.style("field").background, Some(rgb(0xffffff)));
    let raised = t.style("button");
    let layers: Vec<_> = raised
        .bevels()
        .iter()
        .map(|b| (b.width, b.top_left, b.bottom_right))
        .collect();
    assert_eq!(
        layers,
        [
            (1.0, rgb(0xffffff), rgb(0x0a0a0a)),
            (1.0, rgb(0xdfdfdf), rgb(0x808080))
        ]
    );
    assert_eq!(raised.bevel_corners, Some(Corners::BottomRight));
    assert_eq!(raised.padding, Some(Sides::symmetric(8.0, 2.0)));
    assert_eq!(
        t.style("dialog-button").padding,
        Some(Sides::symmetric(14.0, 5.0))
    );
    let sunken = t.style("field");
    assert_eq!(sunken.bevels()[0].top_left, rgb(0x808080));
    assert_eq!(sunken.bevels()[1].top_left, rgb(0x0a0a0a));
    assert_eq!(t.style("menu").padding, Some(Sides::symmetric(3.0, 3.0)));
    assert_eq!(t.style("menu-item").padding.map(|p| p.left), Some(20.0));
    assert_eq!(
        t.state("menu-item", "hover").background,
        Some(rgb(0x000080))
    );
    let tooltip = t.style("tooltip");
    assert_eq!(tooltip.background, Some(rgb(0xffffe1)));
    assert_eq!(tooltip.border, Some((1.0, rgb(0x000000))));
    assert_eq!(tooltip.padding, Some(Sides::symmetric(4.0, 2.0)));
    assert_eq!(t.var_color("ansi-4"), Some(rgb(0x4a7dff)));
    let inactive = t.state("cracotte-mode-line", "inactive");
    assert_eq!(
        (inactive.background, inactive.color),
        (Some(rgb(0x808080)), Some(rgb(0xc0c0c0)))
    );
    // Barres de `theme/scrollbar.rs` : fond tramé, flèches en bouton.
    let gutter = t.style("scrollbar");
    assert_eq!(
        (gutter.background, gutter.pattern),
        (Some(rgb(0xc0c0c0)), Some(rgb(0xffffff)))
    );
    assert!(gutter.bevels().is_empty());
    let held = t.state("scrollbar", "active");
    assert_eq!(
        (held.background, held.pattern),
        (Some(rgb(0x808080)), Some(rgb(0x0a0a0a)))
    );
    let arrow = t.style("scrollbar-arrow");
    assert_eq!(arrow.arrow_shape, Some(ArrowShape::Glyph));
    assert_eq!(arrow.bevels(), t.style("button").bevels());
    let pressed = t.state("scrollbar-arrow", "active");
    assert!(pressed.bevels().is_empty());
    assert_eq!(pressed.border, Some((1.0, rgb(0x808080))));
    assert_eq!(
        catalog
            .get("cde/classic")
            .unwrap()
            .style("scrollbar-arrow")
            .arrow_shape,
        Some(ArrowShape::Relief)
    );
    assert_eq!(t.style("wasabi-terminal").color, Some(rgb(0xc0c0c0)));
    assert_eq!(
        t.modal_mode("wasabi-modal-delete", "modal-confirm"),
        Some(ModalMode::System)
    );
}
