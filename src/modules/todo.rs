use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoItem {
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Default, Clone)]
pub struct TodoStore {
    pub items: Vec<TodoItem>,
    pub edit_mode: bool,
    pub draft_input: String,
    pub adding: bool,
}

impl TodoStore {
    pub fn add(&mut self, title: impl Into<String>) {
        let clean = title.into().replace(['\r', '\n'], " ").trim().to_string();
        if !clean.is_empty() {
            self.items.push(TodoItem {
                title: clean,
                done: false,
            });
        }
    }

    pub fn toggle(&mut self, index: usize) -> bool {
        if let Some(item) = self.items.get_mut(index) {
            item.done = !item.done;
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, index: usize) -> bool {
        if index < self.items.len() {
            self.items.remove(index);
            true
        } else {
            false
        }
    }

    pub fn toggle_adding(&mut self) {
        self.adding = !self.adding;
        if !self.adding {
            self.draft_input.clear();
        } else {
            self.edit_mode = false;
        }
    }

    pub fn toggle_edit_mode(&mut self) {
        self.edit_mode = !self.edit_mode;
        if self.edit_mode {
            self.adding = false;
            self.draft_input.clear();
        }
    }

    pub fn push_draft_char(&mut self, ch: char) {
        if self.adding && self.draft_input.chars().count() < 48 {
            self.draft_input.push(ch);
        }
    }

    pub fn pop_draft_char(&mut self) {
        if self.adding {
            self.draft_input.pop();
        }
    }

    pub fn commit_draft(&mut self) -> bool {
        if !self.adding {
            return false;
        }
        let text = std::mem::take(&mut self.draft_input);
        self.adding = false;
        let before = self.items.len();
        self.add(text);
        self.items.len() > before
    }

    pub fn cancel_add(&mut self) {
        self.adding = false;
        self.draft_input.clear();
    }

    pub fn count_done(&self) -> usize {
        self.items.iter().filter(|item| item.done).count()
    }

    pub fn parse_str(input: &str) -> Self {
        let mut items = Vec::new();
        for line in input.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("[x] ") {
                items.push(TodoItem {
                    title: rest.to_string(),
                    done: true,
                });
            } else if let Some(rest) = trimmed.strip_prefix("[ ] ") {
                items.push(TodoItem {
                    title: rest.to_string(),
                    done: false,
                });
            }
        }
        Self {
            items,
            ..Self::default()
        }
    }

    pub fn to_file_string(&self) -> String {
        let mut out = String::new();
        for item in &self.items {
            let mark = if item.done { "x" } else { " " };
            out.push_str(&format!("[{mark}] {}\n", item.title));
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
    fn todo_add_toggle_remove_and_serialize() {
        let mut store = TodoStore::default();
        store.add("Implementar notch");
        store.add("Probar DPAPI");
        assert!(store.toggle(0));
        assert_eq!(store.count_done(), 1);
        assert!(store.remove(1));
        assert_eq!(store.items.len(), 1);

        store.toggle_adding();
        for c in "Buy coffee".chars() {
            store.push_draft_char(c);
        }
        assert!(store.commit_draft());
        assert_eq!(store.items.len(), 2);

        let parsed = TodoStore::parse_str(&store.to_file_string());
        assert_eq!(parsed.items, store.items);
    }
}
