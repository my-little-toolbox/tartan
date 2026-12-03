//! Thèmes installés : un dossier par famille dans `tartan/` des dossiers de
//! données freedesktop, `$XDG_DATA_HOME` (par défaut `~/.local/share`) puis
//! `$XDG_DATA_DIRS` (par défaut `/usr/local/share:/usr/share`).
//!
//! ```text
//! ~/.local/share/tartan/cde/style.css     la forme (@theme "CDE")
//! ~/.local/share/tartan/cde/classic.css   une variante (@variant "Classic")
//! ```
//!
//! Une feuille qui déclare `@variant` est un thème, d'identifiant
//! `famille/fichier` (`cde/classic`). `@import "f.css"` désigne une feuille
//! de la même famille, cherchée dans chaque dossier de données : un thème de
//! l'utilisateur peut ainsi compléter une famille installée sur le système.
//! Le même identifiant dans deux dossiers : le premier l'emporte.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::css::{self, Sheet};
use crate::style::Theme;

/// Au-delà, une feuille est ignorée.
const MAX_FILE_BYTES: u64 = 256 * 1024;
/// Profondeur des imports.
const MAX_DEPTH: usize = 8;
/// Familles et feuilles examinées au plus, par dossier.
const MAX_ENTRIES: usize = 200;

/// Dossiers `tartan/` des données freedesktop, par ordre de priorité.
pub fn data_dirs() -> Vec<PathBuf> {
    data_dirs_from(
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        std::env::var_os("XDG_DATA_DIRS").map(|v| v.to_string_lossy().into_owned()),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}

/// Règles de la norme : une valeur vide ou relative est ignorée.
fn data_dirs_from(
    home_data: Option<PathBuf>,
    dirs: Option<String>,
    home: Option<PathBuf>,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let user = home_data
        .filter(|p| p.is_absolute())
        .or_else(|| Some(home.filter(|p| p.is_absolute())?.join(".local/share")));
    out.extend(user);
    let dirs = dirs
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    out.extend(
        dirs.split(':')
            .map(PathBuf::from)
            .filter(|p| p.is_absolute()),
    );
    out.into_iter().map(|p| p.join("tartan")).collect()
}

/// Un nom de famille ou de fichier est un nom simple (ni `/`, ni `..`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[derive(Debug, Default)]
pub struct Catalog {
    themes: Vec<Arc<Theme>>,
}

impl Catalog {
    /// Thèmes des dossiers de données de l'utilisateur et du système.
    pub fn discover() -> Self {
        Self::in_roots(&data_dirs())
    }

    /// Thèmes trouvés dans `roots`, dans l'ordre de priorité.
    pub fn in_roots(roots: &[PathBuf]) -> Self {
        let mut themes: Vec<Arc<Theme>> = Vec::new();
        for root in roots {
            for (family, file) in variants_in(root) {
                let id = format!("{family}/{}", file.trim_end_matches(".css"));
                if themes.iter().any(|t| t.id == id) {
                    continue;
                }
                let sheets = load(roots, &family, &file);
                if sheets.last().is_some_and(|s| s.variant.is_some()) {
                    themes.push(Arc::new(Theme::from_sheets(&id, &sheets)));
                }
            }
        }
        themes.sort_by_key(|t| t.label().to_lowercase());
        Self { themes }
    }

    pub fn themes(&self) -> &[Arc<Theme>] {
        &self.themes
    }

    pub fn get(&self, id: &str) -> Option<Arc<Theme>> {
        self.themes.iter().find(|t| t.id == id).cloned()
    }

    /// Problèmes de tous les thèmes, pour la barre d'état d'une appli.
    pub fn problems(&self) -> Vec<String> {
        self.themes
            .iter()
            .flat_map(|t| {
                t.problems
                    .iter()
                    .map(move |p| format!("{} : {p}", t.label()))
            })
            .collect()
    }
}

/// (famille, fichier) des feuilles de `root` qui déclarent une variante.
fn variants_in(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Ok(families) = std::fs::read_dir(root) else {
        return out;
    };
    for family in families.flatten().take(MAX_ENTRIES) {
        let Ok(name) = family.file_name().into_string() else {
            continue;
        };
        if !is_valid_id(&name) || !family.path().is_dir() {
            continue;
        }
        let Ok(files) = std::fs::read_dir(family.path()) else {
            continue;
        };
        for file in files.flatten().take(MAX_ENTRIES) {
            let Ok(file_name) = file.file_name().into_string() else {
                continue;
            };
            if is_valid_id(&file_name) && file_name.ends_with(".css") {
                let declares_variant = read_bounded(&file.path())
                    .is_ok_and(|text| css::parse(&text, &file_name).variant.is_some());
                if declares_variant {
                    out.push((name.clone(), file_name));
                }
            }
        }
    }
    out.sort();
    out
}

/// Une feuille et ce qu'elle importe, importées d'abord.
fn load(roots: &[PathBuf], family: &str, file: &str) -> Vec<Sheet> {
    let mut sheets = Vec::new();
    let mut seen = Vec::new();
    load_into(roots, family, file, 0, &mut seen, &mut sheets);
    sheets
}

fn load_into(
    roots: &[PathBuf],
    family: &str,
    file: &str,
    depth: usize,
    seen: &mut Vec<String>,
    sheets: &mut Vec<Sheet>,
) {
    let shown = format!("{family}/{file}");
    if seen.contains(&shown) {
        return;
    }
    seen.push(shown.clone());
    let text = roots
        .iter()
        .map(|r| r.join(family).join(file))
        .find(|p| p.is_file())
        .ok_or_else(|| "introuvable".to_owned())
        .and_then(|p| read_bounded(&p).map_err(|e| e.to_string()));
    let mut sheet = match text {
        Ok(text) => css::parse(&text, &shown),
        Err(e) => Sheet {
            problems: vec![format!("{shown} : {e}")],
            ..Sheet::default()
        },
    };
    for (import, line) in std::mem::take(&mut sheet.imports) {
        if depth >= MAX_DEPTH {
            sheet
                .problems
                .push(format!("{shown}:{line} : imports trop profonds"));
        } else if !is_valid_id(&import) || !import.ends_with(".css") {
            sheet.problems.push(format!(
                "{shown}:{line} : « {import} » : une feuille .css de la même famille est attendue"
            ));
        } else {
            load_into(roots, family, &import, depth + 1, seen, sheets);
        }
    }
    sheets.push(sheet);
}

fn read_bounded(path: &Path) -> std::io::Result<String> {
    let file = std::fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("ce n'est pas un fichier"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(std::io::Error::other("fichier trop gros"));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tartan-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: PathBuf, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn follows_the_xdg_rules() {
        let home = Some(PathBuf::from("/home/moi"));
        assert_eq!(
            data_dirs_from(None, None, home.clone()),
            vec![
                PathBuf::from("/home/moi/.local/share/tartan"),
                PathBuf::from("/usr/local/share/tartan"),
                PathBuf::from("/usr/share/tartan"),
            ]
        );
        assert_eq!(
            data_dirs_from(Some("relatif".into()), Some("/opt/d:rel".into()), home),
            vec![
                PathBuf::from("/home/moi/.local/share/tartan"),
                PathBuf::from("/opt/d/tartan"),
            ]
        );
    }

    #[test]
    fn finds_variants_and_completes_a_system_family() {
        let user = temp("user");
        let system = temp("system");
        write(
            system.join("cde/style.css"),
            "@theme \"CDE\";\nbutton { background: var(--face); }",
        );
        write(
            system.join("cde/classic.css"),
            "@import \"style.css\";\n@variant \"Classic\";\n:root { --face: #c4b4a8; }",
        );
        // Variante de l'utilisateur, qui importe la forme installée.
        write(
            user.join("cde/ocean.css"),
            "@import \"style.css\";\n@variant \"Océan\";\n:root { --face: #102030; }",
        );
        // Même identifiant que celui du système : l'utilisateur l'emporte.
        write(
            user.join("cde/classic.css"),
            "@import \"style.css\";\n@variant \"Classique perso\";\n:root { --face: #ffffff; }",
        );
        write(user.join(".cache/x.css"), "@variant \"caché\";");
        let catalog = Catalog::in_roots(&[user.clone(), system.clone()]);
        let labels: Vec<String> = catalog.themes().iter().map(|t| t.label()).collect();
        assert_eq!(labels, ["CDE Classique perso", "CDE Océan"]);
        let ocean = catalog.get("cde/ocean").unwrap();
        assert!(ocean.problems.is_empty(), "{:?}", ocean.problems);
        assert_eq!(
            ocean.style("button").background,
            Some(egui::Color32::from_rgb(0x10, 0x20, 0x30))
        );
        std::fs::remove_dir_all(user).unwrap();
        std::fs::remove_dir_all(system).unwrap();
    }

    #[test]
    fn imports_stay_in_the_family_and_cycles_stop() {
        let root = temp("imports");
        write(
            root.join("f/a.css"),
            "@import \"../g/x.css\";\n@import \"b.css\";\n@import \"absent.css\";\n@variant \"A\";",
        );
        write(root.join("f/b.css"), "@import \"a.css\";\n@theme \"F\";");
        let catalog = Catalog::in_roots(std::slice::from_ref(&root));
        let a = catalog.get("f/a").unwrap();
        assert_eq!(a.label(), "F A");
        assert_eq!(a.problems.len(), 2, "{:?}", a.problems);
        std::fs::remove_dir_all(root).unwrap();
    }
}
