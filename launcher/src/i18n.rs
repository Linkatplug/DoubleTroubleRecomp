//! Traductions de l'interface. Le code garde ses textes en français et en anglais (`tr("…", "…")`) ; les
//! autres langues viennent de assets/i18n.tsv, une ligne par texte, colonnes séparées par des tabulations :
//! français (la clé, exactement comme dans le code), anglais (pour les traducteurs), allemand, espagnol,
//! polonais. Dans une cellule, `\n` est un retour à la ligne et `\t` une tabulation. Un texte absent ou
//! une cellule vide retombe sur l'anglais. Les lignes qui commencent par # sont des commentaires.

use crate::Lang;
use std::collections::HashMap;
use std::sync::OnceLock;

const TSV: &str = include_str!("../assets/i18n.tsv");

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some(o) => {
                out.push('\\');
                out.push(o);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// clé française → [allemand, espagnol, polonais]
fn table() -> &'static HashMap<String, [&'static str; 3]> {
    static T: OnceLock<HashMap<String, [&'static str; 3]>> = OnceLock::new();
    T.get_or_init(|| parse(TSV))
}

fn parse(text: &str) -> HashMap<String, [&'static str; 3]> {
    let leak = |s: &str| -> &'static str { Box::leak(unescape(s).into_boxed_str()) };
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c.len() >= 5).then(|| (unescape(c[0]), [leak(c[2]), leak(c[3]), leak(c[4])]))
        })
        .collect()
}

/// le texte dans la langue voulue
pub fn tr(lang: Lang, fr: &'static str, en: &'static str) -> &'static str {
    let col = match lang {
        Lang::Fr => return fr,
        Lang::En => return en,
        Lang::De => 0,
        Lang::Es => 1,
        Lang::Pl => 2,
    };
    table().get(fr).map(|t| t[col]).filter(|t| !t.is_empty()).unwrap_or(en)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// paires tr("fr", "en") / .t("fr", "en") du code, telles qu'écrites (échappements compris)
    fn source_pairs() -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut out = Vec::new();
        for (f, needle) in [("main.rs", "tr("), ("main.rs", ".t(")] {
            let s = std::fs::read_to_string(dir.join(f)).unwrap();
            let b = s.as_bytes();
            let mut i = 0;
            while let Some(p) = s[i..].find(needle).map(|p| p + i) {
                i = p + needle.len();
                let mut j = i;
                let lit = |j: &mut usize| -> Option<String> {
                    while *j < b.len() && (b[*j] as char).is_whitespace() {
                        *j += 1;
                    }
                    if b.get(*j) != Some(&b'"') {
                        return None;
                    }
                    let start = *j + 1;
                    let mut k = start;
                    while k < b.len() && b[k] != b'"' {
                        k += if b[k] == b'\\' { 2 } else { 1 };
                    }
                    *j = k + 1;
                    Some(s[start..k].to_string())
                };
                // tr(lang, "fr", "en") ou tr("fr", "en")
                let save = j;
                if s[j..].trim_start().starts_with("lang,") {
                    j = j + s[j..].find("lang,").unwrap() + 5;
                } else if s[j..].trim_start().starts_with("self.cfg.lang,") {
                    continue;
                } else {
                    j = save;
                }
                let Some(fr) = lit(&mut j) else { continue };
                while j < b.len() && (b[j] as char).is_whitespace() {
                    j += 1;
                }
                if b.get(j) != Some(&b',') {
                    continue;
                }
                j += 1;
                let Some(en) = lit(&mut j) else { continue };
                out.push((fr, en));
            }
        }
        out
    }

    /// chaque texte de l'interface a sa traduction allemande, espagnole et polonaise
    #[test]
    fn every_text_translated() {
        let t = parse(TSV);
        let rust_unescape = |s: &str| s.replace("\\\"", "\"").replace("\\n", "\n").replace("\\\\", "\\");
        let missing: Vec<String> = source_pairs()
            .into_iter()
            .map(|(fr, _)| rust_unescape(&fr))
            .filter(|fr| t.get(fr).is_none_or(|c| c.iter().any(|x| x.is_empty())))
            .collect();
        assert!(missing.is_empty(), "{} texte(s) sans traduction :\n{}", missing.len(), missing.join("\n"));
    }

    #[test]
    fn falls_back_to_english() {
        assert_eq!(tr(Lang::De, "texte inconnu", "unknown text"), "unknown text");
        assert_eq!(tr(Lang::Fr, "texte inconnu", "unknown text"), "texte inconnu");
    }
}
