use std::borrow::Cow;
use std::path::PathBuf;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

pub struct Assets;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(std::fs::read(folder().join(path)).ok().map(Cow::Owned))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
