use crate::blend::check::{self, Issue, Known, Page};
use crate::blend::component::{self, Component};
use crate::blend::part::{self, Part};
use crate::{Result, Vault, text};

use super::blends::{COMPONENTS, PARTS, inside};

impl Vault {
    pub fn components(&self, slug: &str, version: u32) -> Result<Vec<Component>> {
        let pages = self.pages(&inside(slug, version, COMPONENTS), "html")?;
        let mut all: Vec<_> = pages
            .iter()
            .map(|page| component::parse(&page.name, &page.text))
            .collect();
        all.sort_by(|a, b| component::order(&a.file, &b.file));
        Ok(all)
    }

    pub fn parts(&self, slug: &str, version: u32) -> Result<Vec<Part>> {
        let pages = self.pages(&inside(slug, version, PARTS), "html")?;
        let mut all: Vec<_> = pages
            .iter()
            .map(|page| part::parse(&page.name, &page.text))
            .collect();
        all.sort_by(|a, b| text::compare(&a.file, &b.file));
        Ok(all)
    }

    pub fn check(&self, slug: &str, version: u32) -> Result<Vec<Issue>> {
        let components = self.pages(&inside(slug, version, COMPONENTS), "html")?;
        if components.is_empty() {
            return Ok(Vec::new());
        }
        let parts = self.pages(&inside(slug, version, PARTS), "html")?;
        let icons = self.icons(slug, version)?;
        let parsed = self.components(slug, version)?;
        let known = Known {
            strays: parsed
                .iter()
                .filter(|found| found.file != "base.html")
                .flat_map(|found| {
                    found
                        .strays()
                        .map(|class| (class.clone(), found.name.clone()))
                })
                .collect(),
            classes: parsed.into_iter().flat_map(|found| found.classes).collect(),
            parts: parts
                .iter()
                .map(|page| part::parse(&page.name, &page.text).name)
                .collect(),
            timed: !self.tokens(slug, version)?.durations.is_empty(),
            icons: icons.iter().map(|icon| icon.var()).collect(),
        };
        let mut issues = Vec::new();
        for page in &components {
            let file = format!("{COMPONENTS}/{}", page.name);
            issues.extend(check::component(
                &Page {
                    file: &file,
                    html: &page.text,
                },
                &known,
            ));
        }
        for page in &parts {
            let file = format!("{PARTS}/{}", page.name);
            issues.extend(check::part(
                &Page {
                    file: &file,
                    html: &page.text,
                },
                &known,
            ));
        }
        let blend = self.blend(slug, version)?;
        for screen in blend.live() {
            let html = self.read(slug, version, &screen.file)?;
            issues.extend(check::screen(
                &Page {
                    file: &screen.file,
                    html: &html,
                },
                &known,
            ));
        }
        issues.sort_by(|a, b| text::compare(&a.file, &b.file).then(a.line.cmp(&b.line)));
        Ok(issues)
    }
}
