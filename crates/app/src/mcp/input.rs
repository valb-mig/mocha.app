use mocha_core::blend::Status;
use mocha_core::blend::device::Device;
use mocha_core::blend::tokens::Tokens;
use mocha_core::{Error, Result};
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
