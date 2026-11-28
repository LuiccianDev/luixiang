use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ShelfTab {
    #[default]
    Files,
    Clipboard,
}

#[derive(Debug, Default, Clone)]
pub struct ShelfStore {
    pub files: Vec<PathBuf>,
    pub clipboard_items: Vec<String>,
    pub active_tab: ShelfTab,
}

impl ShelfStore {
    pub fn add_path(&mut self, path: PathBuf) {
        if !self.files.contains(&path) {
            self.files.push(path);
        }
    }

    pub fn remove(&mut self, index: usize) -> bool {
        if index < self.files.len() {
            self.files.remove(index);
            true
        } else {
            false
        }
    }

    pub fn file_name(&self, index: usize) -> Option<String> {
        let path = self.files.get(index)?;
        Some(
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned()),
        )
    }

    pub fn set_tab(&mut self, tab: ShelfTab) {
        self.active_tab = tab;
    }

    pub fn sync_clipboard<I>(&mut self, items: I)
    where
        I: IntoIterator<Item = String>,
    {
        self.clipboard_items = items.into_iter().take(6).collect();
    }

    pub fn clear(&mut self) {
        match self.active_tab {
            ShelfTab::Files => self.files.clear(),
            ShelfTab::Clipboard => self.clipboard_items.clear(),
        }
    }

    pub fn parse_str(input: &str) -> Self {
        let files = input
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .collect();
        Self {
            files,
            clipboard_items: Vec::new(),
            active_tab: ShelfTab::Files,
        }
    }

    pub fn to_file_string(&self) -> String {
        let mut out = String::new();
        for path in &self.files {
            out.push_str(&path.to_string_lossy());
            out.push('\n');
        }
        out
    }

    pub fn load_from(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(content) => Ok(Self::parse_str(&content)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.to_file_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_deduplicates_extracts_name_and_round_trips() {
        let mut shelf = ShelfStore::default();
        shelf.add_path(PathBuf::from(r"C:\Temp\demo.txt"));
        shelf.add_path(PathBuf::from(r"C:\Temp\demo.txt"));
        assert_eq!(shelf.files.len(), 1);
        assert_eq!(shelf.file_name(0).as_deref(), Some("demo.txt"));

        shelf.sync_clipboard(["copied snippet".to_string()]);
        assert_eq!(shelf.clipboard_items.len(), 1);

        let parsed = ShelfStore::parse_str(&shelf.to_file_string());
        assert_eq!(parsed.files, shelf.files);

        assert!(shelf.remove(0));
        assert!(shelf.files.is_empty());
    }
}
