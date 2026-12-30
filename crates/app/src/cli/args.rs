use std::path::PathBuf;

use clap::{Args as Group, Parser, Subcommand, ValueEnum};
use mocha_core::blend::device::Device as Kind;

#[derive(Parser)]
#[command(
    name = "mocha",
    version,
    about = "Design de aplicações por ideia: briefing, referências e telas em arquivos",
    after_help = "Sem comando, abre a janela.",
    disable_help_subcommand = true
)]
pub struct Args {
    #[command(subcommand)]
    pub task: Option<Task>,

    #[arg(long, global = true, help = "Responde em JSON")]
    pub json: bool,
}

#[derive(Subcommand)]
pub enum Task {
    #[command(about = "Abre a janela numa ideia")]
    Abrir {
        #[arg(value_name = "IDEIA", help = "Nome, parte do nome ou pasta da ideia")]
        idea: String,
    },
    #[command(about = "Lista as ideias, da mais recente para a mais antiga")]
    Listar {
        #[arg(
            value_name = "BUSCA",
            help = "Só as que têm este texto no nome ou no briefing"
        )]
        query: Option<String>,
    },
    #[command(about = "Mostra o briefing, as referências e as versões de uma ideia")]
    Ler {
        #[arg(value_name = "IDEIA", help = "Nome, parte do nome ou pasta da ideia")]
        idea: String,
    },
    #[command(about = "Aponta o que está fora do padrão numa versão; sai com 1 se achar algo")]
    Verificar(Place),
    #[command(about = "Tira o print de uma tela e grava em PNG")]
    Print {
        #[command(flatten)]
        place: Place,
        #[arg(value_name = "TELA", help = "Arquivo da tela; sem isto, index.html")]
        file: Option<String>,
        #[arg(
            short,
            long,
            value_enum,
            default_value = "desktop",
            help = "Largura da tela"
        )]
        device: Device,
        #[arg(short, long, help = "A página toda, não só o começo")]
        full: bool,
        #[arg(
            short,
            long,
            value_name = "ARQUIVO",
            help = "Onde gravar; sem isto, na pasta atual"
        )]
        output: Option<PathBuf>,
    },
    #[command(about = "Atende agentes de IA por MCP, pela entrada e saída padrão")]
    Mcp,
}

#[derive(Group)]
pub struct Place {
    #[arg(value_name = "IDEIA", help = "Nome, parte do nome ou pasta da ideia")]
    pub idea: String,

    #[arg(
        short,
        long,
        value_name = "NÚMERO",
        help = "Versão; sem isto, a mais nova"
    )]
    pub version: Option<u32>,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Device {
    Desktop,
    Tablet,
    Celular,
}

impl From<Device> for Kind {
    fn from(device: Device) -> Self {
        match device {
            Device::Desktop => Self::Desktop,
            Device::Tablet => Self::Tablet,
            Device::Celular => Self::Mobile,
        }
    }
}
