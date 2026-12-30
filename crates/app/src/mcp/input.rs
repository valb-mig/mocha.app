use mocha_core::blend::Status;
use mocha_core::blend::device::Device;
use mocha_core::blend::tokens::Tokens;
use mocha_core::{Error, Result};
use mocha_infra::chrome::{Act, Goal};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub fn parse<T: DeserializeOwned>(given: &Value) -> Result<T> {
    let given = if given.is_null() {
        json!({})
    } else {
        given.clone()
    };
    serde_json::from_value(given).map_err(|error| Error(format!("argumentos inválidos: {error}")))
}

#[derive(Deserialize)]
pub struct Query {
    pub consulta: String,
}

#[derive(Deserialize)]
pub struct Idea {
    pub ideia: String,
}

#[derive(Deserialize)]
pub struct Version {
    pub ideia: String,
    pub versao: Option<u32>,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Aplicacao,
    Peca,
}

#[derive(Deserialize)]
pub struct NewIdea {
    pub nome: String,
    #[serde(default)]
    pub tipo: Kind,
}

#[derive(Deserialize)]
pub struct Topic {
    pub ideia: String,
    pub titulo: String,
    pub conteudo: String,
}

#[derive(Deserialize)]
pub struct NewReference {
    pub ideia: String,
    pub url: String,
    pub link: Option<String>,
    pub nota: Option<String>,
    #[serde(default)]
    pub pasta: String,
}

#[derive(Deserialize)]
pub struct Board {
    pub ideia: String,
    #[serde(default)]
    pub pasta: String,
}

#[derive(Deserialize)]
pub struct Move {
    pub ideia: String,
    pub referencia: String,
    pub pasta: String,
}

#[derive(Deserialize)]
pub struct Blend {
    pub ideia: String,
    pub versao: Option<u32>,
    #[serde(default)]
    pub arquivos: Vec<String>,
    #[serde(default)]
    pub incluir_html: bool,
}

#[derive(Deserialize)]
pub struct NewBlend {
    pub ideia: String,
    pub a_partir_de: Option<u32>,
    #[serde(default)]
    pub notas: String,
    pub kit: Option<bool>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Escolhida,
    Descartada,
    Aberta,
}

impl State {
    pub fn status(self) -> Option<Status> {
        match self {
            Self::Escolhida => Some(Status::Chosen),
            Self::Descartada => Some(Status::Discarded),
            Self::Aberta => None,
        }
    }
}

#[derive(Deserialize)]
pub struct Screen {
    pub arquivo: String,
    pub grupo: Option<String>,
    pub estado: Option<State>,
}

#[derive(Deserialize)]
pub struct Screens {
    pub ideia: String,
    pub versao: Option<u32>,
    pub telas: Vec<Screen>,
}

#[derive(Deserialize)]
pub struct File {
    pub ideia: String,
    pub versao: Option<u32>,
    pub arquivo: String,
    pub conteudo: String,
}

#[derive(Deserialize)]
pub struct Comments {
    pub ideia: String,
    pub versao: Option<u32>,
    #[serde(default)]
    pub incluir_resolvidos: bool,
}

#[derive(Deserialize)]
pub struct Resolve {
    pub ideia: String,
    pub versao: u32,
    pub id: String,
    pub resposta: String,
}

#[derive(Deserialize)]
pub struct NewTokens {
    pub ideia: String,
    pub versao: Option<u32>,
    pub tokens: Tokens,
}

#[derive(Deserialize)]
pub struct FindIcon {
    pub ideia: String,
    pub versao: Option<u32>,
    pub consulta: String,
    pub biblioteca: Option<String>,
}

#[derive(Deserialize)]
pub struct NewIcon {
    pub ideia: String,
    pub versao: Option<u32>,
    pub nome: String,
    pub icone: String,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subject {
    Blend,
    Movimento,
    Desenho,
    Peca,
    Comentarios,
    Referencias,
}

#[derive(Deserialize)]
pub struct Guide {
    pub topico: Subject,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Devices {
    One(Device),
    Many(Vec<Device>),
}

impl Default for Devices {
    fn default() -> Self {
        Self::One(Device::default())
    }
}

impl Devices {
    pub fn all(&self) -> &[Device] {
        match self {
            Self::One(device) => std::slice::from_ref(device),
            Self::Many(devices) => devices,
        }
    }
}

#[derive(Deserialize)]
pub struct Look {
    pub ideia: String,
    pub versao: Option<u32>,
    pub arquivo: Option<String>,
    #[serde(default)]
    pub dispositivo: Devices,
    #[serde(default)]
    pub inteira: bool,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verb {
    Clicar,
    Passar,
    Arrastar,
    Digitar,
    Tecla,
    Rolar,
    Esperar,
}

#[derive(Deserialize)]
pub struct Step {
    pub acao: Verb,
    pub alvo: Option<String>,
    pub ate: Option<String>,
    #[serde(default)]
    pub dx: f64,
    #[serde(default)]
    pub dy: f64,
    pub texto: Option<String>,
    pub tecla: Option<String>,
    pub px: Option<f64>,
    pub ms: Option<u64>,
}

impl TryFrom<Step> for Act {
    type Error = Error;

    fn try_from(step: Step) -> Result<Self> {
        let lack = |name: &str| Error(format!("argumentos inválidos: falta {name} no passo"));
        let target = step.alvo.clone().ok_or_else(|| lack("alvo"));
        Ok(match step.acao {
            Verb::Clicar => Self::Click(target?),
            Verb::Passar => Self::Hover(target?),
            Verb::Arrastar => {
                let goal = match step.ate {
                    Some(end) => Goal::On(end),
                    None if step.dx == 0.0 && step.dy == 0.0 => {
                        return Err(lack("ate, ou dx e dy,"));
                    }
                    None => Goal::By(step.dx, step.dy),
                };
                Self::Drag(target?, goal)
            }
            Verb::Digitar => Self::Write(step.alvo, step.texto.ok_or_else(|| lack("texto"))?),
            Verb::Tecla => Self::Key(step.tecla.ok_or_else(|| lack("tecla"))?),
            Verb::Rolar => Self::Scroll(step.alvo, step.px.unwrap_or(600.0)),
            Verb::Esperar => Self::Wait(step.ms.unwrap_or(300)),
        })
    }
}

#[derive(Deserialize)]
pub struct Film {
    pub ideia: String,
    pub versao: Option<u32>,
    pub arquivo: Option<String>,
    #[serde(default)]
    pub dispositivo: Device,
    pub depois_de: Option<Step>,
    pub area: Option<String>,
    pub quadros: Option<u32>,
}

#[derive(Deserialize)]
pub struct Play {
    pub ideia: String,
    pub versao: Option<u32>,
    pub arquivo: Option<String>,
    #[serde(default)]
    pub dispositivo: Device,
    pub passos: Vec<Step>,
}

#[derive(Deserialize)]
pub struct AppIcon {
    pub ideia: String,
    pub versao: Option<u32>,
    pub arquivo: String,
    pub simbolo: Option<String>,
}
