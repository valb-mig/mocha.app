use std::collections::HashMap;

use crate::text::fold;

const DASHES: [&str; 3] = [" — ", " – ", " - "];

#[derive(Debug, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub members: Vec<usize>,
}

pub fn group(names: &[&str]) -> (Vec<Project>, Vec<usize>) {
    let mut shared: HashMap<String, usize> = HashMap::new();
    for name in names {
        if let Some(pair) = pair(name) {
            *shared.entry(fold(pair)).or_default() += 1;
        }
    }
    let mut projects: Vec<(String, Project)> = Vec::new();
    for (index, head) in names.iter().map(|name| family(name, &shared)).enumerate() {
        let Some(head) = head else { continue };
        match projects.iter_mut().find(|(key, _)| *key == fold(head)) {
            Some((_, project)) => project.members.push(index),
            None => {
                let project = Project {
                    name: head.to_owned(),
                    members: vec![index],
                };
                projects.push((fold(head), project));
            }
        }
    }
    let mut loose = Vec::new();
    for (index, name) in names.iter().enumerate() {
        if family(name, &shared).is_none() {
            match projects.iter_mut().find(|(key, _)| *key == fold(name)) {
                Some((_, project)) => project.members.push(index),
                None => loose.push(index),
            }
        }
    }
    let (kept, single): (Vec<_>, Vec<_>) = projects
        .into_iter()
        .partition(|(_, project)| project.members.len() > 1);
    loose.extend(single.into_iter().flat_map(|(_, project)| project.members));
    loose.sort_unstable();
    let mut projects: Vec<Project> = kept.into_iter().map(|(_, project)| project).collect();
    for project in &mut projects {
        project.members.sort_unstable();
    }
    (projects, loose)
}

fn family<'n>(name: &'n str, shared: &HashMap<String, usize>) -> Option<&'n str> {
    let paired = pair(name).filter(|pair| shared.get(&fold(pair)).is_some_and(|n| *n > 1));
    cut(name).map(|(head, _)| head).or(paired)
}

pub fn short<'n>(name: &'n str, project: &str) -> &'n str {
    let same = |head: &str| fold(head) == fold(project);
    if let Some((_, tail)) = cut(name).filter(|(head, _)| same(head)) {
        return tail;
    }
    match pair(name).filter(|head| same(head)) {
        Some(head) => name[head.len()..].trim(),
        None => name,
    }
}

fn cut(name: &str) -> Option<(&str, &str)> {
    DASHES
        .iter()
        .find_map(|dash| name.split_once(dash))
        .map(|(head, tail)| (head.trim(), tail.trim()))
}

fn pair(name: &str) -> Option<&str> {
    let mut spaces = name.match_indices(' ').map(|(at, _)| at);
    spaces.next()?;
    spaces.next().map(|at| &name[..at])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideas_of_one_project_stand_together() {
        let names = [
            "tri",
            "corvo — threads",
            "passa lá? app",
            "Corvo",
            "passa lá? landing",
            "Zarb2 — Boxes",
            "corvo — git",
        ];
        let (projects, loose) = group(&names);
        let told: Vec<_> = projects
            .iter()
            .map(|one| (one.name.as_str(), one.members.clone()))
            .collect();
        assert_eq!(told, [("corvo", vec![1, 3, 6]), ("passa lá?", vec![2, 4])]);
        assert_eq!(loose, [0, 5]);
    }

    #[test]
    fn inside_a_project_the_name_is_short() {
        assert_eq!(short("corvo — janela de git", "corvo"), "janela de git");
        assert_eq!(short("passa lá? landing", "passa lá?"), "landing");
        assert_eq!(short("Corvo", "corvo"), "Corvo");
    }
}
