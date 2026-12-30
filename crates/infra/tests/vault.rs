use std::path::PathBuf;
use std::sync::Arc;
use std::{env, fs, process};

use mocha_core::blend::Status;
use mocha_core::blend::comment::{Area, Mark, Target};
use mocha_core::blend::device::Device;
use mocha_core::board::Note;
use mocha_core::idea::Kind;
use mocha_core::vault::{Change, Origin};
use mocha_core::web::{Image, Web};
use mocha_core::{Error, Result, Vault};
use mocha_infra::disk::Disk;

struct Room {
    vault: Vault,
    root: PathBuf,
}

impl Room {
    fn new(name: &str) -> Self {
        let root = env::temp_dir().join(format!("mocha-test-{}-{name}", process::id()));
        let vault = Vault::open(Arc::new(Disk::new(root.clone()))).unwrap();
        Self { vault, root }
    }

    fn text(&self, path: &str) -> String {
        fs::read_to_string(self.root.join("ideias").join(path)).unwrap()
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct Still;

impl Web for Still {
    fn image(&self, _: &str, link: Option<&str>) -> Result<Image> {
        let link = link.map(str::to_owned);
        Ok(Image {
            name: "Foto Boa.PNG".into(),
            data: vec![1, 2, 3],
            link,
        })
    }

    fn icons(&self, _: &str, _: &str) -> Result<Vec<String>> {
        Err(Error::new("sem rede"))
    }

    fn icon(&self, _: &str, _: &str) -> Result<String> {
        Err(Error::new("sem rede"))
    }
}

const SCREEN: &str = "<title>Fila · A</title><link rel=\"stylesheet\" href=\"componentes.css\">";

#[test]
fn a_new_version_leaves_discarded_screens_behind() {
    let room = Room::new("carry");
    let vault = &room.vault;
    let slug = vault.create("Loja", Kind::App).unwrap().slug;
    vault
        .create_blend(&slug, Origin::Starter { kit: true }, "")
        .unwrap();
    for file in ["a.html", "b.html"] {
        vault.write(&slug, 1, file, SCREEN).unwrap();
    }
    let mark = |file: &str, status| Change {
        file: file.into(),
        group: None,
        status: Some(Some(status)),
    };
    let marks = vec![
        mark("a.html", Status::Chosen),
        mark("b.html", Status::Discarded),
    ];
    vault.organize(&slug, 1, marks).unwrap();

    let next = vault
        .create_blend(&slug, Origin::Newest, "# v2 · Dois")
        .unwrap();
    let files: Vec<&str> = next
        .screens
        .iter()
        .map(|screen| screen.file.as_str())
        .collect();
    assert_eq!(files, ["index.html", "a.html"]);
    assert_eq!(
        (next.version, next.based, next.title.as_deref()),
        (2, Some(1), Some("Dois"))
    );
    assert!(next.screens.iter().all(|screen| !screen.fresh));
    assert_eq!(next.screens[1].status, Some(Status::Chosen));
}

#[test]
fn the_starter_follows_its_own_rules() {
    let room = Room::new("starter");
    for (name, kind, kit) in [("App", Kind::App, true), ("Selo", Kind::Piece, true)] {
        let slug = room.vault.create(name, kind).unwrap().slug;
        room.vault
            .create_blend(&slug, Origin::Starter { kit }, "")
            .unwrap();
        let issues = room.vault.check(&slug, 1).unwrap();
        assert!(issues.is_empty(), "{name}: {issues:?}");
    }
}

#[test]
fn generated_files_follow_their_sources() {
    let room = Room::new("built");
    let slug = room.vault.create("Loja", Kind::App).unwrap().slug;
    room.vault
        .create_blend(&slug, Origin::Starter { kit: false }, "")
        .unwrap();
    let parts = room.root.join("ideias/loja/blends/v1/partes");
    fs::create_dir_all(&parts).unwrap();
    fs::write(parts.join("topo.html"), "<body><b>oi</b></body>").unwrap();
    room.vault.build(&slug, 1).unwrap();
    assert!(
        room.text("loja/blends/v1/partes.js")
            .contains("\"topo\": \"<b>oi</b>\"")
    );
    room.vault
        .add_icon(&slug, 1, "Estrela Cheia", "<svg/>".into())
        .unwrap();
    assert!(
        room.text("loja/blends/v1/tokens.css")
            .contains("--icon-estrela-cheia: url(")
    );
    assert!(room.vault.write(&slug, 1, "partes.js", "x").is_err());
    assert!(room.vault.write(&slug, 1, "../v9.html", "x").is_err());
}

#[test]
fn a_repeated_image_keeps_its_first_note() {
    let room = Room::new("board");
    let slug = room.vault.create("Loja", Kind::App).unwrap().slug;
    let add = |folder: &str, note: &str| {
        let note = Note {
            note: Some(note.into()),
            link: Some("https://a.b/".into()),
        };
        room.vault
            .add_reference(&slug, &Still, "", folder, note)
            .unwrap()
    };
    let first = add("Checkout", "cor");
    let again = add("checkout", "outra");
    assert!(!first.existed && again.existed);
    assert_eq!(again.reference.id, "Checkout/foto-boa.png");
    assert_eq!(again.reference.note.as_deref(), Some("cor"));

    let moved = room
        .vault
        .move_reference(&slug, "Checkout/foto-boa.png", "")
        .unwrap();
    assert_eq!(
        (moved.id.as_str(), moved.note.as_deref()),
        ("foto-boa.png", Some("cor"))
    );
    assert!(
        !room
            .root
            .join("ideias/loja/referencias/Checkout/referencias.json")
            .exists()
    );
}

#[test]
fn ideas_are_found_by_a_piece_of_the_name() {
    let room = Room::new("find");
    for name in ["corvo", "corvo — threads", "Aço personal"] {
        room.vault.create(name, Kind::App).unwrap();
    }
    assert_eq!(room.vault.find("corvo").unwrap(), "corvo");
    assert_eq!(room.vault.find("aco").unwrap(), "aco-personal");
    assert_eq!(room.vault.find("threads").unwrap(), "corvo-threads");
    assert!(room.vault.find("nada").is_err());
    assert!(room.vault.find("../ideias").is_err());
}

#[test]
fn a_comment_is_answered_reopened_and_dropped() {
    let room = Room::new("comments");
    let vault = &room.vault;
    let slug = vault.create("Loja", Kind::App).unwrap().slug;
    vault
        .create_blend(&slug, Origin::Starter { kit: false }, "")
        .unwrap();
    let add = |text: &str| {
        let area = Area {
            x: 1.into(),
            y: 2.into(),
            width: 3.into(),
            height: 4.into(),
            fixed: None,
        };
        let target = Target {
            selector: "p".into(),
            text: String::new(),
            elements: Vec::new(),
        };
        vault.add_comment(
            &slug,
            1,
            ("index.html", Device::Mobile),
            Mark { area, target },
            text,
        )
    };
    let (first, second) = (add(" menor ").unwrap(), add("maior").unwrap());
    assert!(add("  ").is_err());
    assert_ne!(first.id, second.id);
    assert_eq!(
        (first.text.as_str(), vault.open_comments(&slug).unwrap()),
        ("menor", 2)
    );

    vault.resolve(&slug, 1, &first.id, "feito").unwrap();
    assert_eq!(vault.open_comments(&slug).unwrap(), 1);
    vault.reopen(&slug, 1, &first.id).unwrap();
    assert_eq!(vault.comments(&slug, 1)[0].answer, None);
    vault.drop_comment(&slug, 1, &second.id).unwrap();
    assert_eq!(vault.comments(&slug, 1).len(), 1);
    assert!(vault.drop_comment(&slug, 1, "nada").is_err());
}

#[test]
fn a_topic_is_written_renamed_and_thrown_away() {
    let room = Room::new("topics");
    let vault = &room.vault;
    let slug = vault.create("Loja", Kind::App).unwrap().slug;
    let titles = || -> Vec<String> {
        vault
            .topics(&slug)
            .unwrap()
            .into_iter()
            .map(|topic| topic.title)
            .collect()
    };
    let first = vault.new_topic(&slug).unwrap().title;
    let second = vault.new_topic(&slug).unwrap().title;
    assert_eq!(titles(), ["Visão geral", "Sem título", "Sem título 2"]);
    vault.write_topic(&slug, &first, "oi").unwrap();
    assert_eq!(
        vault.rename_topic(&slug, &first, "Cores: base").unwrap(),
        "Cores base"
    );
    assert_eq!(
        vault.rename_topic(&slug, &second, "Cores base").unwrap(),
        "Cores base 2"
    );
    assert_eq!(titles(), ["Visão geral", "Cores base", "Cores base 2"]);
    assert_eq!(room.text("loja/briefing/Cores base.md"), "oi");
    vault.trash_topic(&slug, "Cores base").unwrap();
    assert_eq!(titles(), ["Visão geral", "Cores base 2"]);
    let bin = fs::read_dir(room.root.join(".lixeira"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert!(bin.path().join("Cores base.md").exists());
    assert_eq!(
        vault.sketch(&slug, "Foto 1.PNG", b"a").unwrap(),
        "assets/foto-1.png"
    );
    assert_eq!(
        vault.sketch(&slug, "foto-1.png", b"b").unwrap(),
        "assets/foto-1-2.png"
    );
}

#[test]
fn the_board_is_noted_sorted_and_cleaned() {
    let room = Room::new("tidy");
    let vault = &room.vault;
    let slug = vault.create("Loja", Kind::App).unwrap().slug;
    let add = |name: &str, data: u8, folder: &str| {
        let image = Image {
            name: name.into(),
            data: vec![data],
            link: None,
        };
        vault
            .add_image(&slug, image, folder, None)
            .unwrap()
            .reference
            .id
    };
    let (loose, inside) = (add("a.png", 1, ""), add("b.png", 2, "Cores"));
    vault.note_reference(&slug, &inside, " o azul ").unwrap();
    assert_eq!(
        vault.rename_folder(&slug, "cores", "Paleta").unwrap(),
        "Paleta"
    );
    let kept = vault.references(&slug, "Paleta").unwrap();
    assert_eq!(kept[0].note.as_deref(), Some("o azul"));
    vault.note_reference(&slug, "Paleta/b.png", "").unwrap();
    assert!(
        !room
            .root
            .join("ideias/loja/referencias/Paleta/referencias.json")
            .exists()
    );
    assert_eq!(vault.new_folder(&slug, "Paleta").unwrap(), "Paleta 2");
    vault.trash_reference(&slug, &loose).unwrap();
    vault.trash_folder(&slug, "Paleta").unwrap();
    assert!(vault.board(&slug).unwrap().is_empty());
    assert!(vault.trash_reference(&slug, "../loja.json").is_err());
    let bins: Vec<_> = fs::read_dir(room.root.join(".lixeira"))
        .unwrap()
        .flatten()
        .collect();
    let found = |rest: &str| bins.iter().any(|bin| bin.path().join(rest).exists());
    assert!(found("referencias/a.png") && found("referencias/Paleta/b.png"));
}
