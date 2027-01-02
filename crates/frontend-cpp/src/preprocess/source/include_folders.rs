//! Which folders can hold a file, by their listings. Opening a file that is
//! not there is slow on Windows, and a search tries every include folder
//! before the one that has the header. A listing is read once and is only
//! trusted to say that a name is absent.

use crate::compat::byte_hash::hash_bytes;
use crate::compat::byte_string::ByteString;
use crate::compat::file_input::{FolderNames, LISTS_FOLDERS, folder_names, path_prefix};
use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

type Name = Box<[u8]>;
type Names = HashSet<Name, BuildHasherDefault<NameHasher>>;
type ByName<T> = HashMap<Name, T, BuildHasherDefault<NameHasher>>;

/// Hashes one name. Every compile fills these tables with the names of
/// thousands of files, for which the standard hash is slow.
#[derive(Default)]
struct NameHasher(u64);

impl Hasher for NameHasher {
    fn write(&mut self, name: &[u8]) {
        self.0 = hash_bytes(name);
    }
    /// The length of the name, which its hash has already.
    fn write_usize(&mut self, _: usize) {}
    fn finish(&self) -> u64 {
        self.0
    }
}

#[derive(Default)]
pub struct IncludeFolders {
    /// `None` for a folder whose listing could not be read.
    listings: RefCell<ByName<Option<Rc<Names>>>>,
    /// The same listings by the folders as they are written.
    written: RefCell<ByName<Option<Rc<Names>>>>,
    order: OnceCell<SearchOrder>,
}

/// The first part of an included name in lower case, empty if it does not say
/// what the folder has to list.
pub struct IncludeStart(pub(super) Name);

impl IncludeStart {
    pub fn of(name: &[u8]) -> Self {
        let first = name.split(|&byte| separator(byte)).next().unwrap_or(b"");
        let listed = LISTS_FOLDERS && plain_name(first) && !may_be_short(first);
        Self(if listed {
            first.to_ascii_lowercase().into()
        } else {
            Name::default()
        })
    }
}

/// The include folders by the names that are directly in them.
struct SearchOrder {
    holders: ByName<Vec<u32>>,
    /// The folders without a listing, which are always tried.
    unlisted: Vec<u32>,
}

fn separator(byte: u8) -> bool {
    byte == b'/' || byte == b'\\'
}

/// Whether `path` starts at the root of a drive, where hosts have drives.
pub fn starts_at_drive(path: &[u8]) -> bool {
    cfg!(windows)
        && matches!(path, [letter, b':', next, ..]
            if letter.is_ascii_alphabetic() && separator(*next))
}

/// Whether Windows takes `name` as it is, apart from case. It reads streams in
/// some names and drops some endings.
fn plain_name(name: &[u8]) -> bool {
    let plain =
        |&byte: &u8| byte.is_ascii_graphic() && !b":*?<>|\"".contains(&byte) || byte == b' ';
    name.iter().all(plain) && !matches!(name.last(), None | Some(b'.' | b' '))
}

/// A short name such as `PROGRA~1` leads to a file that is listed by another.
fn may_be_short(name: &[u8]) -> bool {
    name.contains(&b'~')
}

/// The folder and the name in it of a path, in lower case and without the
/// steps that Windows removes before it looks. Steps that lead out of the
/// current folder stay in front. `None` if it has other parts.
fn folder_and_name(path: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let drive = matches!(path, [letter, b':', next, ..]
        if letter.is_ascii_alphabetic() && separator(*next));
    let rest = if drive { &path[3..] } else { path };
    if rest.first().copied().is_some_and(separator) {
        return None;
    }
    let mut folder = Vec::with_capacity(path.len() + 1);
    if drive {
        folder.extend([path[0].to_ascii_lowercase(), b':', b'/']);
    }
    // Where the last of the parts after the first `fixed` bytes starts.
    let last = |folder: &[u8], fixed: usize| {
        let end = folder.len().checked_sub(1).filter(|&end| end >= fixed)?;
        let slash = folder[fixed..end].iter().rposition(|&byte| byte == b'/');
        Some(fixed + slash.map_or(0, |at| at + 1))
    };
    let mut fixed = folder.len();
    for part in rest.split(|&byte| separator(byte)) {
        match part {
            b"" | b"." => {}
            b".." => {
                if let Some(start) = last(&folder, fixed) {
                    folder.truncate(start);
                } else if drive {
                    return None;
                } else {
                    folder.extend(b"../");
                    fixed = folder.len();
                }
            }
            _ if plain_name(part) => {
                folder.extend(part.iter().map(u8::to_ascii_lowercase));
                folder.push(b'/');
            }
            _ => return None,
        }
    }
    let start = last(&folder, fixed)?;
    folder.pop();
    let name = folder.split_off(start);
    Some((folder, name))
}

/// What the folder listings say of a path.
pub enum Listed {
    /// There is no file.
    Absent,
    /// There may be one. The plain form of its path, as `plain_path` gives it.
    Plain(Vec<u8>),
    Unknown,
}

/// One name for all the ways to write the path of a file, where paths can be
/// compared without looking at the file.
pub fn plain_path(path: &ByteString) -> Option<Vec<u8>> {
    if !LISTS_FOLDERS {
        return None;
    }
    let (mut folder, name) = folder_and_name(path_prefix(path).to_bytes())?;
    (!may_be_short(&name)).then(|| {
        folder.extend(name);
        folder
    })
}

impl IncludeFolders {
    /// False only if there is no file at `path`.
    pub fn may_hold(&self, path: &ByteString) -> bool {
        !matches!(self.look_up(path), Listed::Absent)
    }

    pub fn look_up(&self, path: &ByteString) -> Listed {
        if !LISTS_FOLDERS {
            return Listed::Unknown;
        }
        let Some((mut folder, name)) = folder_and_name(path_prefix(path).to_bytes()) else {
            return Listed::Unknown;
        };
        if may_be_short(&name) {
            Listed::Unknown
        } else if self.lists(&folder, &name) {
            folder.extend(name);
            Listed::Plain(folder)
        } else {
            Listed::Absent
        }
    }

    fn lists(&self, folder: &[u8], name: &[u8]) -> bool {
        if may_be_short(name) {
            return true;
        }
        if let Some(listing) = self.listings.borrow().get(folder) {
            return listing.as_ref().is_none_or(|names| names.contains(name));
        }
        let listing = if self.parent_lacks(folder) {
            Some(Names::default())
        } else {
            read_listing(folder)
        };
        let listing = listing.map(Rc::new);
        let found = listing.as_ref().is_none_or(|names| names.contains(name));
        self.listings.borrow_mut().insert(folder.into(), listing);
        found
    }

    /// Whether the folder, as written and with its separator, can hold a path
    /// that begins with `start`. It is asked for every includer of a header,
    /// so it does not take the path of the folder apart each time.
    pub fn may_start_at(&self, folder: &[u8], start: &IncludeStart) -> bool {
        if start.0.is_empty() {
            return true;
        }
        if let Some(listing) = self.written.borrow().get(folder) {
            return listing
                .as_ref()
                .is_none_or(|names| names.contains(&start.0));
        }
        let listing = folder_and_name(&[folder, b"x"].concat()).and_then(|(key, name)| {
            self.lists(&key, &name);
            self.listings.borrow().get(&key[..]).cloned().flatten()
        });
        let found = listing
            .as_ref()
            .is_none_or(|names| names.contains(&start.0));
        self.written.borrow_mut().insert(folder.into(), listing);
        found
    }

    /// Whether a listing that was read before shows that `folder` is missing.
    fn parent_lacks(&self, folder: &[u8]) -> bool {
        let Some((parent, name)) = folder_and_name(folder) else {
            return false;
        };
        let listings = self.listings.borrow();
        !may_be_short(&name)
            && matches!(listings.get(&parent[..]), Some(Some(names)) if !names.contains(&name[..]))
    }

    /// The first of `folders`, from the one at `from`, that can hold `name`.
    pub fn next_holder(
        &self,
        folders: &[ByteString],
        name: &ByteString,
        from: usize,
    ) -> Option<usize> {
        let all = || (from < folders.len()).then_some(from);
        if !LISTS_FOLDERS {
            return all();
        }
        let first = name.as_bytes().split(|&byte| separator(byte)).next();
        let Some(first) = first.filter(|first| plain_name(first) && !may_be_short(first)) else {
            return all();
        };
        let order = self.order.get_or_init(|| self.search_order(folders));
        let from = from as u32;
        let next = |list: &[u32]| {
            list.get(list.partition_point(|&index| index < from))
                .copied()
        };
        let holder = order.holders.get(&first.to_ascii_lowercase()[..]);
        let holder = holder.and_then(|list| next(list));
        let unlisted = next(&order.unlisted);
        let index = match (holder, unlisted) {
            (Some(left), Some(right)) => left.min(right),
            (left, right) => left.or(right)?,
        };
        Some(index as usize)
    }

    fn search_order(&self, folders: &[ByteString]) -> SearchOrder {
        let mut order = SearchOrder {
            holders: ByName::default(),
            unlisted: Vec::new(),
        };
        for (index, folder) in folders.iter().enumerate() {
            let index = index as u32;
            // A name in the folder leads to the key that `may_hold` uses.
            let mut path = path_prefix(folder).to_bytes().to_vec();
            path.extend(b"/x");
            let Some((key, name)) = folder_and_name(&path) else {
                order.unlisted.push(index);
                continue;
            };
            self.lists(&key, &name);
            match self.listings.borrow().get(&key[..]) {
                Some(Some(names)) => {
                    for name in names.iter() {
                        order.holders.entry(name.clone()).or_default().push(index);
                    }
                }
                _ => order.unlisted.push(index),
            }
        }
        order
    }
}

fn read_listing(folder: &[u8]) -> Option<Names> {
    let folder = if folder.is_empty() { b"." } else { folder };
    match folder_names(folder) {
        FolderNames::Known(names) => Some(
            names
                .into_iter()
                .map(|name| name.to_ascii_lowercase().into())
                .collect(),
        ),
        FolderNames::Missing => Some(Names::default()),
        FolderNames::Unknown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(path: &str) -> Option<(String, String)> {
        let (folder, name) = folder_and_name(path.as_bytes())?;
        Some((
            String::from_utf8(folder).unwrap(),
            String::from_utf8(name).unwrap(),
        ))
    }

    #[test]
    fn a_path_is_split_as_windows_reads_it() {
        let pair = |folder: &str, name: &str| Some((folder.to_owned(), name.to_owned()));
        assert_eq!(split("D:\\A/./b\\..//C.h"), pair("d:/a/", "c.h"));
        assert_eq!(split("C.h"), pair("", "c.h"));
        assert_eq!(split("../a/../../B/c.h"), pair("../../b/", "c.h"));
        assert_eq!(split("a b/c"), pair("a b/", "c"));
        assert_eq!(split("d:/PROGRA~1/c.h"), pair("d:/progra~1/", "c.h"));
        for other in [
            "",
            "D:/",
            "..",
            "../..",
            "d:/../c.h",
            "/c.h",
            "//host/share/c.h",
            "D:c.h",
            "a/c.h.",
            "a/c.h ",
            "a/c.h:s",
            "a/\u{e9}.h",
        ] {
            assert_eq!(split(other), None, "{other}");
        }
    }

    #[test]
    fn a_path_has_one_plain_form() {
        let plain = |path: &str| plain_path(&ByteString::from_bytes(path.as_bytes()).unwrap());
        let expected = LISTS_FOLDERS.then(|| b"../a/c.h".to_vec());
        for path in ["../a/c.h", "..\\A\\.\\b/../C.h"] {
            assert_eq!(plain(path), expected, "{path}");
        }
        for other in ["a/LONGNA~1.H", "//host/share/c.h"] {
            assert_eq!(plain(other), None, "{other}");
        }
    }

    #[test]
    fn a_search_skips_only_folders_without_the_name() {
        let root = std::env::temp_dir().join(format!("urc-folders-{}", std::process::id()));
        for folder in ["one", "two/Sub", "three/Sub"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("three/Sub/A.h"), "").unwrap();
        let path = |rest: &str| {
            ByteString::from_bytes(root.join(rest).to_str().unwrap().as_bytes()).unwrap()
        };
        let order = [path("one"), path("two"), path("gone"), path("three")];
        let name = |name: &str| ByteString::from_bytes(name.as_bytes()).unwrap();
        let folders = IncludeFolders::default();
        let mut tried = Vec::new();
        let mut at = 0;
        while let Some(index) = folders.next_holder(&order, &name("sub/a.H"), at) {
            tried.push(index);
            at = index + 1;
        }
        assert!(folders.may_hold(&path("three/sub/../SUB/a.h")));
        assert!(folders.may_hold(&path("two/sub/LONGNA~1.H")));
        if LISTS_FOLDERS {
            assert_eq!(tried, [1, 3]);
            assert!(!folders.may_hold(&path("two/sub/a.h")));
            assert!(!folders.may_hold(&path("gone/deeper/a.h")));
            assert_eq!(folders.next_holder(&order, &name("none.h"), 0), None);
        } else {
            assert_eq!(tried, [0, 1, 2, 3]);
        }
        assert_eq!(folders.next_holder(&order, &name("../none.h"), 2), Some(2));
        std::fs::remove_dir_all(root).unwrap();
    }
}
