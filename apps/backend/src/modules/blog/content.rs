//! Le HTML de l'éditeur riche vient du navigateur : il est nettoyé avant d'être enregistré,
//! pour qu'un article ne puisse pas injecter de script (XSS) chez ses lecteurs.

use std::borrow::Cow;
use std::collections::HashSet;

/// Préfixe des images envoyées par `POST /admin/blog/images` (disque `public`).
pub const IMAGE_URL_PREFIX: &str = "/storage/blog/";

/// Dossier des images sur le disque `public`.
pub const IMAGE_DIR: &str = "blog";

/// `blog/abc.png`, sans remontée de dossier : un chemin rendu par l'upload.
pub fn is_uploaded_image_path(path: &str) -> bool {
    path.strip_prefix("blog/")
        .is_some_and(|name| !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.starts_with('.'))
}

/// Ne garde que les balises de l'éditeur ; une image doit venir de [`IMAGE_URL_PREFIX`].
pub fn sanitize(html: &str) -> String {
    let tags = HashSet::from([
        "p",
        "br",
        "h2",
        "h3",
        "strong",
        "em",
        "s",
        "code",
        "pre",
        "blockquote",
        "ul",
        "ol",
        "li",
        "a",
        "img",
        "hr",
    ]);

    ammonia::Builder::default()
        .tags(tags)
        .tag_attributes([("a", HashSet::from(["href"])), ("img", HashSet::from(["src", "alt"]))].into())
        .generic_attributes(HashSet::new())
        .url_schemes(HashSet::from(["http", "https", "mailto"]))
        .link_rel(Some("noopener noreferrer nofollow"))
        .attribute_filter(|element, attribute, value| match (element, attribute) {
            ("img", "src") if !value.starts_with(IMAGE_URL_PREFIX) => None,
            _ => Some(Cow::Borrowed(value)),
        })
        .clean(html)
        .to_string()
}

/// Le texte sans balises, pour savoir si l'article est vide.
pub fn is_blank(html: &str) -> bool {
    let text = ammonia::Builder::empty().clean(html).to_string();
    text.trim().is_empty() && !html.contains("<img")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_and_handlers_are_removed() {
        let clean =
            sanitize(r#"<p onclick="x()">Salut<script>alert(1)</script></p><a href="javascript:alert(1)">lien</a>"#);
        assert_eq!(clean, r#"<p>Salut</p><a rel="noopener noreferrer nofollow">lien</a>"#);
    }

    #[test]
    fn only_uploaded_images_are_kept() {
        let clean = sanitize(
            r#"<img src="/storage/blog/a.png" alt="a"><img src="https://evil.test/x.png"><img src="//evil.test/x.png">"#,
        );
        assert_eq!(clean, r#"<img src="/storage/blog/a.png" alt="a"><img><img>"#);
    }

    #[test]
    fn only_upload_paths_are_cover_paths() {
        assert!(is_uploaded_image_path("blog/abc.png"));
        assert!(!is_uploaded_image_path("blog/../.env"));
        assert!(!is_uploaded_image_path("avatars/a.png"));
        assert!(!is_uploaded_image_path("blog/"));
    }

    #[test]
    fn blank_content_is_detected() {
        assert!(is_blank("<p> </p><p><br></p>"));
        assert!(!is_blank("<p>Texte</p>"));
        assert!(!is_blank(r#"<img src="/storage/blog/a.png">"#));
    }
}
