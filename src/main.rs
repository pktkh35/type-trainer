// ซ่อนหน้าต่าง console ตอน build แบบ release บน Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod layout;
mod settings;
mod updater;
mod words;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, text::LayoutJob, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily,
    FontId, Pos2, Rect, Stroke, StrokeKind, TextFormat, Vec2,
};
use layout::{KeyDef, Lang, Layout, Special};

// ---------- สี ----------
const BG: Color32 = Color32::from_rgb(0x16, 0x17, 0x1a);
const PANEL: Color32 = Color32::from_rgb(0x1d, 0x1f, 0x23);
const KEY: Color32 = Color32::from_rgb(0x27, 0x29, 0x2f);
const KEY_EDGE: Color32 = Color32::from_rgb(0x10, 0x11, 0x13);
const KEY_DOWN: Color32 = Color32::from_rgb(0x3b, 0x3e, 0x46);
const KEY_MOD: Color32 = Color32::from_rgb(0x21, 0x23, 0x28);
const TEXT: Color32 = Color32::from_rgb(0xec, 0xe9, 0xe2);
const MUTED: Color32 = Color32::from_rgb(0x8e, 0x8b, 0x84);
const FAINT: Color32 = Color32::from_rgb(0x62, 0x60, 0x5b);
const ACCENT: Color32 = Color32::from_rgb(0xf2, 0xb1, 0x3c);
const ACCENT_INK: Color32 = Color32::from_rgb(0x2a, 0x1d, 0x05);
const ERROR: Color32 = Color32::from_rgb(0xef, 0x66, 0x5b);
const ERROR_BG: Color32 = Color32::from_rgb(0x4a, 0x22, 0x20);
const GOOD: Color32 = Color32::from_rgb(0x8f, 0xc9, 0x8a);

/// สีแถบนิ้ว (ซ้ายก้อย→ชี้, ขวาชี้→ก้อย) โทนหม่น ไม่แย่งความสนใจจากปุ่มถัดไป
fn finger_color(f: u8) -> Color32 {
    match f {
        0 | 7 => Color32::from_rgb(0x8a, 0x6f, 0xb3),
        1 | 6 => Color32::from_rgb(0x5f, 0x8f, 0xb8),
        2 | 5 => Color32::from_rgb(0x5d, 0xa3, 0x8c),
        3 | 4 => Color32::from_rgb(0xb8, 0x8c, 0x5a),
        8 => Color32::from_rgb(0x70, 0x6e, 0x69),
        _ => Color32::TRANSPARENT,
    }
}

fn finger_name(f: u8) -> &'static str {
    match f {
        0 => "ก้อยซ้าย",
        1 => "นางซ้าย",
        2 => "กลางซ้าย",
        3 => "ชี้ซ้าย",
        4 => "ชี้ขวา",
        5 => "กลางขวา",
        6 => "นางขวา",
        7 => "ก้อยขวา",
        8 => "นิ้วโป้ง",
        _ => "",
    }
}

// ---------- สถานะ ----------
#[derive(Clone, Copy)]
struct Typed {
    ch: char,
    correct: bool,
}

struct App {
    layout: Layout,
    lang: Lang,
    level: usize,
    words: words::WordSource,
    target: Vec<char>,
    typed: Vec<Typed>,
    started: Option<Instant>,
    finished: Option<Duration>,
    keystrokes: u32,
    mistakes: u32,
    miss_by_char: HashMap<char, u32>,
    held: Vec<(usize, usize)>,
    shift_held: bool,
    last_wrong_key: Option<(usize, usize)>,
    update: updater::Shared,
    /// ยังอยู่หน้าโหลด (รอเช็กเวอร์ชัน/อัปเดต)
    loading: bool,
    /// ตำแหน่งแถบด้านบน ใช้เช็กว่าเมาส์ชี้อยู่ไหม (โหมดโฟกัส)
    bar_rect: Rect,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        style(&cc.egui_ctx);
        let saved = settings::load();
        let mut app = Self {
            layout: Layout::new(),
            lang: saved.lang,
            level: saved.level,
            words: words::WordSource::new(),
            target: vec![],
            typed: vec![],
            started: None,
            finished: None,
            keystrokes: 0,
            mistakes: 0,
            miss_by_char: HashMap::new(),
            held: vec![],
            shift_held: false,
            last_wrong_key: None,
            update: updater::spawn_check(cc.egui_ctx.clone()),
            bar_rect: Rect::NOTHING,
            loading: true,
        };
        app.new_round();
        app
    }

    /// สุ่มคำชุดใหม่ (ไม่ซ้ำรอบก่อน)
    fn new_round(&mut self) {
        self.target = self.words.round(self.lang, self.level).chars().collect();
        self.reset_progress();
    }

    /// พิมพ์ชุดเดิมซ้ำตั้งแต่ต้น
    fn retry(&mut self) {
        self.reset_progress();
    }

    fn reset_progress(&mut self) {
        self.typed.clear();
        self.started = None;
        self.finished = None;
        self.keystrokes = 0;
        self.mistakes = 0;
        self.miss_by_char.clear();
        self.last_wrong_key = None;
    }

    fn set_lang(&mut self, lang: Lang) {
        if self.lang != lang {
            self.lang = lang;
            self.save();
            self.new_round();
        }
    }

    fn set_level(&mut self, level: usize) {
        let level = level.clamp(1, words::LEVELS);
        if self.level != level {
            self.level = level;
            self.save();
            self.new_round();
        }
    }

    fn save(&self) {
        settings::save(&settings::Settings { lang: self.lang, level: self.level });
    }

    fn typing(&self) -> bool {
        self.started.is_some() && self.finished.is_none()
    }

    fn elapsed(&self) -> Duration {
        match (self.finished, self.started) {
            (Some(d), _) => d,
            (None, Some(t)) => t.elapsed(),
            _ => Duration::ZERO,
        }
    }

    /// ความเร็วแบบมาตรฐาน: 5 ตัวอักษร = 1 คำ (นับเฉพาะที่พิมพ์ถูก)
    fn wpm(&self) -> f32 {
        let mins = self.elapsed().as_secs_f32() / 60.0;
        if mins < 0.05 {
            return 0.0;
        }
        let correct = self.typed.iter().filter(|t| t.correct).count() as f32;
        correct / 5.0 / mins
    }

    fn accuracy(&self) -> f32 {
        if self.keystrokes == 0 {
            100.0
        } else {
            100.0 * (self.keystrokes - self.mistakes) as f32 / self.keystrokes as f32
        }
    }

    fn type_char(&mut self, c: char, pos: (usize, usize)) {
        if self.finished.is_some() {
            return;
        }
        let Some(&expected) = self.target.get(self.typed.len()) else { return };
        if self.started.is_none() {
            self.started = Some(Instant::now());
        }
        self.keystrokes += 1;
        let correct = c == expected;
        if correct {
            self.last_wrong_key = None;
        } else {
            self.mistakes += 1;
            *self.miss_by_char.entry(expected).or_default() += 1;
            self.last_wrong_key = Some(pos);
        }
        self.typed.push(Typed { ch: c, correct });
        if self.typed.len() == self.target.len() {
            self.finished = Some(self.started.map(|t| t.elapsed()).unwrap_or_default());
        }
    }

    fn backspace(&mut self) {
        if self.finished.is_none() {
            self.typed.pop();
            self.last_wrong_key = None;
        }
    }

    /// รับปุ่มจากตำแหน่งจริงบนแป้น (physical key) แล้วแปลงเป็นตัวอักษรตามผังที่ฝึก
    /// จึงฝึกภาษาไทยได้แม้เครื่องตั้งภาษาอังกฤษอยู่ และกลับกัน
    fn handle_input(&mut self, ctx: &egui::Context) {
        let events = ctx.input_mut(|i| {
            self.shift_held = i.modifiers.shift;
            // กินอีเวนต์คีย์บอร์ดทั้งหมด เพื่อไม่ให้ Space/Enter ไปกดปุ่มใน UI
            let ev: Vec<egui::Event> = i
                .events
                .iter()
                .filter(|e| matches!(e, egui::Event::Key { .. }))
                .cloned()
                .collect();
            i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_)));
            ev
        });

        for e in events {
            let egui::Event::Key { key, physical_key, pressed, repeat, modifiers, .. } = e else {
                continue;
            };
            let k = physical_key.unwrap_or(key);
            let pos = self.layout.find_egui_key(k);

            if !pressed {
                self.held.retain(|p| Some(*p) != pos);
                continue;
            }
            if let Some(p) = pos {
                if !self.held.contains(&p) {
                    self.held.push(p);
                }
            }
            // Ctrl+1–6 เปลี่ยนระดับ (ใช้ Ctrl เพราะปุ่มตัวเลขเป็นตัวอักษรไทย เช่น 4 = ภ)
            if modifiers.ctrl || modifiers.command {
                if !repeat {
                    let lvl = match k {
                        egui::Key::Num1 => Some(1),
                        egui::Key::Num2 => Some(2),
                        egui::Key::Num3 => Some(3),
                        egui::Key::Num4 => Some(4),
                        egui::Key::Num5 => Some(5),
                        egui::Key::Num6 => Some(6),
                        _ => None,
                    };
                    if let Some(l) = lvl {
                        self.set_level(l);
                    }
                }
                continue;
            }
            if modifiers.alt {
                continue;
            }
            match k {
                egui::Key::Escape => self.retry(),
                egui::Key::Backspace => self.backspace(),
                egui::Key::Enter if !repeat => {
                    if self.finished.is_some() {
                        self.new_round();
                    }
                }
                egui::Key::F2 if !repeat => {
                    self.set_lang(if self.lang == Lang::Th { Lang::En } else { Lang::Th })
                }
                egui::Key::Space => {
                    if let Some(p) = pos {
                        self.type_char(' ', p)
                    }
                }
                _ => {
                    if let Some((r, c)) = pos {
                        let kd = &self.layout.rows[r][c];
                        let (n, s) = kd.chars(self.lang);
                        let out = if modifiers.shift { s } else { n };
                        if out != '\0' {
                            self.type_char(out, (r, c));
                        }
                    }
                }
            }
        }
        // ถ้าหน้าต่างเสียโฟกัส ปุ่มที่ค้างอยู่ให้ปล่อย
        if !ctx.input(|i| i.focused) {
            self.held.clear();
            self.shift_held = false;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        if self.loading {
            let state = self.update.lock().map(|g| g.clone()).unwrap_or(updater::UpdateState::UpToDate);
            match state {
                updater::UpdateState::Checking => return loading_screen(ui, "กำลังตรวจสอบเวอร์ชัน…", None),
                updater::UpdateState::Downloading { version, progress } => {
                    return loading_screen(ui, &format!("กำลังอัปเดตเป็น v{version}"), Some(progress));
                }
                // ถ้าเปิดใหม่ไม่สำเร็จ จะเข้าโปรแกรมและมีปุ่ม "เปิดใหม่" บนแถบด้านบน
                updater::UpdateState::Installed { .. } if updater::relaunch(ctx) => return,
                _ => self.loading = false,
            }
        }
        self.handle_input(ctx);

        // ระหว่างพิมพ์ อัปเดตตัวจับเวลาทุก 1 วินาทีเท่านั้น (ไม่วาดรัวทุกเฟรม ประหยัด CPU)
        if self.started.is_some() && self.finished.is_none() {
            ctx.request_repaint_after(Duration::from_millis(1000));
        }

        // โหมดโฟกัส: ระหว่างพิมพ์ แถบด้านบนจะจางลง (ชี้เมาส์แล้วกลับมาชัด)
        let hover_bar = ctx.pointer_hover_pos().is_some_and(|p| self.bar_rect.contains(p));
        let dim = self.typing() && !hover_bar;

        egui::Panel::top("bar")
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 28, right: 28, top: 16, bottom: 8 }))
            .show_separator_line(false)
            .show(ui, |ui| {
                if dim {
                    ui.multiply_opacity(0.25);
                }
                self.top_bar(ui);
                self.bar_rect = ui.min_rect();
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 28, right: 28, top: 8, bottom: 18 }))
            .show(ui, |ui| {
                if self.finished.is_some() {
                    self.results(ui);
                } else {
                    self.progress_line(ui);
                    ui.add_space(8.0);
                    self.text_area(ui);
                }
                ui.add_space(22.0);
                self.keyboard(ui);
            });
    }
}

impl App {
    /// แถบเลือกแบบข้อความ (สไตล์ monkeytype): ตัวที่เลือกเป็นสีอำพัน ตัวอื่นจาง
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(egui::RichText::new("ฝึกพิมพ์สัมผัส").size(17.0).color(TEXT).strong());
            divider(ui);

            for (lang, label) in [(Lang::Th, "ไทย"), (Lang::En, "english")] {
                if text_toggle(ui, label, self.lang == lang).on_hover_text("F2 สลับภาษา").clicked() {
                    self.set_lang(lang);
                }
            }
            divider(ui);

            ui.label(egui::RichText::new("ระดับ").size(14.0).color(FAINT));
            ui.add_space(2.0);
            for lvl in 1..=words::LEVELS {
                let tip = format!(
                    "{}\n{}\nCtrl+{lvl}",
                    words::level_name(self.lang, lvl),
                    words::level_detail(self.lang, lvl)
                );
                if text_toggle(ui, &lvl.to_string(), self.level == lvl).on_hover_text(tip).clicked() {
                    self.set_level(lvl);
                }
            }
            divider(ui);

            if text_toggle(ui, "รอบใหม่", false).on_hover_text("สุ่มคำชุดใหม่").clicked() {
                self.new_round();
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.update_badge(ui);
            });
        });
    }

    fn update_badge(&self, ui: &mut egui::Ui) {
        let state = self.update.lock().map(|g| g.clone()).unwrap_or(updater::UpdateState::UpToDate);
        let small = |t: String, c: Color32| egui::RichText::new(t).size(13.0).color(c);
        match state {
            updater::UpdateState::Installed { version } => {
                let btn = egui::Button::new(
                    egui::RichText::new(format!("อัปเดตเป็น v{version} แล้ว · เปิดใหม่")).color(ACCENT_INK),
                )
                .fill(ACCENT)
                .min_size(Vec2::new(0.0, 28.0));
                if ui.add(btn).on_hover_text("เวอร์ชันใหม่จะเริ่มทำงานเมื่อเปิดโปรแกรมใหม่").clicked() {
                    updater::relaunch(ui.ctx());
                }
            }
            updater::UpdateState::Downloading { version, progress } => {
                ui.label(small(format!("กำลังอัปเดต v{version} {:.0}%", progress * 100.0), MUTED));
            }
            updater::UpdateState::Available { version } => {
                ui.label(small(format!("มีเวอร์ชันใหม่ v{version}"), ACCENT));
            }
            updater::UpdateState::Failed(err) => {
                ui.label(small(format!("v{}", updater::CURRENT), FAINT)).on_hover_text(err);
            }
            updater::UpdateState::Checking | updater::UpdateState::UpToDate => {
                ui.label(small(format!("v{}", updater::CURRENT), FAINT));
            }
        }
    }

    /// บรรทัดเล็ก ๆ เหนือข้อความ: ชื่อระดับ และความคืบหน้า
    fn progress_line(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("ระดับ {} · {}", self.level, words::level_name(self.lang, self.level)))
                    .size(14.0)
                    .color(MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{} / {}", self.typed.len(), self.target.len()))
                        .size(18.0)
                        .color(if self.typing() { ACCENT } else { FAINT }),
                );
            });
        });
    }

    /// หน้าสรุปผลเมื่อพิมพ์จบรอบ: ความแม่นยำเป็นตัวหลัก
    fn results(&self, ui: &mut egui::Ui) {
        let acc = self.accuracy();
        let correct = self.typed.iter().filter(|t| t.correct).count();
        let (praise, color) = match acc {
            a if a >= 98.0 => ("ยอดเยี่ยม!", GOOD),
            a if a >= 95.0 => ("เก่งมาก!", GOOD),
            a if a >= 90.0 => ("ดีมาก", TEXT),
            a if a >= 80.0 => ("ดีแล้ว ลองให้แม่นขึ้นอีกนิด", TEXT),
            _ => ("ค่อย ๆ พิมพ์ช้า ๆ ให้แม่นก่อนนะ", ACCENT),
        };
        let secs = self.elapsed().as_secs();

        egui::Frame::new()
            .fill(PANEL)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(28, 22))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("ความแม่นยำ").size(14.0).color(MUTED));
                        ui.label(egui::RichText::new(format!("{acc:.0}%")).size(56.0).color(color).strong());
                    });
                    ui.add_space(28.0);
                    ui.vertical(|ui| {
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(praise).size(24.0).color(TEXT).strong());
                        ui.label(
                            egui::RichText::new(format!("ถูก {correct} จาก {} ตัว", self.target.len()))
                                .size(16.0)
                                .color(MUTED),
                        );
                    });
                });
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    stat(ui, &format!("{:.0}", self.wpm()), "คำ/นาที", MUTED);
                    stat(ui, &format!("{}:{:02}", secs / 60, secs % 60), "เวลา", MUTED);
                    stat(ui, &self.mistakes.to_string(), "กดผิด", MUTED);

                    let mut misses: Vec<_> = self.miss_by_char.iter().collect();
                    misses.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                    if !misses.is_empty() {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("ตัวที่ต้องฝึกเพิ่ม").color(MUTED).size(13.0));
                            ui.horizontal(|ui| {
                                for (c, n) in misses.iter().take(6) {
                                    let shown = if **c == ' ' { "วรรค".to_string() } else { show_char(**c) };
                                    ui.label(egui::RichText::new(shown).size(22.0).color(ERROR));
                                    ui.label(egui::RichText::new(format!("×{n}")).size(13.0).color(FAINT));
                                    ui.add_space(6.0);
                                }
                            });
                        });
                    }
                });
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("Enter  เล่นรอบใหม่ (คำชุดใหม่)     Esc  พิมพ์ชุดเดิมอีกครั้ง")
                        .size(14.0)
                        .color(FAINT),
                );
            });
    }

    fn text_area(&self, ui: &mut egui::Ui) {
        let font = FontId::proportional(30.0);
        let mut job = LayoutJob::default();
        job.wrap.max_width = ui.available_width();
        let cur = self.typed.len();

        for (i, &tc) in self.target.iter().enumerate() {
            let mut fmt = TextFormat { font_id: font.clone(), color: FAINT, ..Default::default() };
            let mut shown = tc;
            if let Some(t) = self.typed.get(i) {
                if t.correct {
                    fmt.color = TEXT;
                } else {
                    fmt.color = ERROR;
                    fmt.background = ERROR_BG;
                    // ช่องว่างที่พิมพ์ผิดให้เห็นเป็นกล่องแดง
                    if tc == ' ' {
                        shown = ' ';
                    }
                    let _ = t.ch;
                }
            } else if i == cur && self.finished.is_none() {
                fmt.color = ACCENT;
                fmt.underline = Stroke::new(2.5, ACCENT);
            }
            let s = if is_combining(shown) && (i == 0 || self.target[i - 1] == ' ') {
                // สระ/วรรณยุกต์ลอย ๆ ให้มีฐานจุดไข่ปลาไว้แสดง
                format!("\u{25CC}{shown}")
            } else {
                shown.to_string()
            };
            job.append(&s, 0.0, fmt);
        }

        egui::Frame::new()
            .fill(PANEL)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(24, 20))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(job);
                ui.add_space(8.0);
                let hint = if let Some(&next) = self.target.get(cur) {
                    let finger = self
                        .layout
                        .locate(next, self.lang)
                        .map(|(r, c, sh)| {
                            let f = finger_name(self.layout.rows[r][c].finger);
                            if sh { format!("{f} + Shift") } else { f.to_string() }
                        })
                        .unwrap_or_default();
                    let label = if next == ' ' { "เว้นวรรค".to_string() } else { show_char(next) };
                    egui::RichText::new(if self.started.is_none() {
                        format!("เริ่มพิมพ์ได้เลย — ตัวแรก “{label}” ใช้{finger}")
                    } else {
                        format!("ถัดไป “{label}” · {finger}")
                    })
                    .color(MUTED)
                } else {
                    egui::RichText::new("")
                };
                ui.label(hint.size(14.0));
            });
    }

    fn keyboard(&self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let units_w = 15.0;
        let gap = 6.0;
        let unit = ((avail.x - gap * 14.0) / units_w).min((avail.y - gap * 4.0 - 30.0) / 5.0).clamp(30.0, 64.0);
        let total_w = unit * units_w + gap * 14.0;
        let total_h = unit * 5.0 + gap * 4.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(avail.x, total_h + 30.0), egui::Sense::hover());
        let origin = Pos2::new(rect.center().x - total_w / 2.0, rect.top());
        let painter = ui.painter_at(rect);

        let next = if self.finished.is_none() {
            self.target.get(self.typed.len()).and_then(|&c| self.layout.locate(c, self.lang))
        } else {
            None
        };
        // ถ้าต้องกด Shift ให้ใช้ Shift ฝั่งตรงข้ามกับมือที่กดตัวอักษร
        let shift_side = next.and_then(|(r, c, sh)| {
            sh.then(|| if self.layout.rows[r][c].finger <= 3 { Special::RShift } else { Special::LShift })
        });

        for (r, row) in self.layout.rows.iter().enumerate() {
            let mut x = origin.x;
            let y = origin.y + r as f32 * (unit + gap);
            for (c, k) in row.iter().enumerate() {
                let w = k.width * unit + (k.width - 1.0) * gap;
                let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, unit));
                let is_next = next.map(|(nr, nc, _)| (nr, nc) == (r, c)).unwrap_or(false)
                    || (shift_side.is_some() && Some(k.special) == shift_side);
                let shift_down = self.shift_held && matches!(k.special, Special::LShift | Special::RShift);
                let down = self.held.contains(&(r, c)) || shift_down;
                let wrong = self.last_wrong_key == Some((r, c));
                self.draw_key(&painter, rect, k, is_next, down, wrong, unit);
                x += w + gap;
            }
        }

        // คำอธิบายสีนิ้ว
        let ly = origin.y + total_h + 16.0;
        let mut lx = origin.x;
        for (f, name) in [(0u8, "ก้อย"), (1, "นาง"), (2, "กลาง"), (3, "ชี้"), (8, "โป้ง")] {
            painter.rect_filled(Rect::from_min_size(Pos2::new(lx, ly - 2.0), Vec2::new(14.0, 4.0)), 2.0, finger_color(f));
            let g = painter.text(Pos2::new(lx + 20.0, ly), Align2::LEFT_CENTER, name, FontId::proportional(13.0), MUTED);
            lx = g.right() + 18.0;
        }
        painter.rect_filled(Rect::from_min_size(Pos2::new(lx, ly - 7.0), Vec2::new(14.0, 14.0)), 3.0, ACCENT);
        let g = painter.text(Pos2::new(lx + 20.0, ly), Align2::LEFT_CENTER, "ปุ่มถัดไป", FontId::proportional(13.0), MUTED);
        lx = g.right() + 18.0;
        painter.rect_stroke(Rect::from_min_size(Pos2::new(lx, ly - 7.0), Vec2::new(14.0, 14.0)), 3.0, Stroke::new(2.0, ERROR), StrokeKind::Inside);
        painter.text(Pos2::new(lx + 20.0, ly), Align2::LEFT_CENTER, "กดผิด", FontId::proportional(13.0), MUTED);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_key(&self, p: &egui::Painter, rect: Rect, k: &KeyDef, next: bool, down: bool, wrong: bool, unit: f32) {
        let radius = CornerRadius::same((unit * 0.12) as u8);
        let press = if down { 2.0 } else { 0.0 };
        // ฐานปุ่ม (ให้ความรู้สึกมีความลึก) แล้วหน้าปุ่มที่ยุบลงเมื่อกด
        p.rect_filled(rect.translate(Vec2::new(0.0, 3.0)), radius, KEY_EDGE);
        let face = rect.translate(Vec2::new(0.0, press));
        let fill = if next {
            ACCENT
        } else if down {
            KEY_DOWN
        } else if k.special == Special::Mod {
            KEY_MOD
        } else {
            KEY
        };
        p.rect_filled(face, radius, fill);
        if wrong {
            p.rect_stroke(face, radius, Stroke::new(2.0, ERROR), StrokeKind::Inside);
        }

        // แถบสีนิ้วด้านล่างปุ่ม
        if !next && k.finger <= 8 {
            let stripe = Rect::from_min_max(
                Pos2::new(face.left() + unit * 0.18, face.bottom() - 4.0),
                Pos2::new(face.right() - unit * 0.18, face.bottom() - 2.0),
            );
            p.rect_filled(stripe, 1.0, finger_color(k.finger).gamma_multiply(0.85));
        }
        if k.home_bump {
            let col = if next { ACCENT_INK } else { MUTED };
            p.line_segment(
                [Pos2::new(face.center().x - unit * 0.12, face.bottom() - unit * 0.2), Pos2::new(face.center().x + unit * 0.12, face.bottom() - unit * 0.2)],
                Stroke::new(2.0, col),
            );
        }

        let ink = if next { ACCENT_INK } else { TEXT };
        let sub = if next { ACCENT_INK.gamma_multiply(0.75) } else { MUTED };
        if k.special != Special::None {
            if !k.label.is_empty() {
                p.text(
                    Pos2::new(face.left() + unit * 0.16, face.bottom() - unit * 0.3),
                    Align2::LEFT_CENTER,
                    k.label,
                    FontId::proportional((unit * 0.24).max(11.0)),
                    if next { ink } else { MUTED },
                );
            }
            return;
        }

        let (n, s) = k.chars(self.lang);
        let main = if self.lang == Lang::En && n.is_ascii_lowercase() { n.to_ascii_uppercase() } else { n };
        // ตัวหลักตรงกลาง-ซ้าย, ตัว Shift มุมขวาบน
        p.text(
            Pos2::new(face.left() + unit * 0.34, face.center().y + unit * 0.05),
            Align2::CENTER_CENTER,
            show_char(main),
            FontId::proportional(unit * 0.42),
            ink,
        );
        let show_shift = !(self.lang == Lang::En && n.is_ascii_lowercase());
        if show_shift && s != '\0' {
            p.text(
                Pos2::new(face.right() - unit * 0.24, face.top() + unit * 0.26),
                Align2::CENTER_CENTER,
                show_char(s),
                FontId::proportional(unit * 0.28),
                sub,
            );
        }
    }
}

// ---------- ส่วนช่วย ----------
fn loading_screen(ui: &mut egui::Ui, message: &str, progress: Option<f32>) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.35);
            ui.label(egui::RichText::new("ฝึกพิมพ์สัมผัส").size(28.0).color(TEXT).strong());
            ui.add_space(18.0);
            ui.add(egui::Spinner::new().size(32.0).color(ACCENT));
            ui.add_space(12.0);
            ui.label(egui::RichText::new(message).size(16.0).color(MUTED));
            if let Some(p) = progress {
                ui.add_space(8.0);
                ui.add(egui::ProgressBar::new(p).desired_width(320.0).fill(ACCENT).show_percentage());
            }
            ui.add_space(18.0);
            ui.label(egui::RichText::new(format!("v{}", updater::CURRENT)).size(13.0).color(FAINT));
        });
    });
}

fn is_combining(c: char) -> bool {
    matches!(c, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

/// สระบน/ล่าง/วรรณยุกต์ ต้องมีพยัญชนะฐาน จึงวางบนจุดไข่ปลา (◌) เพื่อให้มองเห็นบนปุ่ม
fn show_char(c: char) -> String {
    if is_combining(c) {
        format!("\u{25CC}{c}")
    } else {
        c.to_string()
    }
}

fn stat(ui: &mut egui::Ui, value: &str, label: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(label).color(MUTED).size(13.0));
        ui.label(egui::RichText::new(value).color(color).size(28.0).strong());
    });
    ui.add_space(30.0);
}

/// ปุ่มแบบข้อความล้วน: เลือกอยู่ = อำพัน, ชี้เมาส์ = สว่างขึ้น, ปกติ = จาง
fn text_toggle(ui: &mut egui::Ui, label: &str, on: bool) -> egui::Response {
    let font = FontId::proportional(15.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), TEXT);
    let pad = Vec2::new(7.0, 4.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, egui::Sense::click());
    let color = if on {
        ACCENT
    } else if resp.hovered() {
        TEXT
    } else {
        FAINT
    };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn divider(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new("|").size(15.0).color(KEY_DOWN));
    ui.add_space(8.0);
}

fn style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(12.0, 5.0);
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(15.0));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(15.0));
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = BG;
        v.selection.bg_fill = ACCENT.gamma_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.widgets.inactive.weak_bg_fill = KEY;
        v.widgets.inactive.bg_fill = KEY;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        v.widgets.hovered.weak_bg_fill = KEY_DOWN;
        v.widgets.hovered.bg_fill = KEY_DOWN;
        v.widgets.hovered.bg_stroke = Stroke::NONE;
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        v.widgets.hovered.expansion = 0.0;
        v.widgets.active.weak_bg_fill = KEY_DOWN;
        v.widgets.active.bg_fill = KEY_DOWN;
        v.widgets.active.bg_stroke = Stroke::NONE;
        v.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
        v.widgets.active.expansion = 0.0;
        // สถานะ "เปิดอยู่" ของ dropdown (ค่าเริ่มต้นของ egui เป็นพื้นสว่าง ทำให้ปุ่มขาวโพลน)
        v.widgets.open.weak_bg_fill = KEY_DOWN;
        v.widgets.open.bg_fill = KEY_DOWN;
        v.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT.gamma_multiply(0.6));
        v.widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
        v.widgets.open.expansion = 0.0;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, KEY);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(6);
        }
        // กรอบรายการที่เด้งลงมา: เส้นขอบบาง สีเดียวกับปุ่ม แทนเส้นขาวหนา
        v.window_stroke = Stroke::new(1.0, KEY_DOWN);
        v.menu_corner_radius = CornerRadius::same(8);
        v.popup_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 16, spread: 0, color: Color32::from_black_alpha(110) };
    });
}

/// โหลดฟอนต์ไทยจากระบบ (Windows มี Leelawadee UI / Tahoma อยู่แล้ว ไม่ต้องฝังในไฟล์ .exe)
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:\\Windows\\Fonts\\LeelawUI.ttf",
        "C:\\Windows\\Fonts\\leelawad.ttf",
        "C:\\Windows\\Fonts\\tahoma.ttf",
        "/System/Library/Fonts/Supplemental/Ayuthaya.ttf",
        "/usr/share/fonts/truetype/tlwg/Loma.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf",
    ];
    let mut fonts = FontDefinitions::default();
    if let Some(bytes) = candidates.iter().find_map(|p| std::fs::read(p).ok()) {
        fonts.font_data.insert("thai".into(), Arc::new(FontData::from_owned(bytes)));
        for fam in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.entry(fam).or_default().insert(0, "thai".into());
        }
    }
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ฝึกพิมพ์สัมผัส")
            .with_inner_size([1100.0, 700.0])
            .with_min_inner_size([820.0, 560.0])
            .with_icon(Arc::new(egui::IconData {
                rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
                width: 64,
                height: 64,
            })),
        multisampling: 0,
        ..Default::default()
    };
    eframe::run_native("ฝึกพิมพ์สัมผัส", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
