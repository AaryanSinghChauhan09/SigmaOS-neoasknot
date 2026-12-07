//! Link-directory tree scanning.
//!
//! Layout: `<content_root>/<Section>/tree/children/<group>/<name>.yaml`.
//! Each yaml file contributes [`LinkEntry`] items to the tree node keyed
//! by `<section>/<group>/<name>`.

use std::collections::BTreeMap;
use std::path::Path;

use crate::entry::{parse_entries, LinkEntry};
use crate::AsknotError;

/// A tree node: directory path → entries.
#[derive(Debug, Default)]
pub struct TreeNode {
    /// Entries in this node.
    pub entries: Vec<LinkEntry>,
    /// Child nodes keyed by name.
    pub children: BTreeMap<String, TreeNode>,
}

/// The full link tree.
#[derive(Debug, Default)]
pub struct LinkTree {
    /// Top-level nodes keyed by path (`Arch_Linux`, ...).
    pub roots: BTreeMap<String, TreeNode>,
}

fn self_search(node: &TreeNode, prefix: &str, q: &str, out: &mut Vec<(LinkEntry, String)>) {
    for e in &node.entries {
        if e.name.to_lowercase().contains(q) || e.description.to_lowercase().contains(q) {
            out.push((e.clone(), prefix.to_string()));
        }
    }
    for (name, child) in &node.children {
        self_search(child, &format!("{prefix}/{name}"), q, out);
    }
}

impl LinkTree {
    /// Look up a node by slash-separated path.
    pub fn get(&self, path: &str) -> Option<&TreeNode> {
        let mut node = self.roots.get(path.split('/').next()?)?;
        for part in path.split('/').skip(1) {
            node = node.children.get(part)?;
        }
        Some(node)
    }

    /// Find entries whose name/description contains `query`.
    pub fn search(&self, query: &str) -> Vec<(LinkEntry, String)> {
        let q = query.to_lowercase();
        let mut out = Vec::new();
        for (root, node) in &self.roots {
            self_search(node, root, &q, &mut out);
        }
        out
    }
}

/// Scan a content root for `tree/children/**/*.yaml` files.
pub fn scan_tree(content_root: &Path) -> Result<LinkTree, AsknotError> {
    let mut tree = LinkTree::default();
    // Expected layout: <root>/<Section>/tree/children/<group>/<name>.yaml
    for section_entry in std::fs::read_dir(content_root)? {
        let section_entry = section_entry?;
        let section_dir = section_entry.path();
        if !section_dir.is_dir() {
            continue;
        }
        let section = section_entry.file_name().to_string_lossy().to_string();
        let children_dir = section_dir.join("tree").join("children");
        if !children_dir.is_dir() {
            continue;
        }
        let root_node = tree.roots.entry(section.clone()).or_default();
        scan_children(&children_dir, root_node)?;
    }
    Ok(tree)
}

fn scan_children(dir: &Path, node: &mut TreeNode) -> Result<(), AsknotError> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            let child = node.children.entry(name).or_default();
            scan_children(&path, child)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("yaml")
            || path.extension().and_then(|e| e.to_str()) == Some("yml")
        {
            let text = std::fs::read_to_string(&path)?;
            let entries = parse_entries(&text)
                .map_err(|e| AsknotError::Parse(path.display().to_string(), e.to_string()))?;
            node.entries.extend(entries);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scan_fixture() {
        let dir = tempfile::tempdir().unwrap();
        let g = dir.path().join("Arch_Linux/tree/children/coding");
        std::fs::create_dir_all(&g).unwrap();
        std::fs::write(
            g.join("Bash.yaml"),
            "children:\n  - name: bash\n    description: GNU shell\n    href: https://gnu.org\n",
        )
        .unwrap();
        let tree = scan_tree(dir.path()).unwrap();
        let node = tree.get("Arch_Linux/coding").unwrap();
        assert_eq!(node.entries.len(), 1);
        assert_eq!(node.entries[0].name, "bash");
    }

    #[test]
    fn test_search() {
        let dir = tempfile::tempdir().unwrap();
        let g = dir.path().join("S/tree/children/dev");
        std::fs::create_dir_all(&g).unwrap();
        std::fs::write(
            g.join("x.yaml"),
            "children:\n  - name: rust\n    description: Rust language\n    href: https://rust-lang.org\n",
        )
        .unwrap();
        let tree = scan_tree(dir.path()).unwrap();
        let hits = tree.search("rust");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0.name, "rust");
    }
}
