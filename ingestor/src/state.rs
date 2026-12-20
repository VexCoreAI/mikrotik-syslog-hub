use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginSession {
    pub user: String,
    pub ip: String,
    pub proto: String,
    pub updated_at: i64,
}

#[derive(Debug, Default)]
pub struct SessionStore {
    path: Option<PathBuf>,
    sessions: HashMap<String, LoginSession>,
}

impl SessionStore {
    pub fn load(path: Option<PathBuf>) -> Self {
        let mut sessions = HashMap::new();
        if let Some(ref p) = path {
            if let Ok(raw) = fs::read_to_string(p) {
                if let Ok(parsed) = serde_json::from_str(&raw) {
                    sessions = parsed;
                }
            }
        }
        Self { path, sessions }
    }

    pub fn record_login(&mut self, router: &str, user: &str, ip: &str, proto: &str, ts: i64) {
        let key = format!("{router}:{user}");
        self.sessions.insert(
            key,
            LoginSession {
                user: user.to_string(),
                ip: ip.to_string(),
                proto: proto.to_string(),
                updated_at: ts,
            },
        );
        self.save();
    }

    pub fn lookup(&self, router: &str, user: &str) -> Option<&LoginSession> {
        self.sessions.get(&format!("{router}:{user}"))
    }

    fn save(&self) {
        let Some(ref p) = self.path else { return };
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = p.with_extension("tmp");
        if let Ok(data) = serde_json::to_string(&self.sessions) {
            if fs::write(&tmp, data).is_ok() {
                let _ = fs::rename(tmp, p);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct ObjectStore {
    path: Option<PathBuf>,
    // router -> "menu id" -> ordered param map
    data: HashMap<String, HashMap<String, BTreeMap<String, String>>>,
}

impl ObjectStore {
    pub fn load(path: Option<PathBuf>) -> Self {
        let mut data = HashMap::new();
        if let Some(ref p) = path {
            if let Ok(raw) = fs::read_to_string(p) {
                if let Ok(parsed) = serde_json::from_str(&raw) {
                    data = parsed;
                }
            }
        }
        Self { path, data }
    }

    pub fn get(&self, router: &str, menu: &str, id: &str) -> BTreeMap<String, String> {
        self.data
            .get(router)
            .and_then(|r| r.get(&format!("{menu} {id}")))
            .cloned()
            .unwrap_or_default()
    }

    pub fn update(&mut self, router: &str, menu: &str, id: &str, params: &[(String, String)]) {
        let entry = self
            .data
            .entry(router.to_string())
            .or_default()
            .entry(format!("{menu} {id}"))
            .or_default();
        for (k, v) in params {
            entry.insert(k.clone(), v.clone());
        }
        self.save();
    }

    pub fn drop_entry(&mut self, router: &str, menu: &str, id: &str) {
        if let Some(r) = self.data.get_mut(router) {
            if r.remove(&format!("{menu} {id}")).is_some() {
                self.save();
            }
        }
    }

    pub fn forget_router(&mut self, router: &str) {
        if self.data.remove(router).is_some() {
            self.save();
        }
    }

    fn save(&self) {
        let Some(ref p) = self.path else { return };
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = p.with_extension("tmp");
        if let Ok(data) = serde_json::to_string(&self.data) {
            if fs::write(&tmp, data).is_ok() {
                let _ = fs::rename(tmp, p);
            }
        }
    }
}
