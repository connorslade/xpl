use std::{env, io::SeekFrom, path::PathBuf, time::Duration};

use anyhow::Result;
use clap::Parser;
use inotify::{EventMask, Inotify, StreamExt, WatchMask};
use tokio::{
    fs,
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
    time,
};

use crate::screen::{Manager, explorer::ExplorerScreen};

mod explorer;
mod screen;

#[derive(Parser, Debug)]
struct Args {
    file: PathBuf,
    working_directory: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let cwd = args.working_directory.unwrap_or(env::current_dir()?);
    let screen = ExplorerScreen::new(cwd);

    let mut screens = Manager::new(screen);
    let mut file = fs::File::create_new(&args.file).await?;
    file.write_all(screens.render().await.as_bytes()).await?;

    let notify = Inotify::init()?;
    notify.watches().add(args.file, WatchMask::MODIFY)?;

    let mut buffer = [0; 1024];
    let mut stream = notify.into_event_stream(&mut buffer)?;

    while let Some(event) = stream.next().await {
        match event?.mask {
            EventMask::MODIFY => {
                let mut new = Vec::new();
                file.seek(SeekFrom::Start(0)).await?;
                file.read_to_end(&mut new).await?;
                let str = String::from_utf8_lossy(&new).into_owned();

                let ctx = screens.update(str).await;
                if ctx.redraw {
                    time::sleep(Duration::from_millis(10)).await;
                    file.seek(SeekFrom::Start(0)).await?;
                    let data = screens.render().await.as_bytes();
                    file.write_all(data).await?;
                    file.set_len(data.len() as u64).await?;
                }

                if ctx.quit {
                    // todo: delete file?
                    break;
                }
            }
            _ => {}
        }
    }

    Ok(())
}
