use std::{env, io::SeekFrom, path::PathBuf};

use anyhow::Result;
use clap::Parser;
use inotify::{EventMask, Inotify, StreamExt, WatchMask};
use tokio::{
    fs,
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
};

#[derive(Parser, Debug)]
struct Args {
    file: PathBuf,
    working_directory: Option<PathBuf>,
}

struct ExplorerState {
    files: Vec<String>,
}

impl ExplorerState {
    pub async fn from_fs(cwd: &PathBuf) -> Result<Self> {
        let mut this = Self { files: Vec::new() };

        let mut dir = fs::read_dir(cwd).await?;
        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();
            let name = path.strip_prefix(cwd)?;
            this.files.push(name.to_string_lossy().into_owned());
        }

        Ok(this)
    }

    // if only u could see how blurry but understandable this is~~
    pub async fn write(&self, target: &mut fs::File) -> Result<()> {
        let mut contents = Vec::new();
        for file in &self.files {
            contents.extend_from_slice(file.as_bytes());
            contents.push(b'\n');
        }

        // todo: optimize
        target.seek(SeekFrom::Start(0)).await?;
        let mut existing = Vec::new();
        target.read_to_end(&mut existing).await?;

        if contents != existing {
            println!("DIFF!");
            target.seek(SeekFrom::Start(0)).await?;
            target.write_all(&contents).await?;
            target.set_len(contents.len() as u64).await?;
        }

        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let cwd = args.working_directory.unwrap_or(env::current_dir()?);
    let mut file = fs::File::create_new(&args.file).await?;
    ExplorerState::from_fs(&cwd).await?.write(&mut file).await?;

    let notify = Inotify::init()?;
    notify.watches().add(args.file, WatchMask::MODIFY)?;

    let mut buffer = [0; 1024];
    let mut stream = notify.into_event_stream(&mut buffer)?;

    while let Some(event) = stream.next().await {
        match event?.mask {
            EventMask::MODIFY => ExplorerState::from_fs(&cwd).await?.write(&mut file).await?,
            _ => {}
        }
    }

    Ok(())
}
