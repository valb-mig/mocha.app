use serde_json::Value;

const LAYOUT: [&str; 12] = [
    "width", "height", "top", "left", "right", "bottom", "margin", "padding", "inset", "fontSize",
    "gap", "border",
];
const PAINT: [&str; 3] = ["filter", "backdropFilter", "boxShadow"];
const SLOW: u64 = 600;
const CROWD: usize = 6;

pub fn warnings(report: &Value, reply: bool, source: &str) -> Vec<String> {
    let moves = report["animacoes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut told = Vec::new();
    for one in moves {
        let place = format!("{} ({})", text(&one["onde"]), text(&one["nome"]));
        let changed = |known: &[&str]| -> Vec<&str> {
            let names = one["muda"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str);
            names
                .filter(|name| known.iter().any(|start| name.starts_with(start)))
                .collect()
        };
        let layout = changed(&LAYOUT);
        if !layout.is_empty() {
            told.push(format!(
                "{place} anima {}: refaz o layout a cada quadro; use transform e opacity",
                layout.join(", ")
            ));
        }
        let paint = changed(&PAINT);
        if !paint.is_empty() && one["repete"] == "sem parar" {
            told.push(format!(
                "{place} anima {} sem parar: pesa na tela inteira; use uma imagem já desfocada ou anime só opacity",
                paint.join(", ")
            ));
        }
    }
    let endless = moves
        .iter()
        .filter(|one| one["repete"] == "sem parar")
        .count();
    if endless > CROWD {
        told.push(format!(
            "{endless} animações sem parar ao mesmo tempo: deixe poucas"
        ));
    }
    if reply && report["total"].as_u64().is_some_and(|total| total > SLOW) && endless == 0 {
        told.push(format!(
            "a resposta leva {} ms: até uns 300 ms parece imediata",
            report["total"]
        ));
    }
    if !moves.is_empty() && !source.contains("prefers-reduced-motion") {
        told.push("sem prefers-reduced-motion: quem pede menos movimento recebe tudo".into());
    }
    told.sort();
    told.dedup();
    told
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn heavy_motion_is_told_apart() {
        let one = |changed: &str, repeat: Value| json!({ "onde": "div", "nome": "x", "muda": [changed], "repete": repeat });
        let calm = json!({ "total": 200, "animacoes": [one("transform", json!(1))] });
        assert!(warnings(&calm, true, "@media (prefers-reduced-motion)").is_empty());
        let moves = [
            one("marginLeft", json!(1)),
            one("backdropFilter", json!("sem parar")),
        ];
        let heavy = json!({ "total": 900, "animacoes": moves });
        assert_eq!(warnings(&heavy, false, "").len(), 3);
        assert!(warnings(&json!({ "total": 0, "animacoes": [] }), true, "").is_empty());
    }
}
