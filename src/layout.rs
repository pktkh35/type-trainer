//! ผังแป้นพิมพ์ (ANSI) พร้อมตัวอักษรอังกฤษ (QWERTY) และไทย (เกษมณี)

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lang {
    Th,
    En,
}

/// นิ้วที่รับผิดชอบปุ่ม: 0–3 มือซ้าย (ก้อย→ชี้), 4–7 มือขวา (ชี้→ก้อย), 8 = นิ้วโป้ง, 9 = ปุ่มควบคุม
pub type Finger = u8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Special {
    None,
    Backspace,
    Tab,
    Caps,
    Enter,
    LShift,
    RShift,
    Space,
    Mod, // Ctrl / Win / Alt — แสดงเฉย ๆ
}

#[derive(Clone, Debug)]
pub struct KeyDef {
    pub width: f32, // หน่วยเป็นความกว้างปุ่มมาตรฐาน
    pub special: Special,
    pub label: &'static str, // ใช้กับปุ่มพิเศษ
    pub en: (char, char),    // (ปกติ, กด Shift)
    pub th: (char, char),
    pub finger: Finger,
    pub egui_key: Option<eframe::egui::Key>,
    pub home_bump: bool,
}

impl KeyDef {
    pub fn chars(&self, lang: Lang) -> (char, char) {
        match lang {
            Lang::En => self.en,
            Lang::Th => self.th,
        }
    }
}

const NUL: char = '\0';

fn ch(en: (char, char), th: (char, char), finger: Finger, key: eframe::egui::Key) -> KeyDef {
    KeyDef {
        width: 1.0,
        special: Special::None,
        label: "",
        en,
        th,
        finger,
        egui_key: Some(key),
        home_bump: false,
    }
}

fn sp(width: f32, special: Special, label: &'static str, finger: Finger, key: Option<eframe::egui::Key>) -> KeyDef {
    KeyDef {
        width,
        special,
        label,
        en: (NUL, NUL),
        th: (NUL, NUL),
        finger,
        egui_key: key,
        home_bump: false,
    }
}

pub struct Layout {
    pub rows: Vec<Vec<KeyDef>>,
}

impl Layout {
    pub fn new() -> Self {
        use eframe::egui::Key as K;
        let r0 = vec![
            ch(('`', '~'), ('_', '%'), 0, K::Backtick),
            ch(('1', '!'), ('ๅ', '+'), 0, K::Num1),
            ch(('2', '@'), ('/', '๑'), 1, K::Num2),
            ch(('3', '#'), ('-', '๒'), 2, K::Num3),
            ch(('4', '$'), ('ภ', '๓'), 3, K::Num4),
            ch(('5', '%'), ('ถ', '๔'), 3, K::Num5),
            ch(('6', '^'), ('ุ', 'ู'), 4, K::Num6),
            ch(('7', '&'), ('ึ', '฿'), 4, K::Num7),
            ch(('8', '*'), ('ค', '๕'), 5, K::Num8),
            ch(('9', '('), ('ต', '๖'), 6, K::Num9),
            ch(('0', ')'), ('จ', '๗'), 7, K::Num0),
            ch(('-', '_'), ('ข', '๘'), 7, K::Minus),
            ch(('=', '+'), ('ช', '๙'), 7, K::Equals),
            sp(2.0, Special::Backspace, "Backspace", 7, Some(K::Backspace)),
        ];
        let r1 = vec![
            sp(1.5, Special::Tab, "Tab", 0, Some(K::Tab)),
            ch(('q', 'Q'), ('ๆ', '๐'), 0, K::Q),
            ch(('w', 'W'), ('ไ', '"'), 1, K::W),
            ch(('e', 'E'), ('ำ', 'ฎ'), 2, K::E),
            ch(('r', 'R'), ('พ', 'ฑ'), 3, K::R),
            ch(('t', 'T'), ('ะ', 'ธ'), 3, K::T),
            ch(('y', 'Y'), ('ั', 'ํ'), 4, K::Y),
            ch(('u', 'U'), ('ี', '๊'), 4, K::U),
            ch(('i', 'I'), ('ร', 'ณ'), 5, K::I),
            ch(('o', 'O'), ('น', 'ฯ'), 6, K::O),
            ch(('p', 'P'), ('ย', 'ญ'), 7, K::P),
            ch(('[', '{'), ('บ', 'ฐ'), 7, K::OpenBracket),
            ch((']', '}'), ('ล', ','), 7, K::CloseBracket),
            {
                let mut k = ch(('\\', '|'), ('ฃ', 'ฅ'), 7, K::Backslash);
                k.width = 1.5;
                k
            },
        ];
        let mut r2 = vec![
            sp(1.75, Special::Caps, "Caps", 0, None),
            ch(('a', 'A'), ('ฟ', 'ฤ'), 0, K::A),
            ch(('s', 'S'), ('ห', 'ฆ'), 1, K::S),
            ch(('d', 'D'), ('ก', 'ฏ'), 2, K::D),
            ch(('f', 'F'), ('ด', 'โ'), 3, K::F),
            ch(('g', 'G'), ('เ', 'ฌ'), 3, K::G),
            ch(('h', 'H'), ('้', '็'), 4, K::H),
            ch(('j', 'J'), ('่', '๋'), 4, K::J),
            ch(('k', 'K'), ('า', 'ษ'), 5, K::K),
            ch(('l', 'L'), ('ส', 'ศ'), 6, K::L),
            ch((';', ':'), ('ว', 'ซ'), 7, K::Semicolon),
            ch(('\'', '"'), ('ง', '.'), 7, K::Quote),
            sp(2.25, Special::Enter, "Enter", 7, Some(K::Enter)),
        ];
        r2[4].home_bump = true; // F
        r2[7].home_bump = true; // J
        let r3 = vec![
            sp(2.25, Special::LShift, "Shift", 0, None),
            ch(('z', 'Z'), ('ผ', '('), 0, K::Z),
            ch(('x', 'X'), ('ป', ')'), 1, K::X),
            ch(('c', 'C'), ('แ', 'ฉ'), 2, K::C),
            ch(('v', 'V'), ('อ', 'ฮ'), 3, K::V),
            ch(('b', 'B'), ('ิ', 'ฺ'), 3, K::B),
            ch(('n', 'N'), ('ื', '์'), 4, K::N),
            ch(('m', 'M'), ('ท', '?'), 4, K::M),
            ch((',', '<'), ('ม', 'ฒ'), 5, K::Comma),
            ch(('.', '>'), ('ใ', 'ฬ'), 6, K::Period),
            ch(('/', '?'), ('ฝ', 'ฦ'), 7, K::Slash),
            sp(2.75, Special::RShift, "Shift", 7, None),
        ];
        let r4 = vec![
            sp(1.25, Special::Mod, "Ctrl", 9, None),
            sp(1.25, Special::Mod, "Win", 9, None),
            sp(1.25, Special::Mod, "Alt", 9, None),
            sp(6.25, Special::Space, "", 8, Some(K::Space)),
            sp(1.25, Special::Mod, "Alt", 9, None),
            sp(1.25, Special::Mod, "Win", 9, None),
            sp(1.25, Special::Mod, "Menu", 9, None),
            sp(1.25, Special::Mod, "Ctrl", 9, None),
        ];
        Self { rows: vec![r0, r1, r2, r3, r4] }
    }

    pub fn keys(&self) -> impl Iterator<Item = (usize, usize, &KeyDef)> {
        self.rows
            .iter()
            .enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, k)| (r, c, k)))
    }

    /// หาตำแหน่งปุ่มของตัวอักษร: (แถว, คอลัมน์, ต้องกด Shift ไหม)
    pub fn locate(&self, c: char, lang: Lang) -> Option<(usize, usize, bool)> {
        if c == ' ' {
            return self.find_special(Special::Space).map(|(r, col)| (r, col, false));
        }
        for (r, col, k) in self.keys() {
            let (n, s) = k.chars(lang);
            if n == c {
                return Some((r, col, false));
            }
            if s == c {
                return Some((r, col, true));
            }
        }
        None
    }

    pub fn find_special(&self, sp: Special) -> Option<(usize, usize)> {
        self.keys().find(|(_, _, k)| k.special == sp).map(|(r, c, _)| (r, c))
    }

    pub fn find_egui_key(&self, key: eframe::egui::Key) -> Option<(usize, usize)> {
        self.keys().find(|(_, _, k)| k.egui_key == Some(key)).map(|(r, c, _)| (r, c))
    }
}
