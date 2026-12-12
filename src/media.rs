use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

use axum::body::Bytes;
use fs_err::tokio as fs;
use image::{ImageError, codecs::jpeg::JpegEncoder, imageops::FilterType};
use tokio::task;
use uuid::Uuid;

use crate::error::Result;

const JPEG_QUALITY: u8 = 88;

#[derive(Clone, Copy)]
pub enum ImageKind {
    Cover,
    Screenshot,
}

impl ImageKind {
    fn max_width(self) -> u32 {
        match self {
            Self::Cover => 600,
            Self::Screenshot => 1920,
        }
    }
}

#[derive(Clone)]
pub struct Media {
    dir: PathBuf,
}

impl Media {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub async fn save(&self, kind: ImageKind, bytes: Bytes) -> Result<String> {
        let jpeg = task::spawn_blocking(move || shrink(kind, &bytes)).await??;
        let file = format!("{}.jpg", Uuid::new_v4());
        fs::write(self.dir.join(&file), jpeg).await?;
        Ok(file)
    }

    pub async fn remove(&self, file: &str) -> Result<()> {
        match fs::remove_file(self.dir.join(file)).await {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }
}

fn shrink(kind: ImageKind, bytes: &[u8]) -> Result<Vec<u8>, ImageError> {
    let mut picture = image::load_from_memory(bytes)?;
    if picture.width() > kind.max_width() {
        picture = picture.resize(kind.max_width(), u32::MAX, FilterType::Lanczos3);
    }
    let mut jpeg = Vec::new();
    picture.to_rgb8().write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY))?;
    Ok(jpeg)
}
