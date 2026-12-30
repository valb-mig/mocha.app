use crate::idea::{Idea, Match};
use crate::{Error, Result, Vault, path, text};

const SURE: u8 = 60;
const AROUND: usize = 40;

impl Vault {
    pub fn search(&self, query: &str) -> Result<Vec<Match>> {
        let query = text::fold(query);
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let mut matches = Vec::new();
        for idea in self.ideas()? {
            if let Some((score, hit)) = self.score(&idea, &query)? {
                matches.push(Match {
                    slug: idea.slug,
                    name: idea.name,
                    score,
                    hit,
                });
            }
        }
        matches.sort_by_key(|found| std::cmp::Reverse(found.score));
        Ok(matches)
    }

    pub fn find(&self, given: &str) -> Result<String> {
        let slug = given.trim();
        let plain = !slug.is_empty() && !slug.contains(['/', '\\']) && !slug.starts_with('.');
        if plain && self.store.exists(&path::idea(slug)) {
            return Ok(slug.to_owned());
        }
        let matches = self.search(given)?;
        let Some(top) = matches.first() else {
            return Err(Error(format!("nenhuma ideia encontrada para \"{given}\"")));
        };
        let alone = matches.get(1).is_none_or(|second| top.score > second.score);
        if top.score >= SURE && alone {
            return Ok(top.slug.clone());
        }
        let named = matches
            .iter()
            .take(5)
            .map(|found| format!("{} ({})", found.name, found.slug));
        let list = named.collect::<Vec<_>>().join(", ");
        Err(Error(format!(
            "mais de uma ideia combina com \"{given}\": {list}"
        )))
    }

    fn score(&self, idea: &Idea, query: &str) -> Result<Option<(u8, Option<String>)>> {
        let name = text::fold(&idea.name);
        let slug = text::slug(query).unwrap_or_else(|| "ideia".into());
        if name == query || idea.slug == query {
            return Ok(Some((100, None)));
        }
        if name.starts_with(query) {
            return Ok(Some((85, None)));
        }
        if name.contains(query) || idea.slug.contains(&slug) {
            return Ok(Some((70, None)));
        }
        if query.split_whitespace().all(|word| name.contains(word)) {
            return Ok(Some((SURE, None)));
        }
        let topics = self.topics(&idea.slug)?;
        if let Some(topic) = topics
            .iter()
            .find(|topic| text::fold(&topic.title).contains(query))
        {
            return Ok(Some((40, Some(format!("tópico \"{}\"", topic.title)))));
        }
        for topic in topics {
            let body = self.store.read(&topic.path)?;
            let folded = text::fold(&body);
            if let Some(at) = folded.find(query) {
                let before = folded[..at].chars().count().saturating_sub(AROUND);
                let length = folded[..at].chars().count() - before + query.chars().count() + AROUND;
                let near: String = body.chars().skip(before).take(length).collect();
                let near = near.split_whitespace().collect::<Vec<_>>().join(" ");
                return Ok(Some((25, Some(format!("\"…{near}…\" em {}", topic.title)))));
            }
        }
        Ok(None)
    }
}
