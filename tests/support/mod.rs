use std::{fs, path::PathBuf};
pub struct Sandbox(pub PathBuf);
impl Sandbox {
    pub fn new(id: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ideate-{}-{}-{id}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
