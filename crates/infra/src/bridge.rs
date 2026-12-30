use std::io::{self, Read, Write};

use serde_json::Value;

const LARGEST: u32 = 1024 * 1024;

pub fn called(args: impl Iterator<Item = String>) -> bool {
    args.into_iter()
        .any(|arg| arg.starts_with("chrome-extension://") || arg == "extension@mocha.app")
}

pub fn read(mut input: impl Read) -> io::Result<Value> {
    let mut size = [0; 4];
    input.read_exact(&mut size)?;
    let size = u32::from_ne_bytes(size);
    if size > LARGEST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "mensagem grande demais",
        ));
    }
    let mut body = vec![0; size as usize];
    input.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

pub fn write(mut output: impl Write, message: &Value) -> io::Result<()> {
    let body = message.to_string();
    output.write_all(&(body.len() as u32).to_ne_bytes())?;
    output.write_all(body.as_bytes())?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_message_goes_and_comes_back() {
        let mut wire = Vec::new();
        write(&mut wire, &json!({ "type": "ideas", "é": 1 })).unwrap();
        assert_eq!(read(wire.as_slice()).unwrap()["é"], 1);
        assert!(read([255u8; 8].as_slice()).is_err());
    }

    #[test]
    fn only_a_browser_calls_the_bridge() {
        let called = |args: &[&str]| super::called(args.iter().map(|arg| (*arg).to_owned()));
        assert!(called(&["chrome-extension://abc/"]));
        assert!(called(&[
            "/x/app.mocha.extension.json",
            "extension@mocha.app"
        ]));
        assert!(!called(&["ler", "chrome"]));
    }
}
