//! Lecture d'une feuille mini-CSS : commentaires `/* */`, `@import "f";`,
//! `@theme "Nom";`, `@variant "Nom";`, règles `sélecteur, … { prop: valeur; }`.
//! Ni imbrication ni sélecteurs composés : un sélecteur est `composant` ou
//! `composant:état` (ou `:root`, pour les variables).
//!
//! La lecture ne refuse rien : ce qui ne se lit pas est ignoré et signalé
//! (fichier, ligne). Les valeurs restent du texte : elles sont interprétées
//! une fois toutes les feuilles et leurs variables réunies (`style.rs`).

/// Composant des variables (`:root`).
pub const ROOT: &str = "root";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sheet {
    /// Fichiers importés, dans l'ordre, avec leur ligne.
    pub imports: Vec<(String, usize)>,
    /// Nom de la famille (`@theme`).
    pub theme: Option<String>,
    /// Nom de la variante (`@variant`) : une feuille qui en a un est un
    /// thème proposé à l'utilisateur.
    pub variant: Option<String>,
    pub rules: Vec<Rule>,
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Selector {
    pub component: String,
    pub state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub property: String,
    pub value: String,
    /// Fichier et ligne, pour signaler une valeur invalide plus tard.
    pub origin: String,
}

/// États reconnus après `:`.
pub const STATES: &[&str] = &[
    "hover", "active", "open", "focus", "selected", "disabled", "inactive",
];

pub fn parse(text: &str, file: &str) -> Sheet {
    let text = strip_comments(text);
    let mut sheet = Sheet::default();
    let line_at = |offset: usize| text[..offset].matches('\n').count() + 1;
    let mut rest = 0;
    while let Some(start) = text[rest..]
        .find(|c: char| !c.is_whitespace())
        .map(|i| rest + i)
    {
        let line = line_at(start);
        let problem = |sheet: &mut Sheet, what: String| {
            sheet.problems.push(format!("{file}:{line} : {what}"));
        };
        if text[start..].starts_with('@') {
            let end = text[start..].find(';').map_or(text.len(), |i| start + i);
            at_rule(&mut sheet, text[start + 1..end].trim(), line, file);
            rest = (end + 1).min(text.len());
            continue;
        }
        let Some(open) = text[start..].find('{').map(|i| start + i) else {
            problem(
                &mut sheet,
                format!("« {} » : il manque « {{ »", text[start..].trim()),
            );
            break;
        };
        let Some(close) = text[open..].find('}').map(|i| open + i) else {
            problem(&mut sheet, "bloc non fermé (il manque « } »)".to_owned());
            break;
        };
        let selectors = selectors(&mut sheet, &text[start..open], file, line);
        let mut declarations = Vec::new();
        let mut cursor = open + 1;
        for part in text[open + 1..close].split(';') {
            let here = line_at(cursor + part.len() - part.trim_start().len());
            cursor += part.len() + 1;
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match part.split_once(':') {
                Some((property, value)) if !property.trim().is_empty() => {
                    declarations.push(Declaration {
                        property: property.trim().to_ascii_lowercase(),
                        value: value.trim().to_owned(),
                        origin: format!("{file}:{here}"),
                    });
                }
                _ => sheet.problems.push(format!(
                    "{file}:{here} : « {part} » n'a pas la forme propriété: valeur"
                )),
            }
        }
        if !selectors.is_empty() {
            sheet.rules.push(Rule {
                selectors,
                declarations,
            });
        }
        rest = close + 1;
    }
    sheet
}

/// Les commentaires deviennent des espaces : les numéros de ligne restent
/// justes.
fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let (comment, next) = match after.find("*/") {
            Some(end) => (&rest[start..start + 2 + end + 2], &after[end + 2..]),
            None => (&rest[start..], ""),
        };
        out.extend(comment.chars().map(|c| if c == '\n' { '\n' } else { ' ' }));
        rest = next;
    }
    out.push_str(rest);
    out
}

fn at_rule(sheet: &mut Sheet, body: &str, line: usize, file: &str) {
    let (name, argument) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let argument = argument.trim();
    let quoted = argument
        .strip_prefix('"')
        .and_then(|a| a.strip_suffix('"'))
        .map(str::to_owned);
    let Some(value) = quoted else {
        sheet.problems.push(format!(
            "{file}:{line} : @{name} attend un texte entre guillemets"
        ));
        return;
    };
    match name {
        "import" => sheet.imports.push((value, line)),
        "theme" => sheet.theme = Some(value),
        "variant" => sheet.variant = Some(value),
        _ => sheet
            .problems
            .push(format!("{file}:{line} : règle @{name} inconnue")),
    }
}

fn selectors(sheet: &mut Sheet, text: &str, file: &str, line: usize) -> Vec<Selector> {
    let mut out = Vec::new();
    for raw in text.split(',') {
        let raw = raw.trim();
        let selector = if raw == ":root" {
            Some(Selector {
                component: ROOT.to_owned(),
                state: None,
            })
        } else {
            let (component, state) = match raw.split_once(':') {
                Some((c, s)) => (c, Some(s)),
                None => (raw, None),
            };
            let name_ok = !component.is_empty()
                && component
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            let state_ok = state.is_none_or(|s| STATES.contains(&s));
            (name_ok && state_ok).then(|| Selector {
                component: component.to_owned(),
                state: state.map(str::to_owned),
            })
        };
        match selector {
            Some(selector) => out.push(selector),
            None => sheet
                .problems
                .push(format!("{file}:{line} : sélecteur « {raw} » invalide")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rules_at_rules_and_comments() {
        let sheet = parse(
            "/* Thème\n   d'essai */\n@import \"style.css\";\n@variant \"Classic\";\n\
             :root { --face: #c4b4a8; }\nmenu, menu-item:hover {\n  background: var(--face);\n  padding: 3px 8px;\n}\n",
            "classic.css",
        );
        assert!(sheet.problems.is_empty(), "{:?}", sheet.problems);
        assert_eq!(sheet.imports, vec![("style.css".to_owned(), 3)]);
        assert_eq!(sheet.variant.as_deref(), Some("Classic"));
        assert_eq!(sheet.rules.len(), 2);
        let menu = &sheet.rules[1];
        assert_eq!(menu.selectors[1].component, "menu-item");
        assert_eq!(menu.selectors[1].state.as_deref(), Some("hover"));
        assert_eq!(menu.declarations[1].property, "padding");
        assert_eq!(menu.declarations[1].value, "3px 8px");
        assert_eq!(menu.declarations[1].origin, "classic.css:8");
        assert_eq!(sheet.rules[0].selectors[0].component, ROOT);
    }

    #[test]
    fn reports_what_it_cannot_read() {
        let sheet = parse(
            "@frobnicate \"x\";\n@import style.css;\nMenu { x }\nbutton:wiggle { color: #000; }\npanel { color: #000;",
            "t.css",
        );
        assert_eq!(sheet.problems.len(), 6, "{:?}", sheet.problems);
        assert!(sheet.problems[0].starts_with("t.css:1"));
        assert!(sheet.rules.is_empty());
    }
}
