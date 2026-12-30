const HEAD: usize = 6;
const ENTRY: usize = 16;

pub struct Picture<'p> {
    pub size: u32,
    pub png: &'p [u8],
}

pub fn pack(pictures: &[Picture]) -> Vec<u8> {
    let mut file = vec![0, 0, 1, 0];
    file.extend((pictures.len() as u16).to_le_bytes());
    let mut at = HEAD + ENTRY * pictures.len();
    for picture in pictures {
        let side = u8::try_from(picture.size).unwrap_or(0);
        file.extend([side, side, 0, 0, 1, 0, 32, 0]);
        file.extend((picture.png.len() as u32).to_le_bytes());
        file.extend((at as u32).to_le_bytes());
        at += picture.png.len();
    }
    for picture in pictures {
        file.extend(picture.png);
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_picture_is_found_by_its_entry() {
        let file = pack(&[
            Picture {
                size: 16,
                png: b"abc",
            },
            Picture {
                size: 256,
                png: b"de",
            },
        ]);
        assert_eq!(file[..6], [0, 0, 1, 0, 2, 0]);
        assert_eq!((file[6], file[22]), (16, 0));
        assert_eq!(file[14..22], [3, 0, 0, 0, 38, 0, 0, 0]);
        assert_eq!(&file[38..], b"abcde");
    }
}
