//! SigmaOS neoasknot component.
//!
//! Rust implementation of `archlinux/neoasknot`: the contribution landing
//! page for Arch Linux — a SvelteKit static site organized as a link
//! directory (`content/Arch_Linux/tree/children/<category>/<entry>.yaml`).
//!
//! Each YAML file lists `children:` entries with `name`, `description`,
//! `href`. This port implements the content model: tree scanning, entry
//! parsing, and path→entry lookup.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod entry;
pub mod error;
pub mod tree;

pub use entry::{LinkEntry, parse_entries};
pub use error::AsknotError;
pub use tree::{LinkTree, TreeNode, scan_tree};
