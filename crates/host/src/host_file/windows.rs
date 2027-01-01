// SPDX-License-Identifier: Apache-2.0
//! Files on Windows, whose C library reads paths in the system's code page
//! and changes line ends. The standard library does neither.

use super::{FileStamp, FolderNames, HostStat, RegularFile, stamp_of, zeroed_window};
use std::ffi::{CStr, c_int, c_void};
use std::fs::{File, OpenOptions};
use std::io::{Error, Read, Write};
use std::mem::MaybeUninit;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;

/// No call of Windows is interrupted.
pub(super) const EINTR: c_int = c_int::MIN;
/// `ERROR_IO_DEVICE`.
pub const EIO: c_int = 1117;

/// The path that a C string of UTF-8 names.
fn named(path: &CStr) -> Option<&str> {
    path.to_str().ok()
}

/// `WIN32_FILE_ATTRIBUTE_DATA`: nine 32-bit words. The first has the
/// attributes, 5 and 6 when the file was written, low half first, and 7 and 8
/// its size, high half first.
type FileAttributes = [u32; 9];

/// `BY_HANDLE_FILE_INFORMATION`: thirteen 32-bit words, of which the volume's
/// number is at 7 and the two halves of the file's number are at 11 and 12.
type FileInformation = [u32; 13];

// SAFETY: these are the declarations of kernel32, with the records as words.
// It writes a record during the call and keeps no pointer.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileInformationByHandle(file: *mut c_void, information: *mut FileInformation) -> c_int;
    fn GetFileAttributesExW(name: *const u16, level: c_int, data: *mut FileAttributes) -> c_int;
}

/// The volume and the number of an open file or folder, by which the C++
/// preprocessor knows a header or a search folder that it had before.
fn identity(file: &File) -> Option<(u64, u64)> {
    let mut words: FileInformation = [0; 13];
    // SAFETY: the handle is open for the call, and the record is writable and
    // has the size and the alignment that the system expects.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut words) } == 0 {
        return None;
    }
    Some((
        u64::from(words[7]),
        u64::from(words[11]) << 32 | u64::from(words[12]),
    ))
}

/// From 1601 in units of 100 ns to 1970 in seconds and nanoseconds.
fn since_1970(time: u64) -> (i64, i64) {
    (
        (time / 10_000_000) as i64 - 11_644_473_600,
        (time % 10_000_000 * 100) as i64,
    )
}

/// The stamp of the regular file at `path`. It is asked for thousands of
/// files, and opening each of them takes twice as long.
pub fn stat_stamp(path: &CStr) -> Option<FileStamp> {
    const FOLDER: u32 = 0x10;
    const LEADS_ELSEWHERE: u32 = 0x400;
    // Longer names need the form that the standard library gives them.
    const LONGEST: usize = 240;
    let name = named(path)?;
    let mut words: FileAttributes = [0; 9];
    if name.len() <= LONGEST {
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: the name is terminated, and the record is writable and has
        // the size and the alignment that the system expects at level 0.
        if unsafe { GetFileAttributesExW(wide.as_ptr(), 0, &mut words) } == 0 {
            return None;
        }
        if words[0] & LEADS_ELSEWHERE == 0 {
            let pair =
                |high: usize, low: usize| u64::from(words[high]) << 32 | u64::from(words[low]);
            return (words[0] & FOLDER == 0).then(|| FileStamp {
                size: pair(7, 8) as i64,
                written: since_1970(pair(6, 5)),
            });
        }
    }
    stamp_of(&stat_path(path)?)
}

/// What the C library's `stat` says that the compiler uses, with the numbers
/// that `stat` itself leaves out on Windows.
pub fn stat_path(path: &CStr) -> Option<HostStat> {
    const FOLDER: u32 = 0o040_755;
    const REGULAR: u32 = 0o100_644;
    // A folder can only be opened with this flag, and neither needs access.
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    let file = OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(named(path)?)
        .ok()?;
    let metadata = file.metadata().ok()?;
    let (device, inode) = identity(&file)?;
    let read = since_1970(metadata.last_access_time());
    let written = since_1970(metadata.last_write_time());
    Some(HostStat {
        device,
        inode,
        links: 1,
        mode: if metadata.is_dir() { FOLDER } else { REGULAR },
        size: metadata.len() as i64,
        times: [read.0, read.1, written.0, written.1, written.0, written.1],
        ..HostStat::default()
    })
}

/// Opening the file is most of the cost of its numbers, so it stays open. A
/// folder cannot be opened this way.
pub fn find_regular(path: &CStr) -> Option<RegularFile> {
    let file = open_read_only(path)?;
    let (device, inode) = identity(&file)?;
    Some(RegularFile {
        device,
        inode,
        opened: Some(file),
    })
}

/// A failed open costs more here than a share of its folder's listing.
pub const LISTS_FOLDERS: bool = true;

/// The names of everything in the folder at a path of UTF-8.
pub fn folder_names(path: &[u8]) -> FolderNames {
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const ERROR_PATH_NOT_FOUND: i32 = 3;
    const ERROR_DIRECTORY: i32 = 267;
    let Ok(path) = std::str::from_utf8(path) else {
        return FolderNames::Unknown;
    };
    let names = std::fs::read_dir(path).and_then(|entries| {
        entries
            .map(|entry| Ok(entry?.file_name().into_encoded_bytes().into()))
            .collect()
    });
    match names {
        Ok(names) => FolderNames::Known(names),
        Err(error) => match error.raw_os_error() {
            Some(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_DIRECTORY) => {
                FolderNames::Missing
            }
            _ => FolderNames::Unknown,
        },
    }
}

#[inline]
pub fn open_read_only(path: &CStr) -> Option<File> {
    File::open(named(path)?).ok()
}

/// Windows has no files whose opening waits for another process.
#[inline]
pub fn open_nonblocking_read(path: &CStr) -> Option<File> {
    open_read_only(path)
}

/// One read into an uninitialized window, with the system's error.
#[inline]
pub(super) fn read_once(mut file: &File, output: &mut [MaybeUninit<u8>]) -> Result<usize, c_int> {
    file.read(zeroed_window(output))
        .map_err(|error| error.raw_os_error().unwrap_or(EIO))
}

/// The system's text for an error, with a terminator, which `storage` has
/// room for. The result is the text's length and the next window size. When a
/// message does not fit, its contents are not published.
pub fn errno_window(code: c_int, storage: &mut [u8]) -> (usize, usize) {
    let window = storage.len().checked_sub(1).expect("missing terminator");
    let message = Error::from_raw_os_error(code).to_string();
    let text = message.split(" (os error").next().unwrap_or_default();
    if text.len() > window {
        return (0, text.len());
    }
    storage[..text.len()].copy_from_slice(text.as_bytes());
    storage[text.len()] = 0;
    (text.len(), window)
}

/// Stores where a symbolic link leads, as far as there is room. The length
/// is negative if `path` is no link.
#[inline]
pub fn read_link(path: &CStr, target: &mut [u8]) -> isize {
    let link = named(path).and_then(|path| std::fs::read_link(path).ok());
    let Some(link) = link.as_ref().and_then(|link| link.to_str()) else {
        return -1;
    };
    let length = link.len().min(target.len());
    target[..length].copy_from_slice(&link.as_bytes()[..length]);
    length as isize
}

/// Owns a file open for writing, or nothing after a failure. The compiler
/// releases its pending buffer before explicitly closing this handle.
pub struct OutputDescriptor(Option<File>);

impl OutputDescriptor {
    #[inline]
    pub fn create(path: &CStr) -> Self {
        Self(named(path).and_then(|path| File::create(path).ok()))
    }

    #[inline]
    pub fn is_open(&self) -> bool {
        self.0.is_some()
    }

    /// One write with no retry: how much was written, or a negative number.
    #[inline]
    pub fn write_once(&self, bytes: &[u8]) -> isize {
        let written = self.0.as_ref().map(|mut file| file.write(bytes));
        match written {
            Some(Ok(count)) => count as isize,
            _ => -1,
        }
    }

    /// The first segment alone: what is left of both goes by another write.
    #[inline]
    pub fn write_pair(&self, first: &[u8], second: &[u8]) -> isize {
        self.write_once(if first.is_empty() { second } else { first })
    }

    /// Gives the file up. Windows tells of no failure here.
    #[inline]
    pub fn close(&mut self) -> bool {
        self.0.take().is_some()
    }
}

/// Nothing to do: on Windows a file's name says whether it is a program.
#[inline(always)]
pub fn make_executable(_: &CStr) -> c_int {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn place(name: &str) -> CString {
        let path = std::env::temp_dir().join(format!("urc-{name}-{}", std::process::id()));
        CString::new(path.to_str().expect("a name")).expect("a name")
    }

    #[test]
    fn bytes_come_back_as_they_were_written() {
        let path = place("wörter");
        let mut output = OutputDescriptor::create(&path);
        assert_eq!(output.write_once(b"a\n"), 2);
        assert_eq!(output.write_pair(b"\x1a", b"left"), 1);
        assert!(output.close() && !output.close() && !output.is_open());
        assert_eq!(output.write_once(b"late"), -1);

        let record = stat_path(&path).expect("a file");
        assert_eq!((record.mode & 0o170_000, record.size), (0o100_000, 3));
        assert!(record.times[2] > 1_700_000_000);
        assert_eq!(stat_stamp(&path), stamp_of(&record));
        assert!(stat_stamp(&path).is_some());
        let file = open_read_only(&path).expect("a file");
        let mut window = [MaybeUninit::uninit(); 8];
        assert_eq!(
            super::super::fill_prefix(&file, &mut window),
            Ok(&b"a\n\x1a"[..])
        );
        assert_eq!(read_link(&path, &mut [0; 8]), -1);
        // Two files differ, and so do a file and its folder.
        let named_folder =
            CString::new(std::env::temp_dir().to_str().expect("a name")).expect("a name");
        let folder = stat_path(&named_folder).expect("a folder");
        assert_eq!(folder.mode & 0o170_000, 0o040_000);
        assert_eq!(stat_stamp(&named_folder), None);
        assert_ne!((record.device, record.inode), (folder.device, folder.inode));
        let again = stat_path(&path).expect("a file");
        assert_eq!((record.device, record.inode), (again.device, again.inode));
        // The name of an open file stays until it is closed.
        drop(file);
        std::fs::remove_file(named(&path).expect("a name")).expect("the file");
        assert!(stat_path(&path).is_none() && open_nonblocking_read(&path).is_none());
        assert_eq!(stat_stamp(&path), None);
    }

    #[test]
    fn a_message_that_does_not_fit_asks_for_its_room() {
        let mut storage = [1; 200];
        let (length, window) = errno_window(2, &mut storage);
        assert!(length > 8 && window == 199 && storage[length] == 0);
        assert_eq!(errno_window(2, &mut storage[..8]), (0, length));
    }
}
