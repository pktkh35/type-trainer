//! จำภาษาและระดับล่าสุดไว้ในไฟล์ข้อความเล็ก ๆ
//! Windows: %APPDATA%\TypeTrainer\settings.txt

use std::path::PathBuf;

use crate::layout::Lang;
use crate::words::LEVELS;

pub struct Settings {
    pub lang: Lang,
    pub level: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self { lang: Lang::Th, level: 1 }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("TypeTrainer").join("settings.txt"))
}

pub fn load() -> Settings {
    let mut s = Settings::default();
    let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) else {
        return s;
    };
    parse_into(&text, &mut s);
    s
}

fn parse_into(text: &str, s: &mut Settings) {
    for line in text.lines() {
        match line.split_once('=').map(|(k, v)| (k.trim(), v.trim())) {
            Some(("lang", "th")) => s.lang = Lang::Th,
            Some(("lang", "en")) => s.lang = Lang::En,
            Some(("level", v)) => {
                if let Ok(n) = v.parse::<usize>() {
                    s.level = n.clamp(1, LEVELS);
                }
            }
            _ => {}
        }
    }
}

/// บันทึกไม่ได้ก็ไม่เป็นไร แค่จะไม่จำค่าไว้
pub fn save(s: &Settings) {
    let Some(p) = path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let lang = match s.lang {
        Lang::Th => "th",
        Lang::En => "en",
    };
    let _ = std::fs::write(p, format!("lang={lang}\nlevel={}\n", s.level));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_clamps() {
        let mut s = Settings::default();
        parse_into("lang=en\nlevel=9\njunk\n", &mut s);
        assert_eq!(s.lang, Lang::En);
        assert_eq!(s.level, LEVELS);
    }
}
