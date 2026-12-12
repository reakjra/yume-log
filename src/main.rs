#[expect(clippy::disallowed_methods)]
mod assets;
mod day;
mod error;
mod game;
mod media;
mod nav;
mod pages;
mod steam;
mod store;
mod string_enum;
mod system;

use std::{env, path::PathBuf};

use anyhow::Context;
use directories::ProjectDirs;
use fs_err as fs;
use tokio::net::TcpListener;

use crate::{media::Media, pages::App, steam::Steam, store::Store};

const DEFAULT_ADDRESS: &str = if cfg!(debug_assertions) { "127.0.0.1:4748" } else { "127.0.0.1:4747" };

fn data_dir() -> anyhow::Result<PathBuf> {
    if let Some(dir) = env::var_os("YUME_LOG_DATA") {
        return Ok(dir.into());
    }
    let dirs = ProjectDirs::from("", "", "yume-log").context("no home directory found")?;
    Ok(dirs.data_dir().to_owned())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let data = data_dir()?;
    let media_dir = data.join("media");
    fs::create_dir_all(&media_dir)?;

    let app = App {
        store: Store::open(&data.join("yume-log.db")).await?,
        media: Media::new(media_dir),
        steam: Steam::new()?,
    };

    let address = env::var("YUME_LOG_ADDRESS").unwrap_or_else(|_| DEFAULT_ADDRESS.to_owned());
    let listener =
        TcpListener::bind(&address).await.with_context(|| format!("could not listen on {address}"))?;
    println!("yume-log is on http://{}", listener.local_addr()?);
    println!("data lives in {}", data.display());
    axum::serve(listener, pages::router(app)).await?;
    Ok(())
}
