use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use md5::{Digest, Md5};

use crate::paths;

pub struct Profile {
    pub username: String,
    pub uuid: String,
}

impl Profile {
    pub fn load() -> Self {
        let raw = fs::read_to_string(paths::profile_file()).unwrap_or_default();
        let mut lines = raw.lines().map(|s| s.trim().to_string());

        let username = lines
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(random_default_username);

        let uuid = lines
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| generate_unique_uuid(&username));

        let profile = Self { username, uuid };
        profile.save();
        profile
    }

    pub fn save(&self) {
        let _ = fs::create_dir_all(paths::data_dir());
        let content = format!("{}\n{}", self.username, self.uuid);
        let _ = fs::write(paths::profile_file(), content);
    }

    pub fn set_username(&mut self, name: String) {
        self.username = name;
        self.save();
    }

    pub fn offline_uuid(&self) -> String {
        self.uuid.clone()
    }
}

fn random_default_username() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(1000);
    format!("Player_{:04}", nanos % 10000)
}

fn generate_unique_uuid(seed: &str) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mut hasher = Md5::new();
    hasher.update(format!("MCShell:{seed}:{now}:{}", std::process::id()));
    let mut digest = hasher.finalize();
    digest[6] = (digest[6] & 0x0F) | 0x40; // UUID v4
    digest[8] = (digest[8] & 0x3F) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        digest[0], digest[1], digest[2], digest[3],
        digest[4], digest[5],
        digest[6], digest[7],
        digest[8], digest[9],
        digest[10], digest[11], digest[12], digest[13], digest[14], digest[15]
    )
}

pub fn strip_dashes(uuid: &str) -> String {
    uuid.chars().filter(|c| *c != '-').collect()
}