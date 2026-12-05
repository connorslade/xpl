use std::path::PathBuf;

use async_trait::async_trait;

use crate::{
    explorer::ExplorerState,
    screen::{Context, Screen},
};

pub struct ExplorerScreen {
    cwd: PathBuf,

    state: Option<ExplorerState>,
}

impl ExplorerScreen {
    pub fn new(cwd: PathBuf) -> Self {
        Self { cwd, state: None }
    }
}

#[async_trait]
impl Screen for ExplorerScreen {
    async fn render(&mut self) -> String {
        let state = ExplorerState::from_fs(&self.cwd).await.unwrap();

        let mut out = String::new();
        out.push_str(&self.cwd.to_string_lossy());
        out.push_str("\n..\n");
        for file in state.files.iter() {
            out.push_str(&file.name);
            out.push('\n');
        }

        self.state = Some(state);
        out
    }

    async fn update(&mut self, ctx: &mut Context, new: String) {
        let files = &self.state.as_ref().unwrap().files;
        for line in new.lines() {
            if let Some(name) = line.strip_prefix('>').map(|x| x.trim()) {
                if name == ".."
                    && let Some(parent) = self.cwd.parent()
                {
                    self.cwd = parent.to_path_buf();
                }

                if let Some(file) = files.iter().find(|x| x.name == name)
                    && file.dir
                {
                    self.cwd = self.cwd.join(file.name.clone());
                }
            }
        }

        ctx.redraw();
    }
}
