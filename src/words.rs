//! คลังคำ 6 ระดับ และตัวสุ่มคำที่ไม่ซ้ำกัน
//!
//! - ในรอบเดียวกันไม่มีคำซ้ำ
//! - รอบใหม่จะไม่ใช้คำที่เพิ่งใช้ไป จนกว่าจะวนครบทั้งคลังของระดับนั้น
//! - ระดับ 1 สร้างกลุ่มตัวอักษรขึ้นใหม่ทุกรอบ และกันไม่ให้ซ้ำกับรอบก่อน

use std::collections::{HashMap, HashSet};

use crate::layout::Lang;

pub const LEVELS: usize = 6;

pub fn level_name(lang: Lang, level: usize) -> &'static str {
    match (lang, level) {
        (Lang::Th, 1) => "ตัวอักษรแถวเหย้า",
        (Lang::Th, 2) => "คำแถวเหย้า",
        (Lang::Th, 3) => "คำสั้นทุกแถว",
        (Lang::Th, 4) => "คำทั่วไป",
        (Lang::Th, 5) => "ประโยคสั้น",
        (Lang::Th, _) => "ประโยคยาว + Shift",
        (Lang::En, 1) => "Home-row letters",
        (Lang::En, 2) => "Home-row words",
        (Lang::En, 3) => "Short words",
        (Lang::En, 4) => "Common words",
        (Lang::En, 5) => "Short sentences",
        (Lang::En, _) => "Capitals, numbers & punctuation",
    }
}

pub fn level_detail(lang: Lang, level: usize) -> &'static str {
    match (lang, level) {
        (Lang::Th, 1) => "ฟ ห ก ด เ า ส ว ติดกัน 2–3 ตัว",
        (Lang::Th, 2) => "คำจากแถวเหย้า เพิ่ม ่ ้ ง",
        (Lang::Th, 3) => "คำ 2–4 ตัวจากทุกแถว ไม่ต้องกด Shift",
        (Lang::Th, 4) => "คำยาวขึ้น มีสระบน/ล่าง วรรณยุกต์ และ Shift บ้าง",
        (Lang::Th, 5) => "ประโยคสั้นในชีวิตประจำวัน",
        (Lang::Th, _) => "ประโยคยาว มีเลขไทย เครื่องหมาย และตัวที่ต้องกด Shift",
        (Lang::En, 1) => "a s d f g h j k l, 2–3 letters",
        (Lang::En, 2) => "words using only the home row",
        (Lang::En, 3) => "3–4 letter words from every row",
        (Lang::En, 4) => "longer everyday words",
        (Lang::En, 5) => "short lowercase sentences",
        (Lang::En, _) => "capitals, numbers and punctuation",
    }
}

/// จำนวนชิ้น (กลุ่มตัวอักษร/คำ/ประโยค) ต่อรอบ ให้แต่ละรอบใช้เวลาราว 1 นาที
fn items_per_round(level: usize) -> usize {
    match level {
        1 => 12,
        2 => 10,
        3 => 10,
        4 => 8,
        5 => 3,
        _ => 2,
    }
}

// ---------- คลังคำ ----------

const TH2: &[&str] = &[
    "กา", "ดา", "หา", "สา", "วา", "กาว", "ดาว", "สาว", "หาว", "ก้าว", "ห้าว", "ว่าว", "ห้า", "ฟ้า",
    "ฟาง", "หาง", "ห่าง", "ห้าง", "ว่าง", "วาง", "กาง", "ก้าง", "ด่าง", "สว่าง", "ส่ง", "ดง",
    "หวง", "ห่วง", "ด้วง", "ง่วง", "เกา", "เดา", "เสา", "เหา", "เก้า", "เห่า", "เหงา", "เกาะ",
    "สาก", "หาก", "ฝาก", "ดอก", "หวด", "สวด", "วาด", "กวาด", "ฟาด", "หาด", "สาด", "ก้อน",
];

const TH3: &[&str] = &[
    "ไป", "มา", "ตา", "ยา", "นา", "ใจ", "ไก่", "ไข่", "แม่", "พ่อ", "ลิง", "ม้า", "วัว", "หมา",
    "แมว", "นก", "ไม้", "บ้าน", "รถ", "ฝน", "ลม", "ไฟ", "น้ำ", "ปลา", "กิน", "นอน", "เล่น",
    "วิ่ง", "ดี", "ยิ้ม", "ร้อง", "ขา", "แขน", "มือ", "หัว", "ปาก", "ฟัน", "ผม", "หน้า", "แดง",
    "ขาว", "ดำ", "ปี", "วัน", "คน", "ครัว", "พี่", "น้อง", "ป้า", "ลุง", "ยาย", "ไม่", "ได้",
    "ให้", "เอา", "จาน", "แก้ว", "ถ้วย", "ข้าว", "ผัก", "นม", "ชา", "ร้าน", "ทาง", "บิน",
    "ว่าย", "ปิด", "เปิด", "ยืน", "เดิน", "นั่ง", "อ่าน", "เขียน", "ฟ้า", "ต้น", "ใบ", "ผึ้ง",
    "มด", "เต่า", "หมี", "เสือ", "งา", "ปีก",
];

const TH4: &[&str] = &[
    "โรงเรียน", "นักเรียน", "หนังสือ", "ดินสอ", "ยางลบ", "กระดาษ", "สมุด", "กระเป๋า", "รองเท้า",
    "เสื้อผ้า", "ห้องน้ำ", "ต้นไม้", "ดอกไม้", "ผีเสื้อ", "ช้าง", "ม้าลาย", "กระต่าย", "จระเข้",
    "ปลาวาฬ", "ทะเล", "ภูเขา", "แม่น้ำ", "ท้องฟ้า", "ก้อนเมฆ", "ฝนตก", "แสงแดด", "ดวงดาว",
    "อาหาร", "ขนมปัง", "ไอศกรีม", "ผลไม้", "แตงโม", "สับปะรด", "มะพร้าว", "ทุเรียน", "ส้มตำ",
    "ไก่ทอด", "ข้าวผัด", "คุณครู", "เพื่อน", "ครอบครัว", "คุณแม่", "คุณพ่อ", "ฟุตบอล",
    "จักรยาน", "รถไฟ", "เรือใบ", "เครื่องบิน", "คอมพิวเตอร์", "แป้นพิมพ์", "หน้าจอ", "วาดรูป",
    "ร้องเพลง", "ระบายสี", "ห้องสมุด", "สนามหญ้า", "ตลาดนัด", "โทรศัพท์", "นาฬิกา", "ร่มกันฝน",
    "ลูกบอล", "ตุ๊กตา", "ของเล่น", "การบ้าน", "วันหยุด", "ชายหาด", "ทรายขาว", "ปลาทอง",
    "นกแก้ว", "ลูกแมว", "ลูกหมา", "ผักบุ้ง", "แครอท", "มะม่วง", "กล้วยหอม", "ส้มโอ", "ชมพู่",
    "น้ำผึ้ง", "ไข่ดาว", "เต่าทอง", "หิ่งห้อย", "รุ้งกินน้ำ", "พระอาทิตย์", "พระจันทร์",
];

const TH5: &[&str] = &[
    "แมวนอนบนโซฟา", "ฉันชอบกินข้าวผัด", "วันนี้ฝนตกหนัก", "พ่อขับรถไปทำงาน", "แม่ทำกับข้าวอร่อย",
    "น้องเล่นฟุตบอล", "ครูสอนภาษาไทย", "ฉันไปโรงเรียนทุกวัน", "นกบินอยู่บนฟ้า", "ปลาว่ายน้ำในคลอง",
    "เพื่อนให้ขนมฉัน", "ดอกไม้สีแดงสวยมาก", "ช้างตัวใหญ่มาก", "พี่อ่านหนังสือการ์ตูน",
    "ฉันล้างมือก่อนกินข้าว", "ลมพัดเย็นสบาย", "กระต่ายกินแครอท", "หมาเห่าเสียงดัง", "ไก่ขันตอนเช้า",
    "เด็กวิ่งเล่นในสนาม", "ยายปลูกผักหลังบ้าน", "ตาพาไปตกปลา", "ฉันแปรงฟันก่อนนอน",
    "น้องวาดรูปบ้าน", "เราไปเที่ยวทะเล", "พระจันทร์ส่องแสง", "ผีเสื้อบินมาเกาะดอกไม้",
    "แม่ซื้อผลไม้ที่ตลาด", "ฉันช่วยแม่กวาดบ้าน", "เพื่อนชวนไปห้องสมุด", "ครูชมว่าเก่งมาก",
    "ลูกแมวนอนหลับปุ๋ย", "น้ำในแม่น้ำใสมาก", "เราร้องเพลงด้วยกัน", "พ่ออ่านนิทานให้ฟัง",
    "ฉันมีดินสอสีใหม่", "ต้นไม้ต้องการน้ำ", "รถไฟวิ่งเร็วมาก", "เต่าเดินช้าแต่ไม่หยุด",
    "วันเสาร์เราไปสวนสัตว์",
];

const TH6: &[&str] = &[
    "ห้องเรียนของเรามีนักเรียน ๓๐ คน",
    "ฉันมีดินสอ ๓ แท่ง และยางลบ ๑ ก้อน",
    "ฤดูฝนปีนี้ฝนตกบ่อยมาก ต้องพกร่มทุกวัน",
    "ศิลปะเป็นวิชาที่ฉันชอบที่สุดในโรงเรียน",
    "ขนมถุงนี้ราคา ๑๕ บาท ส่วนนมราคา ๑๒ บาท",
    "คุณครูถามว่า \"ใครทำการบ้านเสร็จแล้ว?\"",
    "ธงชาติไทยมี ๓ สี คือ แดง ขาว และน้ำเงิน",
    "หนึ่งสัปดาห์มี ๗ วัน หนึ่งปีมี ๑๒ เดือน",
    "เศรษฐีใจดีบริจาคหนังสือให้ห้องสมุด",
    "ฉลาดเรียนรู้ ใฝ่ศึกษา รักษาความสะอาด",
    "ฉันตื่นนอนตอน ๖ โมงเช้า แล้วไปโรงเรียน",
    "ซุปเปอร์มาร์เก็ตเปิดตั้งแต่ ๘ โมงเช้า",
    "เมฆฝนก่อตัวขึ้น (อีกไม่นานฝนจะตก)",
    "ฮิปโปโปเตมัสเป็นสัตว์ที่ชอบแช่น้ำ",
    "นักฟุตบอลยิงประตูได้ ๒ ลูก ทีมเราชนะ",
    "ภาษาไทยมีพยัญชนะ ๔๔ ตัว สระ ๒๑ รูป",
    "ณ โรงเรียนแห่งนี้ มีต้นไม้ใหญ่ ๙ ต้น",
    "ทุกเช้าเราเคารพธงชาติ และสวดมนต์ไหว้พระ",
    "ฉันเก็บเงินวันละ ๕ บาท ครบเดือนได้ ๑๕๐ บาท",
    "ผู้ใหญ่บ้านประกาศว่า พรุ่งนี้มีงานวัด",
    "เธอชอบอ่านนิทานเรื่อง \"กระต่ายกับเต่า\" ไหม?",
    "โลกหมุนรอบดวงอาทิตย์ ๑ รอบ ใช้เวลา ๑ ปี",
    "ฉัตรชัยได้คะแนนสอบ ๙๘ คะแนน เก่งมาก",
    "ตึกนี้สูง ๒๐ ชั้น มองเห็นวิวทั้งเมือง",
];

const EN2: &[&str] = &[
    "dad", "sad", "lad", "fad", "had", "has", "gas", "ask", "all", "fall", "hall", "glad",
    "flash", "shall", "lash", "dash", "sash", "gash", "jag", "lag", "hag", "sag", "flag",
    "alas", "salad", "add", "ads", "lass", "glass", "flask", "half", "falls", "halls", "shag",
    "gall", "gaff", "jazz", "kale", "lake", "jade", "fade", "safe", "shade", "glade",
];

const EN3: &[&str] = &[
    "cat", "dog", "sun", "cup", "pen", "red", "big", "run", "sit", "top", "box", "fox", "map",
    "hat", "bus", "egg", "ink", "jam", "kid", "leg", "mom", "net", "owl", "pig", "rug", "toy",
    "van", "web", "yes", "zoo", "ant", "bed", "cow", "dig", "fun", "gum", "hop", "ice", "joy",
    "key", "log", "mud", "nut", "pot", "rat", "sea", "tub", "wig", "yak", "zip", "bee", "car",
    "fish", "frog", "milk", "rain", "tree", "star", "moon", "duck", "bike", "cake", "book",
    "ball", "kite", "lamp", "nest", "rope", "sock", "tent", "wind", "jump", "swim", "play",
];

const EN4: &[&str] = &[
    "apple", "house", "water", "happy", "green", "teacher", "school", "friend", "pencil",
    "rabbit", "garden", "window", "yellow", "orange", "banana", "flower", "monkey", "turtle",
    "rocket", "planet", "family", "kitchen", "bottle", "candle", "dragon", "puzzle", "summer",
    "winter", "sister", "brother", "chicken", "elephant", "giraffe", "penguin", "dolphin",
    "rainbow", "picnic", "camera", "pillow", "blanket", "library", "bicycle", "morning",
    "evening", "holiday", "birthday", "sandwich", "computer", "keyboard", "homework",
    "notebook", "crayon", "scissors", "backpack", "football", "button", "jacket", "pocket",
];

const EN5: &[&str] = &[
    "the cat is on the mat", "i like to read books", "we play in the park", "the sun is hot today",
    "my dog can run fast", "she has a red kite", "the bird can sing", "we eat rice for lunch",
    "the fish swims in the pond", "i brush my teeth at night", "my friend is kind",
    "the moon is bright tonight", "he rides a blue bike", "we go to school by bus",
    "the baby is sleeping", "i drink milk every day", "the frog jumps high",
    "we draw pictures in class", "the tree has green leaves", "my mom cooks dinner",
    "the rabbit eats carrots", "it is raining outside", "we sing a happy song",
    "the duck swims in the lake", "i wash my hands", "the bus is big and yellow",
    "my teacher reads a story", "we plant a small tree", "the stars shine at night",
    "i have two new pencils",
];

const EN6: &[&str] = &[
    "My sister is 7 years old.", "We have 3 cats and 2 dogs!", "Is it time for lunch yet?",
    "Tom said, \"Let's play football!\"", "I scored 95% on my test.",
    "The shop opens at 8:30 in the morning.", "Bangkok is the capital of Thailand.",
    "Can you count from 1 to 10?", "Mr. Smith has a big (and noisy) dog.",
    "We read 12 books in March!", "Wow, the rocket goes up so fast!",
    "Monday, Tuesday and Friday are busy days.", "My phone number ends with 4-5-6.",
    "Please close the door, thank you.", "There are 24 hours in 1 day.",
    "Anna asked, \"Where is my red hat?\"", "The cake costs $5 and the juice costs $2.",
    "On Sunday we visit Grandma & Grandpa.", "Look! A rainbow after the rain.",
    "Our class has 30 students; 16 are girls.",
];

fn pool(lang: Lang, level: usize) -> &'static [&'static str] {
    match (lang, level) {
        (Lang::Th, 2) => TH2,
        (Lang::Th, 3) => TH3,
        (Lang::Th, 4) => TH4,
        (Lang::Th, 5) => TH5,
        (Lang::Th, _) => TH6,
        (Lang::En, 2) => EN2,
        (Lang::En, 3) => EN3,
        (Lang::En, 4) => EN4,
        (Lang::En, 5) => EN5,
        (Lang::En, _) => EN6,
    }
}

/// ตัวอักษรที่ใช้สร้างกลุ่มในระดับ 1 (ไม่มีสระบน/ล่าง จะได้อ่านง่าย)
fn level1_letters(lang: Lang) -> &'static [char] {
    match lang {
        Lang::Th => &['ฟ', 'ห', 'ก', 'ด', 'เ', 'า', 'ส', 'ว'],
        Lang::En => &['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l'],
    }
}

// ---------- ตัวสุ่ม ----------

/// xorshift เล็ก ๆ ไม่ต้องพึ่ง crate เพิ่ม
struct Rng(u64);

impl Rng {
    fn seeded() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Rng(t | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

pub struct WordSource {
    rng: Rng,
    /// คิวลำดับคำที่ยังไม่ได้ใช้ของแต่ละ (ภาษา, ระดับ)
    queues: HashMap<(Lang, usize), Vec<usize>>,
    /// คำที่ใช้ในรอบล่าสุดของแต่ละ (ภาษา, ระดับ) กันไม่ให้รอบติดกันซ้ำตอนวนคลังใหม่
    last_round: HashMap<(Lang, usize), Vec<usize>>,
    /// กลุ่มตัวอักษรระดับ 1 ของรอบก่อน กันไม่ให้ซ้ำรอบติดกัน
    last_level1: HashMap<Lang, HashSet<String>>,
}

impl WordSource {
    pub fn new() -> Self {
        Self { rng: Rng::seeded(), queues: HashMap::new(), last_round: HashMap::new(), last_level1: HashMap::new() }
    }

    /// สร้างข้อความสำหรับหนึ่งรอบ
    pub fn round(&mut self, lang: Lang, level: usize) -> String {
        let level = level.clamp(1, LEVELS);
        let n = items_per_round(level);
        let items = if level == 1 { self.level1(lang, n) } else { self.draw(lang, level, n) };
        items.join(" ")
    }

    fn level1(&mut self, lang: Lang, n: usize) -> Vec<String> {
        let letters = level1_letters(lang);
        let prev = self.last_level1.remove(&lang).unwrap_or_default();
        let mut seen = HashSet::new();
        let mut out = Vec::with_capacity(n);
        let mut tries = 0;
        while out.len() < n && tries < 10_000 {
            tries += 1;
            let len = 2 + self.rng.below(2); // 2–3 ตัว
            let mut g = String::new();
            let mut last = '\0';
            for _ in 0..len {
                // ไม่ให้ตัวเดียวกันติดกัน จะได้ฝึกย้ายนิ้วจริง
                let mut c = letters[self.rng.below(letters.len())];
                while c == last {
                    c = letters[self.rng.below(letters.len())];
                }
                g.push(c);
                last = c;
            }
            // ภาษาไทย: ไม่เริ่มกลุ่มด้วย "า" ให้ดูเป็นธรรมชาติ
            if lang == Lang::Th && g.starts_with('า') {
                continue;
            }
            if seen.contains(&g) || prev.contains(&g) {
                continue;
            }
            seen.insert(g.clone());
            out.push(g);
        }
        self.last_level1.insert(lang, seen);
        out
    }

    fn draw(&mut self, lang: Lang, level: usize, n: usize) -> Vec<String> {
        let words = pool(lang, level);
        let n = n.min(words.len());
        let mut picked: Vec<usize> = Vec::with_capacity(n);
        let last = self.last_round.remove(&(lang, level)).unwrap_or_default();
        while picked.len() < n {
            let queue = self.queues.entry((lang, level)).or_default();
            if queue.is_empty() {
                // วนครบคลังแล้ว: สับใหม่ แล้วดันคำของรอบนี้และรอบก่อนไปไว้ท้ายสุด
                let mut all: Vec<usize> = (0..words.len()).collect();
                self.rng.shuffle(&mut all);
                all.sort_by_key(|i| picked.contains(i) || last.contains(i));
                // คิวหยิบจากท้าย จึงกลับลำดับ
                all.reverse();
                *self.queues.get_mut(&(lang, level)).unwrap() = all;
                continue;
            }
            let i = queue.pop().unwrap();
            if !picked.contains(&i) {
                picked.push(i);
            }
        }
        let out = picked.iter().map(|&i| words[i].to_string()).collect();
        self.last_round.insert((lang, level), picked);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Layout;

    #[test]
    fn every_char_is_typeable() {
        let layout = Layout::new();
        for lang in [Lang::Th, Lang::En] {
            for level in 2..=LEVELS {
                for w in pool(lang, level) {
                    for c in w.chars() {
                        assert!(layout.locate(c, lang).is_some(), "พิมพ์ไม่ได้: {c:?} ใน {w:?} ({lang:?} ระดับ {level})");
                    }
                }
            }
        }
    }

    #[test]
    fn early_levels_need_no_shift() {
        let layout = Layout::new();
        for lang in [Lang::Th, Lang::En] {
            for level in 2..=3 {
                for w in pool(lang, level) {
                    for c in w.chars() {
                        let (_, _, shift) = layout.locate(c, lang).unwrap();
                        assert!(!shift, "ระดับ {level} ไม่ควรต้องกด Shift: {c:?} ใน {w:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn no_duplicate_pool_entries() {
        for lang in [Lang::Th, Lang::En] {
            for level in 2..=LEVELS {
                let p = pool(lang, level);
                let set: HashSet<_> = p.iter().collect();
                assert_eq!(set.len(), p.len(), "คำซ้ำในคลัง {lang:?} ระดับ {level}");
            }
        }
    }

    #[test]
    fn rounds_do_not_repeat() {
        let mut src = WordSource::new();
        for lang in [Lang::Th, Lang::En] {
            for level in 1..=LEVELS {
                let mut prev: HashSet<String> = HashSet::new();
                // วนหลายรอบให้ข้ามจุดที่คลังหมดแล้วสับใหม่ด้วย
                let rounds = if level == 1 { 20 } else { 3 * pool(lang, level).len() / items_per_round(level) + 2 };
                for _ in 0..rounds {
                    let items: Vec<String> = if level == 1 {
                        src.level1(lang, items_per_round(1))
                    } else {
                        src.draw(lang, level, items_per_round(level))
                    };
                    let this: HashSet<String> = items.iter().cloned().collect();
                    assert_eq!(this.len(), items.len(), "ซ้ำในรอบเดียวกัน");
                    assert!(this.is_disjoint(&prev), "ซ้ำกับรอบก่อน {lang:?} ระดับ {level}");
                    prev = this;
                }
            }
        }
    }
}
