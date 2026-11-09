/* ported from T3 Code (MIT): apps/server/src/terminal/Manager.ts */
use std::collections::HashMap;

pub type Grid = (u16, u16);

#[derive(Default)]
struct Viewer {
    streams: usize,
    grid: Option<Grid>,
}

/* one viewer per client */
#[derive(Default)]
pub struct ViewerSizes {
    viewers: HashMap<String, Viewer>,
}

impl ViewerSizes {
    pub fn attach(&mut self, key: &str) {
        self.viewers.entry(key.to_owned()).or_default().streams += 1;
    }

    pub fn count(&self) -> usize {
        self.viewers.len()
    }

    pub fn detach(&mut self, key: &str) {
        let Some(viewer) = self.viewers.get_mut(key) else {
            return;
        };

        viewer.streams = viewer.streams.saturating_sub(1);

        if viewer.streams == 0 {
            self.viewers.remove(key);
        }
    }

    /* the smallest reported viewer bounds each axis */
    pub fn shared(&self) -> Option<Grid> {
        self.viewers
            .values()
            .filter_map(|viewer| viewer.grid)
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)))
    }

    /* None: unattached caller loses */
    pub fn settle(&mut self, key: &str, grid: Grid) -> Option<Grid> {
        if let Some(viewer) = self.viewers.get_mut(key) {
            viewer.grid = Some(grid);

            return self.shared();
        }

        match self.shared() {
            Some(_) => None,
            None => Some(grid),
        }
    }
}
