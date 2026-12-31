use std::borrow::Cow;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

macro_rules! embed {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_bytes!(concat!("../assets/", $path)))),*]
    };
}

const FILES: &[(&str, &[u8])] = embed![
    "avatars/gitify-app.png",
    "avatars/monalisa.png",
    "avatars/myorg.png",
    "avatars/octocat.png",
    "avatars/robot.png",
    "icons/agent.svg",
    "icons/arrow-left.svg",
    "icons/bell.svg",
    "icons/bell-slash.svg",
    "icons/check.svg",
    "icons/check-circle-fill.svg",
    "icons/chevron-down.svg",
    "icons/chevron-right.svg",
    "icons/comment.svg",
    "icons/comment-discussion.svg",
    "icons/crosshairs.svg",
    "icons/dash.svg",
    "icons/dependabot.svg",
    "icons/download.svg",
    "icons/eye.svg",
    "icons/feed-person.svg",
    "icons/file-diff.svg",
    "icons/filter.svg",
    "icons/filter-remove.svg",
    "icons/gear.svg",
    "icons/git-commit.svg",
    "icons/git-merge.svg",
    "icons/git-merge-queue.svg",
    "icons/git-pull-request.svg",
    "icons/git-pull-request-closed.svg",
    "icons/git-pull-request-draft.svg",
    "icons/inbox.svg",
    "icons/issue-closed.svg",
    "icons/issue-opened.svg",
    "icons/issue-relates-to.svg",
    "icons/issue-reopened.svg",
    "icons/kebab-horizontal.svg",
    "icons/list-unordered.svg",
    "icons/logo.svg",
    "icons/mark-github.svg",
    "icons/milestone.svg",
    "icons/no-entry-fill.svg",
    "icons/note.svg",
    "icons/organization.svg",
    "icons/paintbrush.svg",
    "icons/person.svg",
    "icons/plus.svg",
    "icons/question.svg",
    "icons/read.svg",
    "icons/repo.svg",
    "icons/rocket.svg",
    "icons/search.svg",
    "icons/skip.svg",
    "icons/smiley.svg",
    "icons/stop.svg",
    "icons/sync.svg",
    "icons/tag.svg",
    "icons/x-circle.svg",
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(FILES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, folder: &str) -> Result<Vec<SharedString>> {
        Ok(FILES
            .iter()
            .filter(|(name, _)| name.starts_with(folder))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
