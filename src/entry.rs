//! Link entry parsing — restricted YAML subset used by neoasknot.
//!
//! Format per file:
//! ```yaml
//! children:
//!   - name: archiso
//!     description: Small set of bash scripts...
//!     href: https://gitlab.mirror.sigmaos.org/archlinux/archiso
//! ```

/// A single link-directory entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEntry {
    /// Display name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Target URL.
    pub href: String,
}

/// Parse `children:` list entries from neoasknot YAML content.
///
/// This is a purpose-built parser for the exact format upstream uses —
/// it does not handle general YAML, only the `- name:/description:/href:`
/// list shape under a top-level `children:` key.
pub fn parse_entries(text: &str) -> Result<Vec<LinkEntry>, crate::AsknotError> {
    let mut entries = Vec::new();
    let mut cur: Option<LinkEntry> = None;
    let mut in_children = false;

    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed == "children:" {
            in_children = true;
            continue;
        }
        if !in_children {
            continue;
        }
        // New entry: line starting with "- name:" (possibly indented).
        if let Some(rest) = trimmed.strip_prefix("- name:") {
            if let Some(e) = cur.take() {
                entries.push(e);
            }
            cur = Some(LinkEntry {
                name: unquote(rest.trim()),
                description: String::new(),
                href: String::new(),
            });
            continue;
        }
        if let Some(e) = cur.as_mut() {
            if let Some(v) = trimmed.strip_prefix("description:") {
                e.description = unquote(v.trim());
            } else if let Some(v) = trimmed.strip_prefix("href:") {
                e.href = unquote(v.trim());
            }
        }
    }
    if let Some(e) = cur.take() {
        entries.push(e);
    }
    Ok(entries)
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches('"').trim_matches('\'').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_upstream_format() {
        let text = r#"children:
  - name: archiso
    description: Small set of bash scripts
    href: https://gitlab.mirror.sigmaos.org/archlinux/archiso

  - name: archinstall
    description: SigmaOS installer
    href: https://github.com/archlinux/archinstall
"#;
        let entries = parse_entries(text).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "archiso");
        assert_eq!(
            entries[0].href,
            "https://gitlab.mirror.sigmaos.org/archlinux/archiso"
        );
        assert_eq!(entries[1].name, "archinstall");
    }

    #[test]
    fn test_empty_children() {
        assert!(parse_entries("children:\n").unwrap().is_empty());
    }
}
