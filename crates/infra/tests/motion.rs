use std::path::PathBuf;
use std::{env, fs, process};

use mocha_core::blend::device::Device;
use mocha_infra::chrome::{Act, Chrome, Goal, Take};
use url::Url;

const HEAD: &str = "<!doctype html><meta charset=utf-8><title>x</title>";

struct Page(PathBuf, Url);

impl Page {
    fn new(name: &str, body: &str) -> Self {
        let file = env::temp_dir().join(format!("mocha-{name}-{}.html", process::id()));
        fs::write(&file, format!("{HEAD}{body}")).unwrap();
        let url = Url::from_file_path(&file).unwrap();
        Self(file, url)
    }

    fn url(&self) -> &str {
        self.1.as_str()
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

const STILL: Take = Take {
    after: None,
    area: None,
    frames: 4,
};

#[test]
fn an_entrance_is_held_from_its_first_frame() {
    let page = Page::new(
        "entrance",
        "<style>@keyframes sobe { from { transform: translateY(80px); opacity: 0 } }
.a, .b { width: 80px; height: 40px; background: #c84; animation: sobe 200ms ease-out }
.b { animation-delay: 100ms }</style><div class=a></div><div class=b></div>",
    );
    let chrome = Chrome::default();
    let film = chrome.film(page.url(), Device::Desktop, &STILL).unwrap();
    let moves = film.report["animacoes"].as_array().unwrap();
    assert_eq!(film.report["total"], 300);
    assert_eq!(moves.len(), 2);
    assert_eq!(
        (&moves[0]["onde"], &moves[0]["nome"]),
        (&"div.a".into(), &"sobe".into())
    );
    assert_eq!(
        (&moves[1]["comeca"], &moves[1]["duracao"]),
        (&100.into(), &200.into())
    );
    assert!(
        moves[0]["muda"]
            .as_array()
            .unwrap()
            .contains(&"transform".into())
    );
    chrome.close();
}

#[test]
fn a_click_can_start_the_film() {
    let page = Page::new(
        "click",
        "<style>@keyframes chega { from { opacity: 0 } } p { animation: chega 100ms both }
button { transition: width 250ms; width: 90px } .on { width: 200px }</style><p>oi</p><p>oi</p>
<button onclick=\"this.classList.add('on')\">Abrir</button>",
    );
    let chrome = Chrome::default();
    let after = Act::Click("Abrir".into());
    let take = Take {
        after: Some(&after),
        ..STILL
    };
    let film = chrome.film(page.url(), Device::Mobile, &take).unwrap();
    assert_eq!(film.report["animacoes"].as_array().unwrap().len(), 1);
    assert_eq!(film.report["animacoes"][0]["muda"][0], "width");
    assert_eq!(film.report["total"], 250);
    let entrance = chrome.film(page.url(), Device::Mobile, &STILL).unwrap();
    assert_eq!(entrance.report["animacoes"][0]["vezes"], 2);
    chrome.close();
}

#[test]
fn a_script_that_draws_is_seen_too() {
    let page = Page::new(
        "script",
        "<div id=x style='width:50px;height:50px;background:#c84'></div>
<script>let n = 0; const t = () => { x.style.marginLeft = (n += 3) % 300 + 'px'; requestAnimationFrame(t) }; t()</script>",
    );
    let chrome = Chrome::default();
    let film = chrome.film(page.url(), Device::Mobile, &STILL).unwrap();
    assert_eq!(
        (&film.report["total"], &film.report["por_script"]),
        (&0.into(), &true.into())
    );
    chrome.close();
}

#[test]
fn things_are_dragged_by_pointer_and_by_the_native_way() {
    let page = Page::new(
        "drag",
        "<style>body { margin: 0 } div { position: absolute; width: 60px; height: 60px }</style>
<div id=solto style='left:10px;top:10px;background:#c84'></div>
<div id=nativo draggable=true style='left:10px;top:200px;background:#48c'></div>
<div id=alvo style='left:250px;top:200px;background:#ddd'></div>
<script>
let grip = null
solto.onpointerdown = (e) => { grip = [e.clientX - 10, e.clientY - 10]; solto.setPointerCapture(e.pointerId) }
solto.onpointermove = (e) => { if (grip) { solto.style.left = e.clientX - grip[0] + 'px'; solto.style.top = e.clientY - grip[1] + 'px' } }
solto.onpointerup = () => { grip = null }
nativo.ondragstart = (e) => e.dataTransfer.setData('text/plain', 'x')
alvo.ondragover = (e) => e.preventDefault()
alvo.ondrop = (e) => { e.preventDefault(); nativo.style.left = '250px'; console.error('soltou ' + e.dataTransfer.getData('text/plain')) }
</script>",
    );
    let chrome = Chrome::default();
    let acts = [
        Act::Drag("#solto".into(), Goal::By(100.0, 50.0)),
        Act::Drag("#nativo".into(), Goal::On("#alvo".into())),
        Act::Drag("#alvo".into(), Goal::By(20.0, 0.0)),
    ];
    let play = chrome.play(page.url(), Device::Mobile, &acts).unwrap();
    assert!(
        play.steps[0].ends_with("foi de (10, 10) para (110, 60)"),
        "{:?}",
        play.steps
    );
    assert!(
        play.steps[1].ends_with("para (250, 200)"),
        "{:?}",
        play.steps
    );
    assert!(
        play.steps[2].ends_with("continua no mesmo lugar"),
        "{:?}",
        play.steps
    );
    assert_eq!(play.errors, ["soltou x"]);
    chrome.close();
}

#[test]
fn a_form_is_used_and_its_errors_are_told() {
    let page = Page::new(
        "form",
        "<input id=nome onkeydown=\"if (event.key === 'Enter') nada()\"><script>falta.x</script>",
    );
    let chrome = Chrome::default();
    let acts = [
        Act::Write(Some("#nome".into()), "valb".into()),
        Act::Key("enter".into()),
    ];
    let play = chrome.play(page.url(), Device::Desktop, &acts).unwrap();
    assert_eq!(play.steps, ["1. digitou \"valb\"", "2. apertou Enter"]);
    assert_eq!(play.errors.len(), 2, "{:?}", play.errors);
    let lost = chrome.play(page.url(), Device::Desktop, &[Act::Click(".nada".into())]);
    assert!(
        lost.err()
            .unwrap()
            .to_string()
            .contains("passo 1: nada na tela combina")
    );
    chrome.close();
}

#[test]
fn the_ready_pieces_work_by_their_attributes() {
    let page = Page::new(
        "pieces",
        &format!(
            "<style>.l {{ float: left; width: 150px; min-height: 60px }} .l div {{ height: 40px }}</style><script>{}</script>
<button data-abre='#caixa' data-avisa='#salvo'>Abrir</button><dialog id=caixa><button data-fecha>Pronto</button></dialog>
<p id=salvo hidden>Salvo</p>
<div data-abas><button data-aba='#a'>A</button><button data-aba='#b'>B</button></div><p id=a>um</p><p id=b hidden>dois</p>
<div class=l id=x data-ordenar=t><div>Um</div><div>Dois</div></div><div class=l id=y data-ordenar=t><div>Tres</div></div>
<script>addEventListener('ordenou', (e) => console.error('em ' + e.detail.para.id + ' ' + e.detail.posicao))
const diz = () => console.error([caixa.open, salvo.hidden, a.hidden, b.hidden].join())</script><i onclick='diz()'>diz</i>",
            mocha_core::blend::pieces::script()
        ),
    );
    let chrome = Chrome::default();
    let click = |target: &str| Act::Click(target.into());
    let acts = [
        click("Abrir"),
        click("Pronto"),
        click("B"),
        click("diz"),
        Act::Drag("Um".into(), Goal::On("Tres".into())),
        Act::Drag("Um".into(), Goal::On("Dois".into())),
    ];
    let play = chrome.play(page.url(), Device::Mobile, &acts).unwrap();
    assert_eq!(
        play.errors[0], "false,false,true,false",
        "{:?}",
        play.errors
    );
    assert!(
        play.errors[1].starts_with("em y "),
        "{:?} {:?}",
        play.errors,
        play.steps
    );
    assert!(
        play.errors[2].starts_with("em x "),
        "{:?} {:?}",
        play.errors,
        play.steps
    );
    chrome.close();
}
