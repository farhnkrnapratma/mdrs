use std::sync::OnceLock;

const LUCIDE: &str = include_str!("icons/lucide.txt");

const BOOTSTRAP: &str = include_str!("icons/bootstrap.txt");

fn lucide_nodes(name: &str) -> Option<&'static str> {
    static ENTRIES: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    let entries = ENTRIES.get_or_init(|| {
        LUCIDE
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    });
    entries
        .binary_search_by(|(entry, _)| (*entry).cmp(name))
        .ok()
        .map(|index| entries[index].1)
}

fn is_bootstrap(name: &str) -> bool {
    static NAMES: OnceLock<Vec<&str>> = OnceLock::new();
    NAMES
        .get_or_init(|| BOOTSTRAP.lines().collect())
        .binary_search(&name)
        .is_ok()
}

fn is_icon_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

fn lucide(name: &str) -> String {
    match lucide_nodes(name).filter(|_| is_icon_name(name)) {
        Some(nodes) => format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"mdrs-icon mdrs-icon-{name}\" aria-hidden=\"true\">{nodes}</svg>"
        ),
        None => String::new(),
    }
}

fn bootstrap(name: &str) -> String {
    if is_bootstrap(name) {
        format!("<i class=\"mdrs-icon bi bi-{name}\" aria-hidden=\"true\"></i>")
    } else {
        String::new()
    }
}

pub(crate) fn markup(value: &str) -> String {
    let key = value.trim().to_lowercase();
    if let Some(name) = key.strip_prefix("lucide-").filter(|name| !name.is_empty()) {
        return lucide(name);
    }
    if let Some(name) = key.strip_prefix("bi-").filter(|name| !name.is_empty()) {
        return bootstrap(name);
    }
    let svg = lucide(&key);
    if svg.is_empty() { bootstrap(&key) } else { svg }
}

pub(crate) fn declared(markdown: &str) -> Vec<String> {
    let lower = markdown.to_ascii_lowercase();
    let mut names = Vec::new();
    for (at, _) in lower.match_indices("icon=\"") {
        let boundary = markdown[..at]
            .chars()
            .next_back()
            .is_none_or(|ch| !(ch.is_alphanumeric() || ch == '_'));
        let start = at + 6;
        let Some(length) = markdown[start..].find('"') else {
            continue;
        };
        let value = &markdown[start..start + length];
        if boundary && !value.trim().is_empty() && !names.iter().any(|name| name == value) {
            names.push(value.to_owned());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_lucide_then_bootstrap_icons() {
        let rocket = markup(" Rocket ");
        assert!(rocket.starts_with("<svg"), "{rocket}");
        assert!(rocket.contains("class=\"mdrs-icon mdrs-icon-rocket\""));
        assert!(rocket.contains("<path d=\"M12 15v5s3.03-.55 4-2"));
        assert_eq!(markup("lucide-rocket"), rocket);
        assert_eq!(
            markup("bi-alarm"),
            "<i class=\"mdrs-icon bi bi-alarm\" aria-hidden=\"true\"></i>"
        );
        assert_eq!(markup("alarm"), markup("bi-alarm"));
        assert_eq!(markup("lucide-alarm-x"), lucide("alarm-x"));
        for missing in [
            "nope-nope",
            "bi-rocket-x-y",
            "lucide-",
            "lucide-not-real",
            "a--b",
            "-a",
            "",
        ] {
            assert_eq!(markup(missing), "", "{missing}");
        }
        assert!(!is_icon_name("a_b"));
    }

    #[test]
    fn collects_declared_icon_values() {
        assert_eq!(
            declared(
                "x ICON=\"rocket\" myicon=\"no\" icon=\" \" icon=\"rocket\" (icon=\"list\") icon=\"open"
            ),
            ["rocket", "list"]
        );
    }
}
