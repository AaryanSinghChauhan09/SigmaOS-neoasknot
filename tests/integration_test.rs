//! Integration tests for sigmaos-neoasknot.

use neoasknot::{parse_entries, scan_tree};

#[test]
fn test_parse_multi_entry_yaml() {
    let text = "children:\n  - name: a\n    description: A\n    href: https://a\n  - name: b\n    description: B\n    href: https://b\n";
    let e = parse_entries(text).unwrap();
    assert_eq!(e.len(), 2);
    assert_eq!(e[1].href, "https://b");
}

#[test]
fn test_tree_search_and_get() {
    let dir = tempfile::tempdir().unwrap();
    let g = dir.path().join("Arch_Linux/tree/children/coding");
    std::fs::create_dir_all(&g).unwrap();
    std::fs::write(
        g.join("Bash.yaml"),
        "children:\n  - name: bash\n    description: GNU shell\n    href: https://gnu.org\n",
    )
    .unwrap();
    let tree = scan_tree(dir.path()).unwrap();
    assert_eq!(tree.search("shell").len(), 1);
    assert!(tree.get("Arch_Linux/coding").is_some());
    assert!(tree.get("Arch_Linux/missing").is_none());
}
