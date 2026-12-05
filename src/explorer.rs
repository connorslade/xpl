use std::path::PathBuf;

use anyhow::Result;
use tokio::fs;

pub struct ExplorerState {
    pub files: Vec<File>,
}

pub struct File {
    pub name: String,
    pub dir: bool,
}

impl ExplorerState {
    pub async fn from_fs(cwd: &PathBuf) -> Result<Self> {
        let mut this = Self { files: Vec::new() };

        let mut dir = fs::read_dir(cwd).await?;
        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();
            let name = path.strip_prefix(cwd)?;

            this.files.push(File {
                name: name.to_string_lossy().into_owned(),
                dir: path.is_dir(),
            });
        }

        Ok(this)
    }
}
