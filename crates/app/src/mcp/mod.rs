mod blend;
mod board;
mod idea;
mod input;
mod look;
mod play;

use std::io::{self, stdin, stdout};

use mocha_core::Result;
use mocha_infra::mcp::{self, Answer, Host, Said};
use serde_json::Value;

use crate::desk::Desk;

const TOOLS: &str = include_str!("tools.json");
const BRIEF: &str = include_str!("guide/brief.md");

struct Server {
    desk: Desk,
    brief: String,
}

type Tool = fn(&Desk, &Value) -> Result<Value>;
type Picture = fn(&Desk, &Value) -> Result<Vec<Value>>;

pub fn serve(desk: Desk) -> io::Result<()> {
    let brief = BRIEF.replace("{{vault}}", &desk.disk.root().display().to_string());
    let server = Server { desk, brief };
    let served = mcp::serve(&server, stdin().lock(), stdout());
    server.desk.close();
    served
}

impl Host for Server {
    fn guide(&self) -> &str {
        self.brief.trim()
    }

    fn tools(&self) -> Value {
        serde_json::from_str(TOOLS).unwrap_or_default()
    }

    fn call(&self, tool: &str, given: &Value) -> Answer {
        let run: Tool = match tool {
            "listar_ideias" => idea::list,
            "buscar_ideia" => idea::search,
            "ler_ideia" => idea::read,
            "criar_ideia" => idea::create,
            "escrever_topico" => idea::topic,
            "ler_referencias" => board::read,
            "mover_referencia" => board::shift,
            "ler_blend" => blend::read,
            "criar_blend" => blend::create,
            "organizar_telas" => blend::organize,
            "escrever_arquivo_blend" => blend::write,
            "ler_comentarios" => blend::comments,
            "resolver_comentario" => blend::resolve,
            "verificar_blend" => blend::check,
            "definir_tokens" => blend::tokens,
            "guia" => look::guide,
            "adicionar_referencia" => return self.later(given, board::add),
            "buscar_icone" => return self.later(given, look::icons),
            "adicionar_icone" => return self.later(given, look::icon),
            "inspecionar_tela" => return self.later(given, look::inspect),
            "ver_tela" => return self.seen(given, look::shots),
            "ver_animacao" => return self.seen(given, play::film),
            "usar_tela" => return self.seen(given, play::play),
            "gerar_icone_app" => return self.seen(given, play::icon),
            _ => return Answer::Unknown,
        };
        Answer::Now(said(run(&self.desk, given)))
    }
}

impl Server {
    fn seen(&self, given: &Value, run: Picture) -> Answer {
        let (desk, given) = (self.desk.clone(), given.clone());
        Answer::Later(Box::new(move || {
            run(&desk, &given).map_err(|error| error.to_string())
        }))
    }

    fn later(&self, given: &Value, run: Tool) -> Answer {
        let (desk, given) = (self.desk.clone(), given.clone());
        Answer::Later(Box::new(move || said(run(&desk, &given))))
    }
}

fn said(told: Result<Value>) -> Said {
    let told = told.map_err(|error| error.to_string())?;
    let text = match told {
        Value::String(text) => text,
        told => serde_json::to_string_pretty(&told).map_err(|error| error.to_string())?,
    };
    Ok(vec![mcp::text(&text)])
}
