use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::text::pattern;
use crate::{Error, Result};

use super::tokens;

pattern!(ID, r"^[a-z0-9-]+$");

const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

pub struct Icon {
    pub name: String,
    pub file: String,
    pub path: String,
    pub svg: String,
}

impl Icon {
    pub fn var(&self) -> String {
        tokens::var("icon", &self.name)
    }

    pub fn url(&self) -> String {
        let svg = utf8_percent_encode(&self.svg, COMPONENT);
        format!("url(\"data:image/svg+xml,{svg}\")")
    }
}

pub struct Library {
    pub prefix: &'static str,
    pub name: &'static str,
    pub uses: &'static str,
}

const fn library(prefix: &'static str, name: &'static str, uses: &'static str) -> Library {
    Library { prefix, name, uses }
}

pub const LIBRARIES: [Library; 15] = [
    library(
        "mdi",
        "Material Design Icons",
        "@expo/vector-icons MaterialCommunityIcons, @mdi/js, vuetify",
    ),
    library(
        "ic",
        "Google Material Icons",
        "@mui/icons-material, @expo/vector-icons MaterialIcons, Flutter Icons",
    ),
    library(
        "material-symbols",
        "Material Symbols",
        "Material Symbols do Google Fonts, Flutter Symbols",
    ),
    library(
        "lucide",
        "Lucide",
        "lucide-react, lucide-vue-next, shadcn/ui",
    ),
    library("tabler", "Tabler Icons", "@tabler/icons-react"),
    library("ph", "Phosphor", "@phosphor-icons/react"),
    library("heroicons", "Heroicons", "@heroicons/react, Tailwind UI"),
    library("ri", "Remix Icon", "remixicon, @remixicon/react"),
    library(
        "bi",
        "Bootstrap Icons",
        "bootstrap-icons, react-bootstrap-icons",
    ),
    library(
        "fa6-solid",
        "Font Awesome 6 (sólido)",
        "@fortawesome/free-solid-svg-icons",
    ),
    library("ion", "Ionicons", "ionicons, @expo/vector-icons Ionicons"),
    library("fluent", "Fluent UI", "@fluentui/react-icons"),
    library("carbon", "Carbon", "@carbon/icons-react"),
    library("iconoir", "Iconoir", "iconoir-react"),
    library("solar", "Solar", ""),
];

pub fn valid(id: &str) -> bool {
    ID.is_match(id)
}

pub fn id<'g>(given: &'g str, library: Option<&'g str>) -> Result<(&'g str, &'g str)> {
    let (prefix, name) = given
        .split_once(':')
        .unwrap_or((library.unwrap_or_default(), given));
    if prefix.is_empty() {
        return Err(Error(format!(
            "\"{given}\" sem biblioteca: use \"prefixo:nome\" (ex: mdi:bus) ou defina icons no tokens.json"
        )));
    }
    if !valid(prefix) || !valid(name) {
        return Err(Error(format!("ícone inválido: {given}")));
    }
    Ok((prefix, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_needs_a_library() {
        assert_eq!(id("mdi:bus", None).unwrap(), ("mdi", "bus"));
        assert_eq!(id("bus", Some("lucide")).unwrap(), ("lucide", "bus"));
        assert!(id("bus", None).is_err());
        assert!(id("mdi:../x", None).is_err());
    }
}
