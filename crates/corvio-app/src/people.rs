//! Several people on one computer. Each has a folder with settings, progress,
//! playlists and recordings of their own. The first person's is the main
//! folder itself, so nothing had to move when others became possible.
//!
//! ```text
//! Corvio/corvio.db, name.txt, face.png      the first person
//! Corvio/People/2/corvio.db, name.txt ...   the second
//! Corvio/person.txt                         who is using it: "2", or nothing
//! ```

use std::path::{Path, PathBuf};

use corvio_core::store::Store;

const PEOPLE: &str = "People";
const NOW: &str = "person.txt";

pub struct Person {
    pub dir: PathBuf,
    pub name: String,
}

impl Person {
    fn read(dir: PathBuf) -> Self {
        let name = std::fs::read_to_string(dir.join("name.txt")).unwrap_or_default();
        Self {
            name: tidy(&name),
            dir,
        }
    }

    pub fn face(&self) -> PathBuf {
        self.dir.join("face.png")
    }
}

/// One line that fits below a picture.
fn tidy(name: &str) -> String {
    let line = name.lines().next().unwrap_or_default();
    line.trim().chars().take(24).collect()
}

/// The first person, then the others in the order they came.
pub fn all(root: &Path) -> Vec<Person> {
    let mut rest: Vec<u32> = std::fs::read_dir(root.join(PEOPLE))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| f.file_name().to_str()?.parse().ok())
        .collect();
    rest.sort();
    let dirs = rest
        .into_iter()
        .map(|n| root.join(PEOPLE).join(n.to_string()))
        .filter(|d| d.join("corvio.db").exists());
    std::iter::once(root.to_path_buf())
        .chain(dirs)
        .map(Person::read)
        .collect()
}

/// The folder of whoever uses Corvio now.
pub fn current(root: &Path) -> PathBuf {
    let n = std::fs::read_to_string(root.join(NOW)).ok();
    let n: Option<u32> = n.and_then(|n| n.trim().parse().ok());
    n.map(|n| root.join(PEOPLE).join(n.to_string()))
        .filter(|d| d.join("corvio.db").exists())
        .unwrap_or_else(|| root.to_path_buf())
}

/// From the next start on, Corvio belongs to them.
pub fn choose(root: &Path, dir: &Path) -> std::io::Result<()> {
    let n = if dir == root { None } else { dir.file_name() };
    let n = n.unwrap_or_default().to_string_lossy();
    std::fs::write(root.join(NOW), n.as_bytes())
}

/// Someone new, who finds the same music and nothing of the others.
pub fn add(root: &Path, from: &Store) -> anyhow::Result<PathBuf> {
    let people = root.join(PEOPLE);
    std::fs::create_dir_all(&people)?;
    let mut n = 2;
    // Making the folder fails if it is there, so none is used twice.
    let dir = loop {
        let dir = people.join(n.to_string());
        match std::fs::create_dir(&dir) {
            Ok(()) => break dir,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e.into()),
        }
    };
    from.only_music(&dir.join("corvio.db"))?;
    Ok(dir)
}

pub fn rename(dir: &Path, name: &str) -> std::io::Result<()> {
    std::fs::write(dir.join("name.txt"), tidy(name))
}

/// Someone else's folder goes to the recycle bin. Never the first person's,
/// which holds the others, nor that of whoever uses Corvio now.
pub fn remove(root: &Path, dir: &Path) -> std::io::Result<()> {
    let other = all(root).iter().skip(1).any(|p| p.dir == dir);
    if !other || dir == current(root) {
        return Err(std::io::Error::other("it is in use"));
    }
    #[cfg(all(windows, not(test)))]
    return to_bin(dir);
    #[cfg(not(all(windows, not(test))))]
    std::fs::remove_dir_all(dir)
}

#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))]
fn to_bin(dir: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    /// SHFILEOPSTRUCTW, as it is on 64-bit Windows.
    #[repr(C)]
    struct Job {
        window: isize,
        what: u32,
        from: *const u16,
        to: *const u16,
        flags: u16,
        aborted: i32,
        names: *const u8,
        title: *const u16,
    }
    #[link(name = "shell32")]
    extern "system" {
        fn SHFileOperationW(job: *mut Job) -> i32;
    }
    const DELETE: u32 = 3;
    // Can be undone; no window, except to warn that it will not fit the bin.
    const FLAGS: u16 = 0x40 | 0x10 | 0x4 | 0x400 | 0x4000;
    // A list of names, so it ends with an empty one.
    let mut from: Vec<u16> = dir.as_os_str().encode_wide().collect();
    from.extend([0, 0]);
    let mut job = Job {
        window: 0,
        what: DELETE,
        from: from.as_ptr(),
        to: std::ptr::null(),
        flags: FLAGS,
        aborted: 0,
        names: std::ptr::null(),
        title: std::ptr::null(),
    };
    // `from` and `job` outlive the call, and the empty fields may be null.
    let code = unsafe { SHFileOperationW(&mut job) };
    if code != 0 || job.aborted != 0 || dir.exists() {
        return Err(std::io::Error::other(format!("Windows said {code}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_has_a_folder_and_the_first_stays_where_it_was() {
        let root = std::env::temp_dir().join(format!("corvio-people-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let st = Store::open(&root.join("corvio.db")).unwrap();
        st.set_setting("theme", "Dusk").unwrap();
        st.add_folder("C:/Music").unwrap();
        assert_eq!(current(&root), root);

        let two = add(&root, &st).unwrap();
        rename(&two, "  Mira\nSol ").unwrap();
        choose(&root, &two).unwrap();
        assert_eq!(current(&root), two);
        let names: Vec<_> = all(&root).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["", "Mira"]);
        let own = Store::open(&two.join("corvio.db")).unwrap();
        assert_eq!(own.setting("theme").unwrap(), None);
        assert_eq!(own.folders().unwrap(), ["C:/Music"]);

        // Not while they use it, nor the first, nor any other folder.
        assert!(remove(&root, &two).is_err());
        assert!(remove(&root, &root).is_err());
        assert!(remove(&root, &root.join(PEOPLE)).is_err());

        // The first one's things are as they were.
        choose(&root, &root).unwrap();
        assert_eq!(current(&root), root);
        assert_eq!(st.setting("theme").unwrap().as_deref(), Some("Dusk"));
        // A name that leads elsewhere is not followed.
        std::fs::write(root.join(NOW), "../..").unwrap();
        assert_eq!(current(&root), root);
        drop(own);
        choose(&root, &root).unwrap();
        remove(&root, &two).unwrap();
        assert!(!two.exists() && all(&root).len() == 1);
        assert_eq!(st.setting("theme").unwrap().as_deref(), Some("Dusk"));
        drop(st);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore = "leaves a small folder in the recycle bin"]
    #[cfg(windows)]
    fn a_folder_goes_to_the_bin() {
        let dir = std::env::temp_dir().join("corvio-bin-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "a").unwrap();
        to_bin(&dir).unwrap();
        assert!(!dir.exists());
    }
}
