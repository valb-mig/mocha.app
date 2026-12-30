use crate::Result;
use crate::idea::Kind;
use crate::text;

use super::tokens::Tokens;

const NAME: &str = "{{nome}}";
const BASE: (&str, &str) = (
    "componentes/base.html",
    include_str!("starter/app/base.html"),
);
const KIT: [(&str, &str); 9] = [
    (
        "componentes/botao.html",
        include_str!("starter/app/botao.html"),
    ),
    (
        "componentes/campo.html",
        include_str!("starter/app/campo.html"),
    ),
    (
        "componentes/caixa.html",
        include_str!("starter/app/caixa.html"),
    ),
    (
        "componentes/alerta.html",
        include_str!("starter/app/alerta.html"),
    ),
    (
        "componentes/modal.html",
        include_str!("starter/app/modal.html"),
    ),
    (
        "componentes/menu.html",
        include_str!("starter/app/menu.html"),
    ),
    (
        "componentes/abas.html",
        include_str!("starter/app/abas.html"),
    ),
    (
        "componentes/lista.html",
        include_str!("starter/app/lista.html"),
    ),
    (
        "componentes/recado.html",
        include_str!("starter/app/recado.html"),
    ),
];

pub fn tokens() -> Result<Tokens> {
    Ok(serde_json::from_str(include_str!("starter/tokens.json"))?)
}

pub fn files(kind: Kind, name: &str, kit: bool) -> Vec<(&'static str, String)> {
    let named = |html: &str| html.replace(NAME, &text::escape(name));
    let plain = |(file, html): (&'static str, &str)| (file, html.to_owned());
    let mut files = vec![plain(BASE)];
    match (kind, kit) {
        (Kind::Piece, _) => {
            let seal = include_str!("starter/piece/peca.svg");
            let seal = seal.replace("{{iniciais}}", &text::escape(&initials(name)));
            files.push(plain((
                "componentes/prancha.html",
                include_str!("starter/piece/prancha.html"),
            )));
            files.push(("assets/peca.svg", seal));
            files.push(("index.html", named(include_str!("starter/piece/tela.html"))));
        }
        (Kind::App, true) => {
            files.extend(KIT.map(plain));
            files.push(("index.html", named(include_str!("starter/app/tela.html"))));
        }
        (Kind::App, false) => {
            files.push(("index.html", named(include_str!("starter/app/vazia.html"))));
        }
    }
    files
}

fn initials(name: &str) -> String {
    let words = name.split_whitespace().take(2);
    words
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}
