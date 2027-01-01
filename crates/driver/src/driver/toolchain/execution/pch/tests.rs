//! The key and the manifest of a precompiled header: each way in which a
//! compile could read another prefix than the saved one is noticed.

use super::*;

fn bytes(text: &str) -> ByteString {
    ByteString::from_bytes(text.as_bytes()).unwrap()
}

/// A folder of its own with `old/`, `late/` and `added/` in it, and a saved
/// prefix that searched `old` then `late` for `a.h` and `b/c.h`.
struct Prefix {
    root: std::path::PathBuf,
    info: Info,
}

impl Prefix {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("urc-pch-{name}-{}", std::process::id()));
        for folder in ["old", "late/b", "added"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("old/a.h"), "one").unwrap();
        std::fs::write(root.join("late/b/c.h"), "two").unwrap();
        let mut prefix = Self {
            root,
            info: Info::default(),
        };
        let folders = prefix.folders(&["old", "late"]);
        let listings = IncludeFolders::default();
        let info = &mut prefix.info;
        info.key = vec![b"-DX=1".to_vec()];
        info.folders = copies(&folders);
        info.system = 2;
        for (name, start) in [
            ("a.h", SearchStart::Quoted),
            ("b/c.h", SearchStart::Angled),
            ("none.h", SearchStart::Quoted),
        ] {
            let found = holder(
                &listings,
                &mut Listed::default(),
                &folders,
                name.as_bytes(),
                0,
            )
            .unwrap();
            info.searches
                .push((name.into(), start, found.map(|at| at as u32)));
        }
        for (folder, there) in [("old/a.h", true), ("late/b/c.h", true), ("old/d.h", false)] {
            let path = joined(prefix.root.to_str().unwrap().as_bytes(), folder.as_bytes()).unwrap();
            let seen = stamp(&path);
            assert_eq!(seen.is_some(), there);
            prefix.info.files.push((path.as_bytes().to_vec(), seen));
        }
        prefix
    }

    fn folders(&self, names: &[&str]) -> Vec<ByteString> {
        let path = |name: &&str| bytes(self.root.join(name).to_str().unwrap());
        names.iter().map(path).collect()
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.root.join(name), text).unwrap();
    }

    /// Why a compile with the saved options that searches `names` may not use
    /// the prefix.
    fn with(&self, names: &[&str]) -> Option<String> {
        let folders = self.folders(names);
        let current = Info {
            key: self.info.key.clone(),
            ..Info::default()
        };
        stale(&self.info, &current, &folders, (0, folders.len())).unwrap()
    }
}

impl Drop for Prefix {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn words_that_change_a_header_are_in_the_key() {
    for word in [
        "-DA",
        "-U",
        "-std=c++20",
        "-O2",
        "--target=x",
        "-fms-extensions",
        "-nostdinc",
        "-g",
    ] {
        assert!(key_word(word.as_bytes()), "{word}");
    }
    for word in [
        "a.cpp",
        "-",
        "-o",
        "-c",
        "-x",
        "-include",
        "-include-pch",
        "-fsyntax-only",
        "-MD",
        "-MF",
        "-Iinc",
        "-I",
        "-isystem",
        "-iquote",
        "-w",
        "-Wno-x",
    ] {
        assert!(!key_word(word.as_bytes()), "{word}");
    }
}

#[test]
fn what_a_file_says_is_read_back_whole_or_not_at_all() {
    let prefix = Prefix::new("encode");
    let encoded = prefix.info.encode();
    assert_eq!(Info::decode(&encoded).unwrap(), prefix.info);
    for len in 0..encoded.len() {
        assert_eq!(Info::decode(&encoded[..len]), None, "cut at {len}");
    }
}

#[test]
fn an_unchanged_tree_serves_more_folders() {
    let prefix = Prefix::new("same");
    assert_eq!(prefix.with(&["old", "late"]), None);
    assert_eq!(prefix.with(&["added", "old", "added", "late"]), None);
}

#[test]
fn the_order_of_folders_counts_where_a_search_sees_it() {
    let mut prefix = Prefix::new("order");
    assert_eq!(prefix.with(&["late", "old"]), None);
    // `#include_next <b/c.h>` from a file in `old`.
    prefix
        .info
        .searches
        .push((b"b/c.h".to_vec(), SearchStart::After(0), Some(1)));
    assert_eq!(prefix.with(&["added", "old", "late"]), None);
    assert!(prefix.with(&["late", "old"]).unwrap().contains("b/c.h"));
    let prefix = Prefix::new("order-hidden");
    prefix.write("late/a.h", "other");
    assert_eq!(prefix.with(&["old", "late"]), None);
    assert!(prefix.with(&["late", "old"]).unwrap().contains("a.h"));
}

#[test]
fn other_folders_or_options_are_noticed() {
    let prefix = Prefix::new("options");
    assert!(prefix.with(&["old"]).unwrap().contains("b/c.h"));
    let current = Info::default();
    let folders = prefix.folders(&["old", "late"]);
    let reason = stale(&prefix.info, &current, &folders, (0, 2)).unwrap();
    assert!(reason.unwrap().contains("the options differ in "));
}

#[test]
fn an_added_folder_that_hides_a_header_is_noticed() {
    let prefix = Prefix::new("shadow");
    prefix.write("added/a.h", "other");
    assert!(
        prefix
            .with(&["added", "old", "late"])
            .unwrap()
            .contains("a.h")
    );
    // After the folder that has it, it hides nothing.
    assert_eq!(prefix.with(&["old", "added", "late"]), None);
}

#[test]
fn a_header_generated_later_is_noticed() {
    let prefix = Prefix::new("generated");
    prefix.write("late/none.h", "new");
    assert!(prefix.with(&["old", "late"]).unwrap().contains("none.h"));
    let prefix = Prefix::new("generated-first");
    prefix.write("old/d.h", "new");
    assert!(prefix.with(&["old", "late"]).unwrap().ends_with("appeared"));
}

#[test]
fn a_changed_or_removed_header_is_noticed() {
    let prefix = Prefix::new("changed");
    prefix.write("old/a.h", "longer");
    assert!(prefix.with(&["old", "late"]).unwrap().ends_with("changed"));
    let prefix = Prefix::new("removed");
    std::fs::remove_file(prefix.root.join("late/b/c.h")).unwrap();
    assert!(prefix.with(&["old", "late"]).unwrap().ends_with("changed"));
}

#[test]
fn the_order_of_macro_names_does_not_matter() {
    let key =
        |words: &[&str]| ordered_macros(words.iter().map(|w| w.as_bytes().to_vec()).collect());
    let saved = key(&["-O2", "-D", "A=1", "-DB", "-U", "C"]);
    assert_eq!(saved, key(&["-UC", "-DB", "-O2", "-DA=1"]));
    assert_eq!(saved, key(&["-DA=2", "-DB", "-O2", "-UC", "-DA=1"]));
    assert_ne!(saved, key(&["-DA=1", "-DB", "-O2", "-UC", "-DA=2"]));
    assert_ne!(saved, key(&["-DA=1", "-DB", "-O2", "-DC"]));
}
