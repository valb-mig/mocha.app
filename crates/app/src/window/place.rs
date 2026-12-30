use mocha_core::project;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    Briefing,
    Board,
    System,
    Notes,
}

impl Leaf {
    pub fn name(self) -> &'static str {
        match self {
            Self::Briefing => "Briefing",
            Self::Board => "Referências",
            Self::System => "Sistema",
            Self::Notes => "Notas da versão",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Home,
    Idea(String),
    Leaf(String, Leaf),
    Screen(String, String),
}

pub struct Step {
    pub label: String,
    pub to: Place,
}

pub struct Names<'n> {
    pub idea: &'n str,
    pub project: Option<&'n str>,
    pub group: &'n str,
    pub screen: &'n str,
}

impl Place {
    pub fn slug(&self) -> Option<&str> {
        match self {
            Self::Home => None,
            Self::Idea(slug) | Self::Leaf(slug, _) | Self::Screen(slug, _) => Some(slug),
        }
    }

    pub fn up(&self) -> Self {
        match self {
            Self::Home | Self::Idea(_) => Self::Home,
            Self::Leaf(slug, _) | Self::Screen(slug, _) => Self::Idea(slug.clone()),
        }
    }

    pub fn trail(&self, names: &Names) -> Vec<Step> {
        let mut steps = vec![Step {
            label: "mocha".into(),
            to: Self::Home,
        }];
        let Some(slug) = self.slug() else {
            return steps;
        };
        let idea = Self::Idea(slug.to_owned());
        if let Some(project) = names.project {
            steps.push(Step {
                label: project.to_owned(),
                to: Self::Home,
            });
        }
        let name = names
            .project
            .map_or(names.idea, |name| project::short(names.idea, name));
        steps.push(Step {
            label: name.to_owned(),
            to: idea.clone(),
        });
        match self {
            Self::Leaf(_, leaf) => {
                steps.push(Step {
                    label: leaf.name().into(),
                    to: self.clone(),
                });
            }
            Self::Screen(..) => {
                if names.group != names.screen {
                    steps.push(Step {
                        label: names.group.to_owned(),
                        to: idea,
                    });
                }
                steps.push(Step {
                    label: names.screen.to_owned(),
                    to: self.clone(),
                });
            }
            Self::Home | Self::Idea(_) => {}
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: Names = Names {
        idea: "corvo — threads",
        project: Some("corvo"),
        group: "Fila",
        screen: "Lista",
    };

    fn told(place: &Place, names: &Names) -> String {
        let labels: Vec<String> = place
            .trail(names)
            .into_iter()
            .map(|step| step.label)
            .collect();
        labels.join(" / ")
    }

    #[test]
    fn each_place_adds_a_step() {
        let screen = Place::Screen("c".into(), "l.html".into());
        assert_eq!(told(&Place::Home, &NAMES), "mocha");
        assert_eq!(
            told(&screen, &NAMES),
            "mocha / corvo / threads / Fila / Lista"
        );
        let alone = Names {
            idea: "tri",
            project: None,
            group: "Início",
            screen: "Início",
        };
        assert_eq!(told(&screen, &alone), "mocha / tri / Início");
        let leaf = Place::Leaf("c".into(), Leaf::Board);
        assert_eq!(told(&leaf, &alone), "mocha / tri / Referências");
    }

    #[test]
    fn going_up_ends_at_home() {
        let screen = Place::Screen("c".into(), "l.html".into());
        assert_eq!(screen.up(), Place::Idea("c".into()));
        assert_eq!(screen.up().up(), Place::Home);
    }
}
