// Modul untuk fitur tab browser.
//
// Saat ini browser ini hanya menampilkan satu tab. Struktur ini disiapkan
// supaya versi berikutnya bisa menambahkan multi-tab seperti yang ada di
// browser modern seperti Chrome.

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: usize,
    pub url: String,
}

impl Tab {
    pub fn new(id: usize, url: impl Into<String>) -> Self {
        Self {
            id,
            url: url.into(),
        }
    }
}

// Mengelola daftar tab. Saat ini hanya menyimpan satu tab aktif.
#[derive(Debug, Default)]
pub struct TabManager {
    tabs: Vec<Tab>,
    active: Option<usize>,
}

impl TabManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, url: impl Into<String>) -> usize {
        let id = self.tabs.len();
        self.tabs.push(Tab::new(id, url));
        self.active = Some(id);
        id
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.active.and_then(|id| self.tabs.get(id))
    }

    pub fn urls(&self) -> Vec<&str> {
        self.tabs.iter().map(|tab| tab.url.as_str()).collect()
    }
}
