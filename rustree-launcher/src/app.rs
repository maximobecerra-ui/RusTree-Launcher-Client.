use eframe::egui::{self, Color32, RichText};
use rustree_shared::{validate_username, GameVersion, LauncherPaths, VersionCatalog};

pub struct RusTreeApp {
    logo: Option<egui::TextureHandle>, paths: LauncherPaths, catalog: VersionCatalog,
    selected_version: String, username: String, account: String, loader: String,
    status: String, status_is_error: bool,
}

impl RusTreeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let logo = image::load_from_memory(include_bytes!("../../assets/rustree-logo-transparent.png")).ok().map(|img| {
            let rgba = img.to_rgba8(); let size = [rgba.width() as usize, rgba.height() as usize];
            cc.egui_ctx.load_texture("rustree-logo", egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), egui::TextureOptions::LINEAR)
        });
        let paths = LauncherPaths::discover();
        let (catalog, status, status_is_error) = match super::versions::load_catalog(&paths) {
            Ok(c) => (c, "Catálogo de Minecraft Java listo.".to_owned(), false),
            Err(e) => (VersionCatalog::builtins(), format!("Usando catálogo incluido: {e}"), true),
        };
        let selected_version = catalog.versions().first().map(|p| p.version.id().to_owned()).unwrap_or_else(|| "1.20.1".to_owned());
        Self { logo, paths, catalog, selected_version, username: String::new(), account: "microsoft".into(), loader: "vanilla".into(), status, status_is_error }
    }

    fn play(&mut self) {
        if self.account == "offline" {
            if let Err(e) = validate_username(&self.username) { self.status = e.to_owned(); self.status_is_error = true; return; }
        }
        let Some(profile) = self.catalog.find(&self.selected_version) else { self.status = "Selecciona una versión.".into(); self.status_is_error = true; return; };
        let version = profile.version.clone();
        match super::runner::launch_client(&version, &self.username, &self.account, &self.loader) {
            Ok(_) => { self.status = format!("Preparando Minecraft Java {version}…"); self.status_is_error = false; }
            Err(e) => { self.status = format!("No se pudo iniciar el gestor de Minecraft: {e}"); self.status_is_error = true; }
        }
    }
}

impl eframe::App for RusTreeApp {
    fn ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let green = Color32::from_rgb(159, 226, 101); let orange = Color32::from_rgb(241, 122, 62); let yellow = Color32::from_rgb(240, 204, 83);
        let options: Vec<_> = self.catalog.versions().iter().map(|p| (p.version.id().to_owned(), format!("{} · {}", p.version, p.profile_name))).collect();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                if let Some(logo) = &self.logo { ui.image((logo.id(), egui::vec2(48.0, 48.0))); }
                ui.vertical(|ui| { ui.heading(RichText::new("RusTree").size(27.0).strong()); ui.label(RichText::new("LAUNCHER PARA MINECRAFT JAVA").size(9.0).color(yellow)); });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new("RUST · JAVA EDITION").size(10.0).color(orange)); });
            });
            ui.add_space(28.0);
            ui.label(RichText::new("MINECRAFT JAVA EDITION").size(10.0).color(green).strong());
            ui.heading(RichText::new("Tu Minecraft, desde RusTree.").size(29.0).strong());
            ui.label(RichText::new("Rust gestiona la descarga y el inicio. El juego es el cliente oficial de Minecraft Java.").color(Color32::from_gray(175)));
            ui.add_space(22.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new("PERFIL DE JUEGO").size(10.0).color(yellow).strong()); ui.add_space(9.0);
                ui.label("Versión de Minecraft");
                egui::ComboBox::from_id_salt("game-version").selected_text(&self.selected_version).width(ui.available_width()).show_ui(ui, |ui| { for (id,label) in &options { ui.selectable_value(&mut self.selected_version,id.clone(),label); } });
                ui.add_space(10.0); ui.label("Nombre (se usa para perfil offline)");
                ui.add(egui::TextEdit::singleline(&mut self.username).hint_text("Ejemplo_123").desired_width(ui.available_width()).char_limit(16));
                ui.add_space(10.0); ui.label("Cuenta");
                egui::ComboBox::from_id_salt("account").selected_text(if self.account == "microsoft" { "Microsoft · autenticación oficial" } else { "Offline · perfil local" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.account,"microsoft".into(),"Microsoft · autenticación oficial"); ui.selectable_value(&mut self.account,"offline".into(),"Offline · perfil local");
                });
                if self.account == "microsoft" { ui.label(RichText::new("El inicio oficial requiere configurar el ID OAuth de la aplicación.").size(10.0).color(Color32::from_gray(155))); }
                ui.add_space(10.0); ui.label("Mod loader");
                egui::ComboBox::from_id_salt("loader").selected_text(&self.loader).show_ui(ui, |ui| { for name in ["vanilla","fabric","forge","neoforge","quilt"] { ui.selectable_value(&mut self.loader,name.to_owned(),name); } });
                ui.add_space(18.0);
                if ui.add_sized([ui.available_width(),44.0],egui::Button::new(RichText::new("▶   Jugar Minecraft").size(15.0).strong()).fill(green).stroke(egui::Stroke::new(1.0,green))).clicked() { self.play(); }
            });
            ui.add_space(12.0); let color = if self.status_is_error { orange } else { Color32::from_gray(165) }; ui.label(RichText::new(&self.status).size(11.0).color(color));
            ui.add_space(5.0); ui.label(RichText::new(format!("Catálogo local: {}",self.paths.versions_file.display())).size(9.0).color(Color32::from_gray(125)));
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT),|ui| { ui.label(RichText::new("RusTree · Launcher Rust para Minecraft Java").size(10.0).color(Color32::from_gray(120))); });
        });
    }
}
