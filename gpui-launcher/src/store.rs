use serde::Serialize;
use std::{fs, path::Path};

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    fs::write(&tmp, data).map_err(|e| e.to_string())?;
    fs::rename(tmp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_save_creates_data_directory_and_updates_existing_settings() {
        let root = std::env::temp_dir().join(crate::util::new_id("store-first-save"));
        let path = root.join("new-user").join("gpui-launcher.json");
        write_json(&path, &serde_json::json!({"width": 1280})).unwrap();
        write_json(&path, &serde_json::json!({"width": 1024})).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["width"], 1024);
        fs::remove_dir_all(root).unwrap();
    }
}
