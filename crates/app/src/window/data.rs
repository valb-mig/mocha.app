use std::path::PathBuf;

use mocha_core::blend::comment::Comment;
use mocha_core::blend::usage::Usage;
use mocha_core::blend::{Blend, Screen};
use mocha_core::board::Reference;
use mocha_core::idea::Idea;
use mocha_core::vault::Cover;
use mocha_core::{Result, path, project};
use mocha_infra::cover::{Job, Source};

use crate::desk::Desk;

pub struct Card {
    pub idea: Idea,
    pub cover: Option<Job>,
}

pub struct Group {
    pub name: String,
    pub members: Vec<usize>,
}

pub struct Home {
    pub cards: Vec<Card>,
    pub projects: Vec<Group>,
    pub loose: Vec<usize>,
}

pub struct Open {
    pub idea: Idea,
    pub heads: Vec<(u32, Option<String>)>,
    pub blend: Option<Blend>,
    pub briefing: Vec<(String, String)>,
    pub notes: String,
    pub comments: Vec<Comment>,
    pub board: Vec<Reference>,
    pub folders: Vec<String>,
    pub colors: Vec<(String, String)>,
    pub components: Vec<(String, String)>,
}

impl Home {
    pub fn read(desk: &Desk) -> Result<Self> {
        let cards: Vec<Card> = desk
            .vault
            .ideas()?
            .into_iter()
            .map(|idea| card(desk, idea))
            .collect();
        let names: Vec<&str> = cards.iter().map(|card| card.idea.name.as_str()).collect();
        let (projects, loose) = project::group(&names);
        let projects = projects
            .into_iter()
            .map(|one| Group {
                name: one.name,
                members: one.members,
            })
            .collect();
        Ok(Self {
            cards,
            projects,
            loose,
        })
    }

    pub fn project(&self, slug: &str) -> Option<&str> {
        let index = self.cards.iter().position(|card| card.idea.slug == slug)?;
        let found = self
            .projects
            .iter()
            .find(|group| group.members.contains(&index));
        found.map(|group| group.name.as_str())
    }

    pub fn card(&self, slug: &str) -> Option<&Card> {
        self.cards.iter().find(|card| card.idea.slug == slug)
    }
}

impl Open {
    pub fn read(desk: &Desk, slug: &str, version: Option<u32>) -> Result<Self> {
        let vault = &desk.vault;
        let idea = vault.idea(slug)?;
        let version = version.filter(|version| idea.versions.contains(version));
        let version = version.or_else(|| idea.versions.first().copied());
        let blend = version
            .map(|version| vault.blend(slug, version))
            .transpose()?;
        let read = |path: &str| vault.text(path).unwrap_or_default();
        let briefing = vault.topics(slug)?.into_iter().map(|topic| {
            let body = read(&topic.path);
            (topic.title, body)
        });
        let tokens = version.and_then(|version| vault.tokens(slug, version).ok());
        let components = version
            .map(|version| vault.components(slug, version))
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            heads: vault.heads(slug)?,
            briefing: briefing.collect(),
            notes: version
                .map(|version| vault.blend_notes(slug, version))
                .unwrap_or_default(),
            comments: version
                .map(|version| vault.comments(slug, version))
                .unwrap_or_default(),
            board: vault.board(slug)?,
            folders: vault
                .folders(slug)?
                .into_iter()
                .map(|folder| folder.name)
                .collect(),
            colors: tokens
                .into_iter()
                .flat_map(|tokens| tokens.colors)
                .map(|c| (c.name, c.value))
                .collect(),
            components: components
                .into_iter()
                .map(|one| (one.name, one.about))
                .collect(),
            idea,
            blend,
        })
    }

    pub fn screen(&self, file: &str) -> Option<&Screen> {
        self.blend
            .as_ref()?
            .screens
            .iter()
            .find(|screen| screen.file == file)
    }

    pub fn waiting(&self) -> impl Iterator<Item = &Comment> {
        self.comments.iter().filter(|comment| comment.open())
    }
}

pub fn usage(desk: &Desk, slug: &str, version: u32, file: &str) -> Usage {
    desk.vault.usage(slug, version, file).unwrap_or_default()
}

pub fn shot(desk: &Desk, slug: &str, version: u32, file: &str, stamp: u64) -> Option<Job> {
    let place = desk
        .disk
        .place(&path::join(&[&path::blend(slug, version), file]));
    Some(Job {
        source: Source::Screen(desk.url(&place)?),
        stamp,
    })
}

pub fn photo(desk: &Desk, reference: &Reference) -> Job {
    let place: PathBuf = desk.disk.place(&reference.path);
    Job {
        source: Source::Photo(place),
        stamp: reference.mtime as u64,
    }
}

fn card(desk: &Desk, idea: Idea) -> Card {
    let cover = desk.vault.cover(&idea.slug);
    let job = |Cover {
                   version,
                   file,
                   stamp,
               }| shot(desk, &idea.slug, version, &file, stamp);
    Card {
        cover: cover.and_then(job),
        idea,
    }
}
