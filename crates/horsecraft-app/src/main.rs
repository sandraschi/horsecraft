//! HorseCraft window. `--smoke` checks the demo and exits.

#![forbid(unsafe_code)]

mod chat;
mod shell;

use craft_ai_ui::LlmSettingsPanel;
use horsecraft_core::{breed, demo, dispatch, reminders, Command};
use shell::Lang;
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HelpWin {
    Palette,
    Keys,
    Docs,
    Licenses,
    About,
}

struct Snap {
    breed_id: String,
    weight: u32,
    diary: Vec<String>,
}

struct HorseApp {
    lang: Lang,
    dark: bool,
    show_side: bool,
    show_chat: bool,
    show_llm_settings: bool,
    show_welcome: bool,
    photo_breed: String,
    help: Option<HelpWin>,
    palette_filter: String,
    status: String,
    last_json: String,
    horse: String,
    breed_id: String,
    weight: u32,
    hay_g: u32,
    diary: Vec<String>,
    diary_draft: String,
    deworm: String,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    llm_settings: LlmSettingsPanel,
    chat_input: String,
    chat_log: Vec<String>,
    photo: Option<egui::TextureHandle>,
    photo_failed: bool,
    zoom: f32,
    native_zoom: f32,
}

impl HorseApp {
    fn new() -> Self {
        let mut app = Self {
            lang: Lang::En,
            dark: true,
            show_side: true,
            show_chat: false,
            show_llm_settings: false,
            show_welcome: !shell::welcome_seen("horsecraft"),
            photo_breed: String::new(),
            help: None,
            palette_filter: String::new(),
            status: String::new(),
            last_json: String::new(),
            horse: String::new(),
            breed_id: "lipizzan".to_string(),
            weight: 520,
            hay_g: 0,
            diary: Vec::new(),
            diary_draft: String::new(),
            deworm: String::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            llm_settings: LlmSettingsPanel::new("horsecraft"),
            chat_input: String::new(),
            chat_log: Vec::new(),
            photo: None,
            photo_failed: false,
            zoom: 0.0,
            native_zoom: 0.0,
        };
        app.load_demo();
        app.undo.clear();
        app.redo.clear();
        app
    }

    fn tr<'a>(&self, en: &'a str, de: &'a str) -> &'a str {
        self.lang.pick(en, de)
    }

    fn remember(&mut self, value: &serde_json::Value) {
        self.last_json = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
    }

    fn snap(&self) -> Snap {
        Snap {
            breed_id: self.breed_id.clone(),
            weight: self.weight,
            diary: self.diary.clone(),
        }
    }

    fn restore(&mut self, snap: Snap) {
        self.breed_id = snap.breed_id;
        self.weight = snap.weight;
        self.diary = snap.diary;
        self.recompute_hay();
    }

    fn push_undo(&mut self) {
        self.undo.push(self.snap());
        self.redo.clear();
    }

    fn load_demo(&mut self) {
        match dispatch(&Command::Demo) {
            Ok(value) => self.remember(&value),
            Err(err) => self.status = err.to_string(),
        }
        if let Ok(stable) = demo() {
            self.horse = stable.horse;
            self.breed_id = stable.breed.id.to_string();
            self.weight = stable.weight_kg;
            self.hay_g = stable.hay.hay_g_per_day;
            self.deworm = stable.deworm.to_string();
            self.diary = stable
                .diary
                .into_iter()
                .map(|entry| format!("{}  {}", entry.day, entry.note))
                .collect();
            self.status = format!("{}  {} g hay / day", self.horse, self.hay_g);
        }
    }

    fn recompute_hay(&mut self) {
        match dispatch(&Command::Hay {
            weight_kg: self.weight,
        }) {
            Ok(value) => {
                self.remember(&value);
                if let Some(grams) = value
                    .get("hay_g_per_day")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok())
                {
                    self.hay_g = grams;
                }
                self.status = format!("{} g hay / day at {} kg", self.hay_g, self.weight);
            }
            Err(err) => self.status = err.to_string(),
        }
    }

    fn select_breed(&mut self, id: &str) {
        self.push_undo();
        match dispatch(&Command::Breed { id: id.to_string() }) {
            Ok(value) => {
                self.remember(&value);
                self.breed_id = id.to_string();
                let name = value
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(id);
                self.status = name.to_string();
            }
            Err(err) => self.status = err.to_string(),
        }
    }

    fn add_diary(&mut self) {
        let note = self.diary_draft.trim().to_string();
        if note.is_empty() {
            self.status = self
                .tr(
                    "Write a diary line first.",
                    "Zuerst eine Tagebuchzeile schreiben.",
                )
                .to_string();
            return;
        }
        self.push_undo();
        self.diary.push(format!("2026-11-16  {note}"));
        self.diary_draft.clear();
        self.status = self
            .tr("Diary line added.", "Tagebuchzeile hinzugefuegt.")
            .to_string();
    }

    fn show_reminders(&mut self) {
        match dispatch(&Command::Demo) {
            Ok(value) => self.remember(&value),
            Err(err) => {
                self.status = err.to_string();
                return;
            }
        }
        self.status = reminders()
            .iter()
            .map(|item| format!("{}: {} days. {}", item.id, item.every_days, item.note))
            .collect::<Vec<_>>()
            .join("  ");
    }

    fn save_board(&mut self) {
        match shell::save_text("horsecraft", &self.last_json) {
            Ok(path) => self.status = path,
            Err(err) => self.status = err,
        }
    }

    fn open_board(&mut self) {
        match shell::load_text("horsecraft") {
            Ok(body) => {
                self.last_json = body.clone();
                self.status = body.chars().take(180).collect();
            }
            Err(err) => self.status = err,
        }
    }

    fn undo(&mut self) {
        let Some(snap) = self.undo.pop() else {
            self.status = self
                .tr("Nothing to undo.", "Nichts zum Rueckgaengigmachen.")
                .to_string();
            return;
        };
        self.redo.push(self.snap());
        self.restore(snap);
    }

    fn redo(&mut self) {
        let Some(snap) = self.redo.pop() else {
            self.status = self
                .tr("Nothing to redo.", "Nichts zum Wiederholen.")
                .to_string();
            return;
        };
        self.undo.push(self.snap());
        self.restore(snap);
    }

    fn send_chat(&mut self) {
        let prompt = self.chat_input.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        self.chat_log.push(format!("> {prompt}"));
        self.chat_input.clear();
        match chat::ask(&prompt) {
            Ok(answer) => self.chat_log.push(answer),
            Err(err) => self.chat_log.push(err),
        }
    }

    fn act(&mut self, id: &str) {
        match id {
            "new" => self.load_demo(),
            "open" => self.open_board(),
            "save" => self.save_board(),
            "undo" => self.undo(),
            "redo" => self.redo(),
            "dark" => self.dark = true,
            "light" => self.dark = false,
            "en" => self.lang = Lang::En,
            "de" => self.lang = Lang::De,
            "zoom-in" => self.zoom = (self.zoom + 0.1).min(2.4),
            "zoom-out" => self.zoom = (self.zoom - 0.1).max(0.8),
            "zoom-reset" => self.zoom = self.native_zoom,
            "hay" => self.recompute_hay(),
            "diary" => self.add_diary(),
            "reminders" => self.show_reminders(),
            "breeds" => match dispatch(&Command::Breeds) {
                Ok(value) => {
                    self.remember(&value);
                    let count = value.as_array().map(Vec::len).unwrap_or(0);
                    self.status = format!("{count} breeds");
                }
                Err(err) => self.status = err.to_string(),
            },
            "side" => self.show_side = !self.show_side,
            "chat" => self.show_chat = !self.show_chat,
            "llm_settings" => self.show_llm_settings = !self.show_llm_settings,
            "palette" => self.help = Some(HelpWin::Palette),
            "keys" => self.help = Some(HelpWin::Keys),
            "docs" => self.help = Some(HelpWin::Docs),
            "licenses" => self.help = Some(HelpWin::Licenses),
            "about" => self.help = Some(HelpWin::About),
            _ => self.status = id.to_string(),
        }
    }

    fn prepare(&mut self, ctx: &egui::Context) {
        if self.native_zoom == 0.0 {
            self.native_zoom = ctx.pixels_per_point();
            self.zoom = self.native_zoom;
        }
        ctx.set_pixels_per_point(self.zoom);
        shell::apply_theme(ctx, self.dark);
        if self.photo_breed != self.breed_id {
            self.photo = None;
            self.photo_failed = false;
            self.photo_breed = self.breed_id.clone();
        }
        if self.photo.is_none() && !self.photo_failed {
            match load_breed_image(&self.breed_id) {
                Some(image) => {
                    let key = format!("breed-{}", self.breed_id);
                    self.photo = Some(ctx.load_texture(key, image, egui::TextureOptions::LINEAR));
                }
                None => self.photo_failed = true,
            }
        }
        let (chat, palette, save) = ctx.input(|input| {
            let ctrl = input.modifiers.command;
            (
                ctrl && input.key_pressed(egui::Key::J),
                ctrl && input.key_pressed(egui::Key::K),
                ctrl && input.key_pressed(egui::Key::S),
            )
        });
        if chat {
            self.show_chat = !self.show_chat;
        }
        if palette {
            self.help = Some(HelpWin::Palette);
        }
        if save {
            self.save_board();
        }
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(self.tr("File", "Datei"), |ui| {
                if ui.button(self.tr("New", "Neu")).clicked() {
                    self.act("new");
                    ui.close();
                }
                if ui.button(self.tr("Open", "Oeffnen")).clicked() {
                    self.act("open");
                    ui.close();
                }
                if ui.button(self.tr("Save", "Speichern")).clicked() {
                    self.act("save");
                    ui.close();
                }
                if ui.button(self.tr("Exit", "Beenden")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(self.tr("Edit", "Bearbeiten"), |ui| {
                if ui.button(self.tr("Undo", "Rueckgaengig")).clicked() {
                    self.act("undo");
                    ui.close();
                }
                if ui.button(self.tr("Redo", "Wiederholen")).clicked() {
                    self.act("redo");
                    ui.close();
                }
            });
            ui.menu_button(self.tr("View", "Ansicht"), |ui| {
                if ui.button("Dark").clicked() {
                    self.act("dark");
                    ui.close();
                }
                if ui.button("Light").clicked() {
                    self.act("light");
                    ui.close();
                }
                if ui.button("English").clicked() {
                    self.act("en");
                    ui.close();
                }
                if ui.button("Deutsch").clicked() {
                    self.act("de");
                    ui.close();
                }
                if ui.button(self.tr("Zoom in", "Groesser")).clicked() {
                    self.act("zoom-in");
                    ui.close();
                }
                if ui.button(self.tr("Zoom out", "Kleiner")).clicked() {
                    self.act("zoom-out");
                    ui.close();
                }
                if ui.button("100%").clicked() {
                    self.act("zoom-reset");
                    ui.close();
                }
            });
            ui.menu_button(self.tr("Insert", "Einfuegen"), |ui| {
                if ui.button(self.tr("Diary line", "Tagebuchzeile")).clicked() {
                    self.act("diary");
                    ui.close();
                }
            });
            ui.menu_button(self.tr("Modify", "Aendern"), |ui| {
                if ui
                    .button(self.tr("Apply weight", "Gewicht anwenden"))
                    .clicked()
                {
                    self.act("hay");
                    ui.close();
                }
            });
            ui.menu_button(self.tr("Commands", "Befehle"), |ui| {
                if ui.button(self.tr("Hay", "Heu")).clicked() {
                    self.act("hay");
                    ui.close();
                }
                if ui.button(self.tr("Reminders", "Erinnerungen")).clicked() {
                    self.act("reminders");
                    ui.close();
                }
                if ui.button(self.tr("Breed list", "Rassenliste")).clicked() {
                    self.act("breeds");
                    ui.close();
                }
            });
            ui.menu_button(self.tr("Window", "Fenster"), |ui| {
                if ui.button(self.tr("Sidebar", "Seitenleiste")).clicked() {
                    self.act("side");
                    ui.close();
                }
                if ui.button("Chat").clicked() {
                    self.act("chat");
                    ui.close();
                }
                if ui.button(self.tr("LLM Settings", "LLM-Einstellungen")).clicked() {
                    self.act("llm_settings");
                    ui.close();
                }
            });
            ui.menu_button(self.tr("Help", "Hilfe"), |ui| {
                if ui.button("Command Palette").clicked() {
                    self.act("palette");
                    ui.close();
                }
                if ui.button("Keyboard Shortcuts").clicked() {
                    self.act("keys");
                    ui.close();
                }
                if ui
                    .button(self.tr("Project Files & Docs", "Projektdateien"))
                    .clicked()
                {
                    self.act("docs");
                    ui.close();
                }
                if ui.button("Licenses").clicked() {
                    self.act("licenses");
                    ui.close();
                }
                if ui.button(self.tr("Welcome", "Willkommen")).clicked() {
                    self.show_welcome = true;
                    ui.close();
                }
                if ui.button("About").clicked() {
                    self.act("about");
                    ui.close();
                }
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        if let Some(tex) = &self.photo {
            shell::show_photo(ui, tex, 210.0);
        }
        ui.label(self.tr("Breeds", "Rassen"));
        let ids = [
            "lipizzan",
            "haflinger",
            "noriker",
            "shagya",
            "friesian",
            "icelandic",
            "quarter",
            "exmoor",
        ];
        for id in ids {
            let label = breed(id)
                .map(|item| item.name.to_string())
                .unwrap_or_else(|_| id.to_string());
            let selected = self.breed_id == id;
            if ui.selectable_label(selected, label).clicked() {
                self.select_breed(id);
            }
        }
        ui.separator();
        ui.label(self.tr("Weight kg", "Gewicht kg"));
        let response = ui.add(egui::DragValue::new(&mut self.weight).range(1..=1500));
        if response.drag_started() {
            self.push_undo();
        }
        if response.changed() {
            self.recompute_hay();
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Dark").clicked() {
                self.dark = true;
            }
            if ui.button("Light").clicked() {
                self.dark = false;
            }
        });
        ui.horizontal(|ui| {
            if ui.button("English").clicked() {
                self.lang = Lang::En;
            }
            if ui.button("Deutsch").clicked() {
                self.lang = Lang::De;
            }
        });
    }

    fn center(&mut self, ui: &mut egui::Ui) {
        let info = breed(&self.breed_id).ok();
        ui.heading(if self.horse.is_empty() {
            "HorseCraft".to_string()
        } else {
            self.horse.clone()
        });
        if let Some(info) = info {
            ui.label(format!("{}  {}", info.name, info.origin));
            ui.label(format!(
                "{}  {}  {}",
                info.hands, info.temperament, info.note
            ));
        }
        ui.label(format!(
            "{} kg  ->  {} g {}",
            self.weight,
            self.hay_g,
            self.tr("hay per day", "Heu pro Tag")
        ));
        ui.label(self.tr(
            "17 g per kg. Maintenance demo, not a feeding plan.",
            "17 g pro kg. Erhaltungsdemo, kein Futterplan.",
        ));
        ui.separator();
        ui.label(self.tr("Diary", "Tagebuch"));
        for line in &self.diary {
            ui.label(line);
        }
        ui.text_edit_singleline(&mut self.diary_draft);
        if ui
            .button(self.tr("Add diary line", "Tagebuchzeile"))
            .clicked()
        {
            self.add_diary();
        }
        ui.separator();
        ui.label(&self.deworm);
        for item in reminders() {
            ui.label(format!(
                "{}: {} days. {}",
                item.id, item.every_days, item.note
            ));
        }
    }

    fn chat_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Chat");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button(self.tr("LLM Settings...", "LLM-Einstellungen..."))
                    .clicked()
                {
                    self.show_llm_settings = true;
                }
            });
        });
        ui.horizontal(|ui| {
            ui.label(self.tr("Active LLM:", "Aktives LLM:"));
            ui.monospace(chat::active_summary());
        });
        ui.add_space(4.0);
        ui.label(self.tr("Message", "Nachricht"));
        ui.text_edit_multiline(&mut self.chat_input);
        if ui.button(self.tr("Send", "Senden")).clicked() {
            self.send_chat();
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for line in &self.chat_log {
                ui.add(egui::Label::new(line).wrap_mode(egui::TextWrapMode::Wrap));
            }
        });
    }

    fn help_windows(&mut self, ctx: &egui::Context) {
        let which = self.help;
        let Some(which) = which else {
            return;
        };
        let title = match which {
            HelpWin::Palette => "Command Palette",
            HelpWin::Keys => "Keyboard Shortcuts",
            HelpWin::Docs => "Project Files & Docs",
            HelpWin::Licenses => "Licenses",
            HelpWin::About => "About",
        };
        egui::Window::new(title).show(ctx, |ui| {
            match which {
                HelpWin::Palette => self.palette(ui),
                HelpWin::Keys => {
                    ui.label("Ctrl+K  Command Palette");
                    ui.label("Ctrl+J  Chat");
                    ui.label("Ctrl+S  Save");
                }
                HelpWin::Docs => {
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(include_str!("../../../HELP.md"))
                                    .wrap_mode(egui::TextWrapMode::Wrap),
                            );
                        });
                }
                HelpWin::Licenses => {
                    ui.label("HorseCraft is MIT OR Apache-2.0.");
                    ui.label("egui and eframe keep their own notices.");
                    ui.label("The Lipizzan portrait is original art for this app.");
                }
                HelpWin::About => {
                    ui.label("HorseCraft 0.1.0");
                    ui.label(self.tr(
                        "Eight breeds, hay at 17 g/kg, diary, farrier and dentist reminders.",
                        "Acht Rassen, Heu bei 17 g/kg, Tagebuch, Hufschmied und Zahnarzt.",
                    ));
                    ui.label(self.tr(
                        "Deworming uses a fecal test, not a calendar.",
                        "Entwurmung folgt einer Kotprobe, keinem Kalender.",
                    ));
                }
            }
            if ui.button(self.tr("Close", "Schliessen")).clicked() {
                self.help = None;
            }
        });
    }

    fn palette(&mut self, ui: &mut egui::Ui) {
        ui.text_edit_singleline(&mut self.palette_filter);
        let actions = [
            ("new", "New", "Neu"),
            ("save", "Save", "Speichern"),
            ("hay", "Hay", "Heu"),
            ("diary", "Diary line", "Tagebuchzeile"),
            ("reminders", "Reminders", "Erinnerungen"),
            ("chat", "Chat", "Chat"),
            ("llm_settings", "LLM Settings", "LLM-Einstellungen"),
            ("dark", "Dark", "Dunkel"),
            ("light", "Light", "Hell"),
        ];
        let filter = self.palette_filter.to_lowercase();
        for (id, en, de) in actions {
            let label = self.tr(en, de);
            if !filter.is_empty()
                && !label.to_lowercase().contains(&filter)
                && !en.to_lowercase().contains(&filter)
            {
                continue;
            }
            if ui.button(label).clicked() {
                self.act(id);
                self.help = None;
            }
        }
    }
}

impl eframe::App for HorseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.prepare(ui.ctx());
        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.label(&self.status);
        });
        if self.show_side {
            egui::Panel::left("side")
                .default_size(240.0)
                .min_size(200.0)
                .max_size(320.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.sidebar(ui));
                });
        }
        if self.show_chat {
            egui::Panel::right("chat")
                .default_size(360.0)
                .min_size(280.0)
                .max_size(480.0)
                .show(ui, |ui| self.chat_panel(ui));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.center(ui));
        });
        self.help_windows(ui.ctx());
        if self.show_llm_settings {
            let mut open = self.show_llm_settings;
            egui::Window::new(self.tr("LLM Settings", "LLM-Einstellungen"))
                .open(&mut open)
                .default_width(520.0)
                .default_height(560.0)
                .resizable(true)
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        self.llm_settings.show(ui);
                    });
                });
            self.show_llm_settings = open;
        }
        let welcome_title = self.tr("Welcome", "Willkommen").to_string();
        let welcome_body = self
            .tr(
                "Hi. This is HorseCraft, a stable notebook for eight horses. Hay is 17 g per kg of body weight: a maintenance demo, not a feeding plan. Mira, a 520 kg Lipizzan, is open, at 8840 g of hay a day. Pick a breed in the sidebar, or change the weight. Farrier is 42 days, dentist is 365, and deworming follows a fecal test.",
                "Hi. Das ist HorseCraft, ein Stallbuch fuer acht Pferde. Heu ist 17 g pro kg Koerpergewicht: eine Erhaltungsdemo, kein Futterplan. Mira, eine Lipizzanerstute mit 520 kg, ist geoeffnet, mit 8840 g Heu am Tag. Waehle eine Rasse in der Seitenleiste, oder aendere das Gewicht. Hufschmied alle 42 Tage, Zahnarzt alle 365, Entwurmung nach Kotprobe.",
            )
            .to_string();
        let welcome_start = self.tr("Start", "Los").to_string();
        shell::show_welcome(
            ui.ctx(),
            &mut self.show_welcome,
            "horsecraft",
            &welcome_title,
            &welcome_body,
            &welcome_start,
        );
    }
}

fn load_breed_image(id: &str) -> Option<egui::ColorImage> {
    let file = format!("{id}.jpg");
    let mut paths = vec![
        std::path::PathBuf::from("assets/breeds").join(&file),
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/breeds")
            .join(&file),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            paths.push(dir.join("assets/breeds").join(&file));
        }
    }
    for path in paths {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Some(image) = shell::decode_png(&bytes) {
                return Some(image);
            }
        }
    }
    None
}

fn main() -> ExitCode {
    if std::env::args().any(|arg| arg == "--smoke") {
        return match demo() {
            Ok(stable) if stable.horse == "Mira" && stable.hay.hay_g_per_day == 8840 => {
                println!("smoke: ok (horsecraft)");
                ExitCode::SUCCESS
            }
            Ok(_) => {
                eprintln!("smoke: demo horse did not match");
                ExitCode::from(1)
            }
            Err(err) => {
                eprintln!("smoke: {err}");
                ExitCode::from(1)
            }
        };
    }
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 740.0])
            .with_title("HorseCraft"),
        ..Default::default()
    };
    match eframe::run_native(
        "HorseCraft",
        native_options,
        Box::new(|_cc| Ok(Box::new(HorseApp::new()))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("horsecraft-app: {err}");
            ExitCode::from(1)
        }
    }
}
