use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;

use gpui_kit::*;
use mocha_infra::cover::{Covers, Job};

const TOGETHER: usize = 3;

pub struct Gallery {
    covers: Covers,
    ready: HashMap<Job, Cover>,
    failed: HashSet<Job>,
    queue: VecDeque<Job>,
    busy: HashSet<Job>,
}

#[derive(Clone)]
pub struct Cover {
    pub path: PathBuf,
    pub ratio: f32,
}

impl Cover {
    fn new(path: PathBuf) -> Self {
        let size = image::image_dimensions(&path).ok();
        let ratio = size.map_or(1., |(width, height)| width as f32 / height.max(1) as f32);
        Self { path, ratio }
    }
}

pub enum Look {
    Ready(Cover),
    Soon,
    Never,
}

impl Gallery {
    pub fn new(covers: Covers) -> Self {
        Self {
            covers,
            ready: HashMap::new(),
            failed: HashSet::new(),
            queue: VecDeque::new(),
            busy: HashSet::new(),
        }
    }

    pub fn look(&mut self, job: &Job, cx: &mut Context<Self>) -> Look {
        if let Some(cover) = self.ready.get(job) {
            return Look::Ready(cover.clone());
        }
        if self.failed.contains(job) {
            return Look::Never;
        }
        if let Some(path) = self.covers.find(job) {
            let cover = Cover::new(path);
            self.ready.insert(job.clone(), cover.clone());
            return Look::Ready(cover);
        }
        if !self.busy.contains(job) && !self.queue.contains(job) {
            self.queue.push_back(job.clone());
            self.pump(cx);
        }
        Look::Soon
    }

    pub fn leave(&mut self) {
        self.queue.clear();
        self.ready.clear();
    }

    fn pump(&mut self, cx: &mut Context<Self>) {
        while self.busy.len() < TOGETHER {
            let Some(job) = self.queue.pop_front() else {
                return;
            };
            self.busy.insert(job.clone());
            let (covers, wanted) = (self.covers.clone(), job.clone());
            let made = cx.background_spawn(async move { covers.make(&wanted) });
            cx.spawn(async move |gallery, cx| {
                let made = made.await;
                gallery
                    .update(cx, |gallery, cx| {
                        gallery.busy.remove(&job);
                        match made {
                            Ok(path) => drop(gallery.ready.insert(job, Cover::new(path))),
                            Err(_) => drop(gallery.failed.insert(job)),
                        }
                        gallery.pump(cx);
                        cx.notify();
                    })
                    .ok();
            })
            .detach();
        }
    }
}
