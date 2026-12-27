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

        // The first one's things are as they were.
        choose(&root, &root).unwrap();
        assert_eq!(current(&root), root);
        assert_eq!(st.setting("theme").unwrap().as_deref(), Some("Dusk"));
        // A name that leads elsewhere is not followed.
        std::fs::write(root.join(NOW), "../..").unwrap();
        assert_eq!(current(&root), root);
        drop((own, st));
        let _ = std::fs::remove_dir_all(&root);
    }
}
