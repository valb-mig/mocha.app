use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use mocha_core::{Error, Result};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};

const QUIET: Duration = Duration::from_millis(120);

pub struct Watch {
    root: PathBuf,
    events: Receiver<PathBuf>,
    _watcher: RecommendedWatcher,
}

impl Watch {
    pub fn new(root: &Path) -> Result<Self> {
        let root = root.canonicalize()?;
        let (tell, events) = mpsc::channel();
        let heard = move |event: notify::Result<notify::Event>| {
            let changed = event
                .ok()
                .filter(|event| !matches!(event.kind, EventKind::Access(_)));
            for path in changed.into_iter().flat_map(|event| event.paths) {
                let _ = tell.send(path);
            }
        };
        let failed =
            |error: notify::Error| Error(format!("não consigo acompanhar o vault: {error}"));
        let mut watcher = notify::recommended_watcher(heard).map_err(failed)?;
        watcher
            .watch(&root, RecursiveMode::Recursive)
            .map_err(failed)?;
        Ok(Self {
            root,
            events,
            _watcher: watcher,
        })
    }

    pub fn next(&self) -> Option<Vec<String>> {
        let mut paths = vec![self.events.recv().ok()?];
        while let Ok(path) = self.events.recv_timeout(QUIET) {
            paths.push(path);
        }
        let inner = paths
            .iter()
            .filter_map(|path| path.strip_prefix(&self.root).ok());
        let mut inner: Vec<String> = inner
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .collect();
        inner.sort_unstable();
        inner.dedup();
        Some(inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, process};

    #[test]
    fn a_written_file_is_noticed() {
        let root = env::temp_dir().join(format!("mocha-watch-{}", process::id()));
        fs::create_dir_all(root.join("ideias/loja")).unwrap();
        let watch = Watch::new(&root).unwrap();
        fs::write(root.join("ideias/loja/a.html"), "oi").unwrap();
        assert!(
            watch
                .next()
                .unwrap()
                .contains(&"ideias/loja/a.html".to_owned())
        );
        fs::remove_dir_all(root).unwrap();
    }
}
