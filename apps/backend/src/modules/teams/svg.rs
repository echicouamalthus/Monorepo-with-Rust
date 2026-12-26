//! Le dessin d'une icône venu d'Iconify (D-122), relu avant d'être stocké puis affiché tel quel
//! dans les pages : seuls des éléments de dessin et leurs attributs de forme passent. Le texte
//! est réécrit à partir de ce qui a été lu, jamais recopié : un script, un lien, un style ou un
//! attribut `on*` fait refuser l'icône entière.

const ELEMENTS: [&str; 9] = [
    "g", "path", "circle", "ellipse", "line", "polyline", "polygon", "rect", "title",
];

const ATTRIBUTES: [&str; 22] = [
    "d",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "width",
    "height",
    "points",
    "fill",
    "fill-rule",
    "clip-rule",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
];

/// Le plus long dessin accepté : une icône Lucide fait moins de 2 Ko.
const MAX_LENGTH: usize = 20_000;

/// Le SVG complet d'une icône, à partir du contenu (`body`) donné par Iconify, ou `None` s'il
/// contient autre chose que du dessin.
pub fn icon(body: &str, width: u32, height: u32) -> Option<String> {
    if body.len() > MAX_LENGTH || width == 0 || height == 0 || width > 1024 || height > 1024 {
        return None;
    }
    Some(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="100%" height="100%" aria-hidden="true">{}</svg>"#,
        clean(body)?
    ))
}

/// Le contenu relu et réécrit, ou `None` au premier élément, attribut ou texte non prévu.
fn clean(body: &str) -> Option<String> {
    let mut out = String::with_capacity(body.len());
    let mut open: Vec<&str> = Vec::new();
    let mut rest = body.trim();
    while !rest.is_empty() {
        let text_end = rest.find('<').unwrap_or(rest.len());
        let (text, after) = rest.split_at(text_end);
        if open.last() == Some(&"title") {
            out.push_str(&escape(text));
        } else if !text.trim().is_empty() {
            return None;
        }
        rest = after;
        if rest.is_empty() {
            break;
        }
        let end = rest.find('>')?;
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            if open.pop()? != name.trim() {
                return None;
            }
            out.push_str("</");
            out.push_str(name.trim());
            out.push('>');
            continue;
        }
        let (tag, closed) = match tag.strip_suffix('/') {
            Some(tag) => (tag, true),
            None => (tag, false),
        };
        let (name, attributes) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let name = ELEMENTS.into_iter().find(|element| *element == name)?;
        out.push('<');
        out.push_str(name);
        for (attribute, value) in parse_attributes(attributes)? {
            out.push_str(&format!(r#" {attribute}="{}""#, escape(&value)));
        }
        if closed {
            out.push_str("/>");
        } else {
            out.push('>');
            open.push(name);
        }
    }
    open.is_empty().then_some(out)
}

/// Les attributs `nom="valeur"` d'une balise, tous connus et sans valeur dangereuse.
fn parse_attributes(mut text: &str) -> Option<Vec<(&'static str, String)>> {
    let mut attributes = Vec::new();
    loop {
        text = text.trim_start();
        if text.is_empty() {
            return Some(attributes);
        }
        let (name, after) = text.split_once('=')?;
        let name = ATTRIBUTES.into_iter().find(|attribute| *attribute == name.trim())?;
        let after = after.trim_start();
        let quote = after.chars().next().filter(|quote| *quote == '"' || *quote == '\'')?;
        let after = &after[1..];
        let end = after.find(quote)?;
        let value = unescape(&after[..end]);
        if !value.chars().all(|c| c.is_ascii_alphanumeric() || " .,-#%".contains(c)) {
            return None;
        }
        attributes.push((name, value));
        text = &after[end + 1..];
    }
}

fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::icon;

    #[test]
    fn a_lucide_drawing_is_kept() {
        let svg = icon(r#"<g fill="none" stroke="currentColor" stroke-width="2"><path d="M5 21h14"/><circle cx="12" cy="7" r="4"/></g>"#, 24, 24).unwrap();
        assert!(svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24""#));
        assert!(svg.contains(r#"<path d="M5 21h14"/><circle cx="12" cy="7" r="4"/></g></svg>"#));
    }

    #[test]
    fn anything_but_drawing_is_refused() {
        for body in [
            r#"<script>alert(1)</script>"#,
            r#"<path d="M0 0" onload="alert(1)"/>"#,
            r#"<path d="M0 0" style="fill:red"/>"#,
            r#"<path fill="url(#a)" d="M0 0"/>"#,
            r#"<a href="javascript:alert(1)"><path d="M0 0"/></a>"#,
            r#"<image href="https://example.com/x.png"/>"#,
            r#"<!-- note --><path d="M0 0"/>"#,
            r#"<g><path d="M0 0"/>"#,
            r#"text<path d="M0 0"/>"#,
            r#"<path d="M0 0&quot; onload=&quot;x"/>"#,
        ] {
            assert_eq!(icon(body, 24, 24), None, "{body}");
        }
    }
}
