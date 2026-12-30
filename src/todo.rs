//! Daftar tugas sederhana, disimpan di <data_dir>/todos.txt ("x<TAB>teks" = selesai).
use std::path::PathBuf;

#[derive(Default)]
pub struct Todos {
    pub items: Vec<(bool, String)>,
}

fn path() -> Option<PathBuf> {
    // test tidak boleh menyentuh todo asli milik user
    if cfg!(test) {
        return Some(std::env::temp_dir().join(format!("notchy-todo-test-{}", std::process::id())).join("todos.txt"));
    }
    crate::platform::data_dir().map(|d| d.join("todos.txt"))
}

impl Todos {
    pub fn load() -> Self {
        let items = path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| {
                t.lines()
                    .filter_map(|l| {
                        let (flag, text) = l.split_once('\t')?;
                        (!text.trim().is_empty()).then(|| (flag == "x", text.to_string()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Todos { items }
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let body: String = self
            .items
            .iter()
            .map(|(d, t)| format!("{}\t{}\n", if *d { "x" } else { " " }, t.replace(['\n', '\t'], " ")))
            .collect();
        let _ = std::fs::write(p, body);
    }

    pub fn add(&mut self, text: &str) {
        let t = text.trim();
        if !t.is_empty() {
            self.items.insert(0, (false, t.to_string()));
            self.save();
        }
    }

    pub fn toggle(&mut self, i: usize) {
        if let Some(it) = self.items.get_mut(i) {
            it.0 = !it.0;
            // yang selesai turun ke bawah
            self.items.sort_by_key(|x| x.0);
            self.save();
        }
    }

    pub fn remove(&mut self, i: usize) {
        if i < self.items.len() {
            self.items.remove(i);
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // satu test saja: semua operasi menulis ke file yang sama
    #[test]
    fn changes_are_ordered_and_survive_reload() {
        let mut t = Todos::load();
        assert!(t.items.is_empty());
        t.add("  satu ");
        t.add("dua\tkolom\nbaris");
        t.add("   ");
        t.add("사랑해");
        assert_eq!(t.items.len(), 3);

        t.toggle(0); // yang selesai turun ke bawah
        t.toggle(99);
        t.remove(99);
        let want = [(false, "dua kolom baris"), (false, "satu"), (true, "사랑해")].map(|(d, s)| (d, s.to_string()));
        assert_eq!(Todos::load().items, want);

        t.remove(0);
        assert_eq!(Todos::load().items, want[1..]);

        std::fs::write(path().unwrap(), "rusak\nx\t\n \tok\n").unwrap();
        assert_eq!(Todos::load().items, [(false, "ok".to_string())]);
        std::fs::remove_dir_all(path().unwrap().parent().unwrap()).unwrap();
    }
}
