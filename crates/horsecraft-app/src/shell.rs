//! Theme, language, board files, and image decode shared by the window.

pub enum Lang {
    En,
    De,
}

impl Lang {
    pub fn pick<'a>(&self, en: &'a str, de: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::De => de,
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let theme = egui::Theme::from_dark_mode(dark);
    ctx.set_theme(theme);
    ctx.style_mut_of(theme, |style| {
        let text = if dark {
            egui::Color32::from_rgb(244, 236, 220)
        } else {
            egui::Color32::from_rgb(18, 22, 26)
        };
        let panel = if dark {
            egui::Color32::from_rgb(32, 36, 34)
        } else {
            egui::Color32::from_rgb(246, 242, 234)
        };
        style.visuals.override_text_color = Some(text);
        style.visuals.panel_fill = panel;
        style.visuals.window_fill = panel;
        style.visuals.extreme_bg_color = if dark {
            egui::Color32::from_rgb(18, 20, 18)
        } else {
            egui::Color32::from_rgb(255, 252, 246)
        };
        style.visuals.widgets.noninteractive.fg_stroke.color = text;
        style.visuals.widgets.inactive.fg_stroke.color = text;
        style.visuals.widgets.hovered.fg_stroke.color = text;
        style.visuals.widgets.active.fg_stroke.color = text;
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(15.0));
    });
}

pub fn board_path(name: &str) -> std::path::PathBuf {
    let mut path = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    path.push("craft-boards");
    let _ = std::fs::create_dir_all(&path);
    path.push(format!("{name}.json"));
    path
}

pub fn save_text(name: &str, body: &str) -> Result<String, String> {
    let path = board_path(name);
    std::fs::write(&path, body).map_err(|err| err.to_string())?;
    Ok(path.display().to_string())
}

pub fn load_text(name: &str) -> Result<String, String> {
    let path = board_path(name);
    std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))
}

fn welcome_path(name: &str) -> std::path::PathBuf {
    let mut path = board_path(name);
    path.set_file_name(format!("{name}-welcome.txt"));
    path
}

pub fn welcome_seen(name: &str) -> bool {
    welcome_path(name).is_file()
}

pub fn mark_welcome_seen(name: &str) {
    let path = welcome_path(name);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, "seen\n");
}

pub fn show_welcome(
    ctx: &egui::Context,
    open: &mut bool,
    app_name: &str,
    title: &str,
    body: &str,
    start_label: &str,
) {
    if !*open {
        return;
    }
    let mut visible = true;
    let mut dismiss = false;
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .default_size(egui::vec2(480.0, 300.0))
        .open(&mut visible)
        .show(ctx, |ui| {
            ui.add(egui::Label::new(body).wrap_mode(egui::TextWrapMode::Wrap));
            ui.add_space(8.0);
            if ui.button(start_label).clicked() {
                dismiss = true;
            }
        });
    if dismiss || !visible {
        mark_welcome_seen(app_name);
        *open = false;
    }
}

pub fn decode_png(bytes: &[u8]) -> Option<egui::ColorImage> {
    let image = image::load_from_memory(bytes).ok()?;
    let rgba = image.to_rgba8();
    let width = usize::try_from(rgba.width()).ok()?;
    let height = usize::try_from(rgba.height()).ok()?;
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [width, height],
        rgba.as_raw(),
    ))
}

pub fn show_photo(ui: &mut egui::Ui, tex: &egui::TextureHandle, max_width: f32) {
    ui.add(egui::Image::new(tex).max_width(max_width));
}
