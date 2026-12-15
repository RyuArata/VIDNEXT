use crate::config::{AppConfig, WatchProgress};
use crate::cropper;
use crate::mpv_player::MpvPlayer;
use crate::scanner::{format_file_size, scan_library, VideoFolder, VideoItem};
use crate::thumbnails;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActivePage {
    Home,
    Folder,
    Settings,
    Player,
}

pub struct AppState {
    pub config: AppConfig,
    pub folders: Vec<VideoFolder>,
    pub active_folder_idx: Option<usize>,
    pub active_video_idx: Option<usize>,
    pub active_page: ActivePage,
    pub previous_page: ActivePage,
    pub search_query: String,
    pub is_fullscreen: bool,
    pub was_maximized_before_fs: bool,
    pub seeking_lock: bool,
    pub pending_seek: Option<f64>,
    pub pending_resume: Option<(usize, usize, f64)>,
    pub tick_counter: u32,
    pub controls_idle_ticks: u32,
    pub playback_speed: f64,
    pub eof_handled: bool,
    pub last_win_width: i32,
    pub active_thumbs: Vec<glib::WeakRef<gtk4::Overlay>>,
}

impl AppState {
    fn new() -> Self {
        let config = AppConfig::load();
        let folders = scan_library(&config.library_folders);
        Self {
            config,
            folders,
            active_folder_idx: None,
            active_video_idx: None,
            active_page: ActivePage::Home,
            previous_page: ActivePage::Home,
            search_query: String::new(),
            is_fullscreen: false,
            was_maximized_before_fs: false,
            seeking_lock: false,
            pending_seek: None,
            pending_resume: None,
            tick_counter: 0,
            controls_idle_ticks: 0,
            playback_speed: 1.0,
            eof_handled: false,
            last_win_width: 0,
            active_thumbs: Vec::new(),
        }
    }

    fn rescan(&mut self) {
        self.folders = scan_library(&self.config.library_folders);
        if let Some(idx) = self.active_folder_idx {
            if idx >= self.folders.len() {
                self.active_folder_idx = None;
                self.active_page = ActivePage::Home;
            }
        }
    }
}

struct UiRefs {
    window: gtk4::ApplicationWindow,
    header_revealer: gtk4::Revealer,
    content_stack: gtk4::Stack,
    drawer_layer: gtk4::Overlay,
    drawer_revealer: gtk4::Revealer,
    drawer_backdrop: gtk4::Box,
    nav_home_btn: gtk4::Button,
    nav_settings_btn: gtk4::Button,
    search_entry: gtk4::Entry,
    home_flow: gtk4::FlowBox,
    home_subtitle: gtk4::Label,
    home_empty_box: gtk4::Box,
    home_scroll: gtk4::ScrolledWindow,
    folder_flow: gtk4::FlowBox,
    folder_title_label: gtk4::Label,
    folder_subtitle_label: gtk4::Label,
    reset_thumb_btn: gtk4::Button,
    settings_folders_box: gtk4::Box,
    settings_status_label: gtk4::Label,
    player: Rc<MpvPlayer>,
    watch_root: gtk4::Box,
    sidebar_revealer: gtk4::Revealer,
    info_revealer: gtk4::Revealer,
    player_aspect: gtk4::AspectFrame,
    player_overlay: gtk4::Overlay,
    player_title_label: gtk4::Label,
    player_meta_label: gtk4::Label,
    playlist_box: gtk4::Box,
    controls_revealer: gtk4::Revealer,
    play_pause_btn: gtk4::Button,
    seek_scale: gtk4::Scale,
    time_label: gtk4::Label,
    speed_btn: gtk4::Button,
    sub_btn: gtk4::Button,
    audio_btn: gtk4::Button,
    mute_btn: gtk4::Button,
    volume_scale: gtk4::Scale,
    fullscreen_btn: gtk4::Button,
    resume_modal: gtk4::Overlay,
    resume_subtitle: gtk4::Label,
    resume_continue_btn: gtk4::Button,
}

fn build_vidnext_logo(width: i32, height: i32) -> gtk4::Widget {
    let loader = gtk4::gdk_pixbuf::PixbufLoader::new();
    loader.set_size(width, height);
    if loader
        .write(include_bytes!("../assets/vidnext-logo-dark.svg"))
        .is_ok()
        && loader.close().is_ok()
    {
        if let Some(pb) = loader.pixbuf() {
            let tex = gtk4::gdk::Texture::for_pixbuf(&pb);
            let pic = gtk4::Picture::for_paintable(&tex);
            pic.set_can_shrink(false);
            pic.set_valign(gtk4::Align::Center);
            pic.set_halign(gtk4::Align::Start);
            return pic.upcast::<gtk4::Widget>();
        }
    }
    let brand_label = gtk4::Label::new(Some("VIDNEXT"));
    brand_label.add_css_class("drawer-brand");
    brand_label.set_halign(gtk4::Align::Start);
    brand_label.set_valign(gtk4::Align::Center);
    brand_label.upcast::<gtk4::Widget>()
}

fn build_hamburger_icon() -> gtk4::Box {
    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    vbox.set_valign(gtk4::Align::Center);
    vbox.set_halign(gtk4::Align::Center);
    for _ in 0..3 {
        let line = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        line.add_css_class("hamburger-line");
        vbox.append(&line);
    }
    vbox
}

pub fn build_ui(app: &gtk4::Application) {
    let state = Rc::new(RefCell::new(AppState::new()));
    let player = Rc::new(MpvPlayer::new());
    player.set_volume(state.borrow().config.volume * 100.0);

    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title("VIDNEXT — Offline Video Player")
        .icon_name("id.ryuarata.Vidnext")
        .default_width(1280)
        .default_height(780)
        .build();
    window.add_css_class("app-root");

    let root_overlay = gtk4::Overlay::new();
    let main_vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 0);

    // ================= TOP NAVBAR =================
    let header_bar = gtk4::CenterBox::new();
    header_bar.add_css_class("top-header");

    let hamburger_btn = gtk4::Button::new();
    hamburger_btn.add_css_class("hamburger-btn");
    hamburger_btn.set_child(Some(&build_hamburger_icon()));
    hamburger_btn.set_valign(gtk4::Align::Center);
    hamburger_btn.set_halign(gtk4::Align::Start);
    hamburger_btn.set_size_request(40, 40);
    hamburger_btn.set_tooltip_text(Some("Menu"));

    let nav_start_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    nav_start_box.set_valign(gtk4::Align::Center);
    nav_start_box.append(&hamburger_btn);
    nav_start_box.append(&build_vidnext_logo(165, 44));
    header_bar.set_start_widget(Some(&nav_start_box));

    let search_pill = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    search_pill.add_css_class("search-pill");
    search_pill.set_halign(gtk4::Align::Center);
    search_pill.set_valign(gtk4::Align::Center);
    search_pill.set_size_request(460, -1);
    let search_entry = gtk4::Entry::new();
    search_entry.add_css_class("search-entry");
    search_entry.set_placeholder_text(Some("Cari folder atau judul video..."));
    search_entry.set_hexpand(true);
    let search_btn = gtk4::Button::from_icon_name("system-search-symbolic");
    search_btn.add_css_class("search-btn");
    search_btn.set_valign(gtk4::Align::Center);
    search_btn.set_tooltip_text(Some("Cari"));
    search_pill.append(&search_entry);
    search_pill.append(&search_btn);
    header_bar.set_center_widget(Some(&search_pill));

    let add_folder_header_btn = gtk4::Button::with_label("+ Tambah Folder");
    add_folder_header_btn.add_css_class("header-action-btn");
    add_folder_header_btn.set_valign(gtk4::Align::Center);
    header_bar.set_end_widget(Some(&add_folder_header_btn));

    let header_revealer = gtk4::Revealer::new();
    header_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    header_revealer.set_transition_duration(if state.borrow().config.enable_animations { 240 } else { 0 });
    header_revealer.set_reveal_child(true);
    header_revealer.set_child(Some(&header_bar));
    main_vbox.append(&header_revealer);

    // ================= CONTENT STACK =================
    let content_stack = gtk4::Stack::new();
    if state.borrow().config.enable_animations {
        content_stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    } else {
        content_stack.set_transition_type(gtk4::StackTransitionType::None);
    }
    content_stack.set_transition_duration(180);
    content_stack.set_vexpand(true);

    // --- 1. Home View (Folder Grid) ---
    let home_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    home_box.set_margin_top(24);
    home_box.set_margin_bottom(24);
    home_box.set_margin_start(32);
    home_box.set_margin_end(32);

    let home_top = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    let home_titles = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let home_title = gtk4::Label::new(Some("Koleksi Folder Video"));
    home_title.add_css_class("section-title");
    home_title.set_halign(gtk4::Align::Start);
    let home_subtitle = gtk4::Label::new(None);
    home_subtitle.add_css_class("section-subtitle");
    home_subtitle.set_halign(gtk4::Align::Start);
    home_titles.append(&home_title);
    home_titles.append(&home_subtitle);
    home_titles.set_hexpand(true);

    let rescan_btn = gtk4::Button::with_label("Scan Ulang");
    rescan_btn.add_css_class("navbar-accent-btn");
    rescan_btn.set_valign(gtk4::Align::Center);
    home_top.append(&home_titles);
    home_top.append(&rescan_btn);
    home_box.append(&home_top);

    let home_flow = gtk4::FlowBox::new();
    home_flow.set_valign(gtk4::Align::Start);
    home_flow.set_min_children_per_line(3);
    home_flow.set_max_children_per_line(3);
    home_flow.set_column_spacing(22);
    home_flow.set_row_spacing(26);
    home_flow.set_homogeneous(true);
    home_flow.set_selection_mode(gtk4::SelectionMode::None);

    let home_scroll = gtk4::ScrolledWindow::new();
    home_scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    home_scroll.set_vexpand(true);
    home_scroll.set_child(Some(&home_flow));
    home_box.append(&home_scroll);

    let home_empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    home_empty_box.set_valign(gtk4::Align::Center);
    home_empty_box.set_halign(gtk4::Align::Center);
    home_empty_box.set_vexpand(true);
    let empty_icon = gtk4::Image::from_icon_name("folder-videos-symbolic");
    empty_icon.set_pixel_size(64);
    let empty_label = gtk4::Label::new(Some("Belum ada folder video ditemukan"));
    empty_label.add_css_class("section-title");
    let empty_hint = gtk4::Label::new(Some(
        "Tambahkan folder yang berisi file video offline Anda (MP4, MKV, WebM, AVI, MOV).",
    ));
    empty_hint.add_css_class("section-subtitle");
    let empty_add_btn = gtk4::Button::with_label("+ Pilih Folder Video");
    empty_add_btn.add_css_class("primary-crimson-btn");
    empty_add_btn.set_halign(gtk4::Align::Center);
    home_empty_box.append(&empty_icon);
    home_empty_box.append(&empty_label);
    home_empty_box.append(&empty_hint);
    home_empty_box.append(&empty_add_btn);
    home_empty_box.set_visible(false);
    home_box.append(&home_empty_box);

    content_stack.add_named(&home_box, Some("home"));

    // --- 2. Folder View (Videos inside a Folder) ---
    let folder_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    folder_box.set_margin_top(24);
    folder_box.set_margin_bottom(24);
    folder_box.set_margin_start(32);
    folder_box.set_margin_end(32);

    let folder_top = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    let back_to_home_btn = gtk4::Button::with_label("← Kembali");
    back_to_home_btn.add_css_class("back-btn");
    back_to_home_btn.set_valign(gtk4::Align::Center);

    let folder_titles = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    folder_titles.set_hexpand(true);
    let folder_title_label = gtk4::Label::new(Some("Nama Folder"));
    folder_title_label.add_css_class("section-title");
    folder_title_label.set_halign(gtk4::Align::Start);
    let folder_subtitle_label = gtk4::Label::new(None);
    folder_subtitle_label.add_css_class("section-subtitle");
    folder_subtitle_label.set_halign(gtk4::Align::Start);
    folder_titles.append(&folder_title_label);
    folder_titles.append(&folder_subtitle_label);

    let change_thumb_btn = gtk4::Button::with_label("Ubah Thumbnail");
    change_thumb_btn.add_css_class("navbar-accent-btn");
    change_thumb_btn.set_valign(gtk4::Align::Center);

    let reset_thumb_btn = gtk4::Button::with_label("Reset Thumbnail");
    reset_thumb_btn.add_css_class("back-btn");
    reset_thumb_btn.set_valign(gtk4::Align::Center);
    reset_thumb_btn.set_visible(false);

    folder_top.append(&back_to_home_btn);
    folder_top.append(&folder_titles);
    folder_top.append(&reset_thumb_btn);
    folder_top.append(&change_thumb_btn);
    folder_box.append(&folder_top);

    let folder_flow = gtk4::FlowBox::new();
    folder_flow.set_valign(gtk4::Align::Start);
    folder_flow.set_min_children_per_line(3);
    folder_flow.set_max_children_per_line(3);
    folder_flow.set_column_spacing(22);
    folder_flow.set_row_spacing(26);
    folder_flow.set_homogeneous(true);
    folder_flow.set_selection_mode(gtk4::SelectionMode::None);

    let folder_scroll = gtk4::ScrolledWindow::new();
    folder_scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    folder_scroll.set_vexpand(true);
    folder_scroll.set_child(Some(&folder_flow));
    folder_box.append(&folder_scroll);

    content_stack.add_named(&folder_box, Some("folder"));

    // --- 3. Settings View (Pengaturan) ---
    let settings_scroll = gtk4::ScrolledWindow::new();
    settings_scroll.set_vexpand(true);
    let settings_box = gtk4::Box::new(gtk4::Orientation::Vertical, 18);
    settings_box.set_margin_top(26);
    settings_box.set_margin_bottom(26);
    settings_box.set_margin_start(32);
    settings_box.set_margin_end(32);

    let settings_top = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    let settings_back_btn = gtk4::Button::with_label("← Kembali");
    settings_back_btn.add_css_class("back-btn");
    settings_back_btn.set_valign(gtk4::Align::Center);

    let settings_heading = gtk4::Label::new(Some("Pengaturan Library & Aplikasi"));
    settings_heading.add_css_class("section-title");
    settings_heading.set_halign(gtk4::Align::Start);
    settings_heading.set_hexpand(true);

    settings_top.append(&settings_back_btn);
    settings_top.append(&settings_heading);
    settings_box.append(&settings_top);

    let folders_card = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    folders_card.add_css_class("settings-card");
    let folders_card_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    let folders_card_title = gtk4::Label::new(Some("Folder Sumber Video"));
    folders_card_title.add_css_class("card-title");
    folders_card_title.set_hexpand(true);
    folders_card_title.set_halign(gtk4::Align::Start);
    let settings_add_folder_btn = gtk4::Button::with_label("+ Tambah Folder");
    settings_add_folder_btn.add_css_class("primary-crimson-btn");
    folders_card_header.append(&folders_card_title);
    folders_card_header.append(&settings_add_folder_btn);
    folders_card.append(&folders_card_header);

    let settings_folders_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    folders_card.append(&settings_folders_box);
    settings_box.append(&folders_card);

    let cache_card = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    cache_card.add_css_class("settings-card");
    let cache_info = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    cache_info.set_hexpand(true);
    let cache_title = gtk4::Label::new(Some("Cache Thumbnail"));
    cache_title.add_css_class("card-title");
    cache_title.set_halign(gtk4::Align::Start);
    let settings_status_label = gtk4::Label::new(Some(
        "Thumbnail video dibuat otomatis menggunakan ffmpeg dan disimpan lokal.",
    ));
    settings_status_label.add_css_class("card-meta");
    settings_status_label.set_halign(gtk4::Align::Start);
    cache_info.append(&cache_title);
    cache_info.append(&settings_status_label);
    let clear_cache_btn = gtk4::Button::with_label("Bersihkan Cache");
    clear_cache_btn.add_css_class("danger-outline-btn");
    clear_cache_btn.set_valign(gtk4::Align::Center);
    cache_card.append(&cache_info);
    cache_card.append(&clear_cache_btn);
    settings_box.append(&cache_card);

    // Player Controls Settings Card
    let controls_card = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    controls_card.add_css_class("settings-card");
    let controls_card_title = gtk4::Label::new(Some("Kontrol Pemutar Video"));
    controls_card_title.add_css_class("card-title");
    controls_card_title.set_halign(gtk4::Align::Start);
    controls_card.append(&controls_card_title);

    // Seek Step Row
    let seek_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    seek_row.add_css_class("folder-row");
    let seek_lbl = gtk4::Label::new(Some("Lompatan Maju/Mundur (Arrow Kiri/Kanan, detik)"));
    seek_lbl.set_hexpand(true);
    seek_lbl.set_halign(gtk4::Align::Start);
    let seek_spin = gtk4::SpinButton::with_range(1.0, 60.0, 1.0);
    seek_spin.set_value(f64::from(state.borrow().config.seek_step_seconds));
    seek_row.append(&seek_lbl);
    seek_row.append(&seek_spin);
    controls_card.append(&seek_row);

    // Volume Step Row
    let vol_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    vol_row.add_css_class("folder-row");
    let vol_lbl = gtk4::Label::new(Some("Langkah Volume (Arrow Atas/Bawah)"));
    vol_lbl.set_hexpand(true);
    vol_lbl.set_halign(gtk4::Align::Start);
    let vol_spin = gtk4::SpinButton::with_range(1.0, 25.0, 1.0);
    vol_spin.set_value(f64::from(state.borrow().config.volume_step));
    vol_row.append(&vol_lbl);
    vol_row.append(&vol_spin);
    controls_card.append(&vol_row);

    // Animation Toggle Row
    let anim_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    anim_row.add_css_class("folder-row");
    let anim_lbl = gtk4::Label::new(Some("Animasi Transisi & Kartu Video"));
    anim_lbl.set_hexpand(true);
    anim_lbl.set_halign(gtk4::Align::Start);
    let anim_switch = gtk4::Switch::new();
    anim_switch.set_active(state.borrow().config.enable_animations);
    anim_switch.set_valign(gtk4::Align::Center);
    anim_row.append(&anim_lbl);
    anim_row.append(&anim_switch);
    controls_card.append(&anim_row);

    // Auto-play Next Episode Row
    let autoplay_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    autoplay_row.add_css_class("folder-row");
    let autoplay_lbl = gtk4::Label::new(Some("Putar Otomatis Video Berikutnya"));
    autoplay_lbl.set_hexpand(true);
    autoplay_lbl.set_halign(gtk4::Align::Start);
    let autoplay_switch = gtk4::Switch::new();
    autoplay_switch.set_active(state.borrow().config.auto_play_next);
    autoplay_switch.set_valign(gtk4::Align::Center);
    autoplay_row.append(&autoplay_lbl);
    autoplay_row.append(&autoplay_switch);
    controls_card.append(&autoplay_row);

    settings_box.append(&controls_card);

    settings_scroll.set_child(Some(&settings_box));
    content_stack.add_named(&settings_scroll, Some("settings"));

    // --- 4. Watch / Player View (matching UI_Tampilan Play Video.figcraft) ---
    let watch_root = gtk4::Box::new(gtk4::Orientation::Horizontal, 24);
    watch_root.set_margin_top(22);
    watch_root.set_margin_bottom(22);
    watch_root.set_margin_start(28);
    watch_root.set_margin_end(28);
    watch_root.set_vexpand(true);

    // Left Column: 16:9 Video Player + Title below
    let watch_left = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    watch_left.set_hexpand(true);
    watch_left.set_vexpand(true);

    let player_aspect = gtk4::AspectFrame::new(0.5, 0.5, 16.0 / 9.0, false);
    player_aspect.set_hexpand(true);
    player_aspect.set_vexpand(true);

    let player_overlay = gtk4::Overlay::new();
    player_overlay.add_css_class("player-stage");
    player_overlay.set_overflow(gtk4::Overflow::Hidden);
    player_overlay.set_child(Some(&player.gl_area));

    // Bottom overlay controls inside player
    let player_controls = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    player_controls.add_css_class("player-controls");
    player_controls.set_valign(gtk4::Align::End);

    let seek_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 100.0, 0.5);
    seek_scale.set_draw_value(false);
    seek_scale.set_hexpand(true);
    player_controls.append(&seek_scale);

    let controls_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    let prev_btn = gtk4::Button::from_icon_name("media-skip-backward-symbolic");
    prev_btn.add_css_class("player-btn");
    prev_btn.set_tooltip_text(Some("Video Sebelumnya"));

    let play_pause_btn = gtk4::Button::from_icon_name("media-playback-pause-symbolic");
    play_pause_btn.add_css_class("player-play-btn");
    play_pause_btn.set_tooltip_text(Some("Putar / Jeda (Space)"));

    let next_btn = gtk4::Button::from_icon_name("media-skip-forward-symbolic");
    next_btn.add_css_class("player-btn");
    next_btn.set_tooltip_text(Some("Video Berikutnya"));

    let time_label = gtk4::Label::new(Some("00:00 / 00:00"));
    time_label.add_css_class("card-meta");
    time_label.set_margin_start(8);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);

    let speed_btn = gtk4::Button::with_label("1.0×");
    speed_btn.add_css_class("player-btn");
    speed_btn.set_tooltip_text(Some("Pilih Kecepatan Putar"));

    let sub_btn = gtk4::Button::with_label("Sub");
    sub_btn.add_css_class("player-btn");
    sub_btn.set_tooltip_text(Some("Ganti / Matikan Subtitle (MKV)"));

    let audio_btn = gtk4::Button::with_label("Audio");
    audio_btn.add_css_class("player-btn");
    audio_btn.set_tooltip_text(Some("Ganti Track Audio (MKV)"));

    let mute_btn = gtk4::Button::from_icon_name("audio-volume-high-symbolic");
    mute_btn.add_css_class("player-btn");
    mute_btn.set_tooltip_text(Some("Bisukan (M)"));

    let volume_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 100.0, 1.0);
    volume_scale.set_draw_value(false);
    volume_scale.set_width_request(76);
    volume_scale.set_value(state.borrow().config.volume * 100.0);

    let fullscreen_btn = gtk4::Button::from_icon_name("view-fullscreen-symbolic");
    fullscreen_btn.add_css_class("player-btn");
    fullscreen_btn.set_tooltip_text(Some("Layar Penuh (F)"));

    controls_row.append(&prev_btn);
    controls_row.append(&play_pause_btn);
    controls_row.append(&next_btn);
    controls_row.append(&time_label);
    controls_row.append(&spacer);
    controls_row.append(&speed_btn);
    controls_row.append(&sub_btn);
    controls_row.append(&audio_btn);
    controls_row.append(&mute_btn);
    controls_row.append(&volume_scale);
    controls_row.append(&fullscreen_btn);
    player_controls.append(&controls_row);

    let controls_revealer = gtk4::Revealer::new();
    controls_revealer.set_transition_type(gtk4::RevealerTransitionType::Crossfade);
    controls_revealer.set_transition_duration(if state.borrow().config.enable_animations { 180 } else { 0 });
    controls_revealer.set_valign(gtk4::Align::End);
    controls_revealer.set_reveal_child(true);
    controls_revealer.set_child(Some(&player_controls));
    player_overlay.add_overlay(&controls_revealer);
    player_aspect.set_child(Some(&player_overlay));
    watch_left.append(&player_aspect);

    // Info bar below video player (Judul Video + Kembali)
    let watch_info_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    let player_back_btn = gtk4::Button::with_label("← Kembali");
    player_back_btn.add_css_class("back-btn");
    player_back_btn.set_valign(gtk4::Align::Center);

    let title_vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    title_vbox.set_hexpand(true);
    let player_title_label = gtk4::Label::new(Some("Judul Video"));
    player_title_label.add_css_class("player-video-title");
    player_title_label.set_halign(gtk4::Align::Start);
    player_title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let player_meta_label = gtk4::Label::new(None);
    player_meta_label.add_css_class("section-subtitle");
    player_meta_label.set_halign(gtk4::Align::Start);
    title_vbox.append(&player_title_label);
    title_vbox.append(&player_meta_label);

    watch_info_bar.append(&title_vbox);
    watch_info_bar.append(&player_back_btn);
    let info_revealer = gtk4::Revealer::new();
    info_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideUp);
    info_revealer.set_transition_duration(if state.borrow().config.enable_animations { 240 } else { 0 });
    info_revealer.set_reveal_child(true);
    info_revealer.set_child(Some(&watch_info_bar));
    watch_left.append(&info_revealer);

    watch_root.append(&watch_left);

    // Right Column: Playlist Sidebar (thumbnail left, title right)
    let watch_sidebar = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    watch_sidebar.set_width_request(300);
    watch_sidebar.set_vexpand(true);

    let playlist_header = gtk4::Label::new(Some("Video Lainnya di Folder Ini"));
    playlist_header.add_css_class("card-title");
    playlist_header.set_halign(gtk4::Align::Start);
    watch_sidebar.append(&playlist_header);

    let playlist_scroll = gtk4::ScrolledWindow::new();
    playlist_scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    playlist_scroll.set_vexpand(true);
    let playlist_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    playlist_box.set_valign(gtk4::Align::Start);
    playlist_scroll.set_child(Some(&playlist_box));
    watch_sidebar.append(&playlist_scroll);

    let sidebar_revealer = gtk4::Revealer::new();
    sidebar_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideLeft);
    sidebar_revealer.set_transition_duration(if state.borrow().config.enable_animations { 240 } else { 0 });
    sidebar_revealer.set_reveal_child(true);
    sidebar_revealer.set_child(Some(&watch_sidebar));
    watch_root.append(&sidebar_revealer);
    content_stack.add_named(&watch_root, Some("player"));

    main_vbox.append(&content_stack);
    root_overlay.set_child(Some(&main_vbox));

    // ================= SLIDE-OVER SIDEBAR DRAWER =================
    let drawer_layer = gtk4::Overlay::new();
    drawer_layer.set_visible(false);

    let drawer_backdrop = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    drawer_backdrop.add_css_class("drawer-backdrop");
    drawer_backdrop.set_hexpand(true);
    drawer_backdrop.set_vexpand(true);
    drawer_layer.set_child(Some(&drawer_backdrop));

    let drawer_panel = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    drawer_panel.add_css_class("drawer-panel");
    drawer_panel.set_halign(gtk4::Align::Start);
    drawer_panel.set_vexpand(true);

    let drawer_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    drawer_header.set_margin_bottom(14);
    let logo_widget = build_vidnext_logo(185, 50);
    logo_widget.set_hexpand(true);
    let drawer_close_btn = gtk4::Button::from_icon_name("window-close-symbolic");
    drawer_close_btn.add_css_class("hamburger-btn");
    drawer_close_btn.set_valign(gtk4::Align::Center);
    drawer_close_btn.set_size_request(38, 38);
    drawer_header.append(&logo_widget);
    drawer_header.append(&drawer_close_btn);
    drawer_panel.append(&drawer_header);

    let nav_home_btn = gtk4::Button::with_label("Beranda");
    nav_home_btn.add_css_class("drawer-nav-btn");
    nav_home_btn.add_css_class("active");
    nav_home_btn.set_halign(gtk4::Align::Fill);

    let nav_settings_btn = gtk4::Button::with_label("Pengaturan");
    nav_settings_btn.add_css_class("drawer-nav-btn");
    nav_settings_btn.set_halign(gtk4::Align::Fill);

    drawer_panel.append(&nav_home_btn);
    drawer_panel.append(&nav_settings_btn);

    let drawer_revealer = gtk4::Revealer::new();
    drawer_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideRight);
    drawer_revealer.set_transition_duration(if state.borrow().config.enable_animations {
        280
    } else {
        0
    });
    drawer_revealer.set_halign(gtk4::Align::Start);
    drawer_revealer.set_vexpand(true);
    drawer_revealer.set_reveal_child(false);
    drawer_revealer.set_child(Some(&drawer_panel));

    drawer_layer.add_overlay(&drawer_revealer);

    root_overlay.add_overlay(&drawer_layer);

    // ================= RESUME PROMPT MODAL =================
    let resume_modal = gtk4::Overlay::new();
    resume_modal.set_visible(false);

    let resume_backdrop = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    resume_backdrop.add_css_class("drawer-backdrop");
    resume_backdrop.set_hexpand(true);
    resume_backdrop.set_vexpand(true);
    resume_modal.set_child(Some(&resume_backdrop));

    let resume_card = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    resume_card.add_css_class("resume-modal-card");
    resume_card.set_halign(gtk4::Align::Center);
    resume_card.set_valign(gtk4::Align::Center);

    let resume_title = gtk4::Label::new(Some("Lanjutkan Tontonan?"));
    resume_title.add_css_class("section-title");
    resume_title.set_halign(gtk4::Align::Start);

    let resume_subtitle = gtk4::Label::new(Some("Terakhir ditonton sampai 00:00"));
    resume_subtitle.add_css_class("section-subtitle");
    resume_subtitle.set_halign(gtk4::Align::Start);
    resume_subtitle.set_wrap(true);

    let resume_btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    resume_btn_row.set_halign(gtk4::Align::End);
    resume_btn_row.set_margin_top(6);

    let resume_restart_btn = gtk4::Button::with_label("Mulai dari Awal");
    resume_restart_btn.add_css_class("back-btn");

    let resume_continue_btn = gtk4::Button::with_label("Lanjutkan");
    resume_continue_btn.add_css_class("primary-crimson-btn");

    resume_btn_row.append(&resume_restart_btn);
    resume_btn_row.append(&resume_continue_btn);

    resume_card.append(&resume_title);
    resume_card.append(&resume_subtitle);
    resume_card.append(&resume_btn_row);
    resume_modal.add_overlay(&resume_card);

    root_overlay.add_overlay(&resume_modal);
    window.set_child(Some(&root_overlay));

    let ui = Rc::new(UiRefs {
        window: window.clone(),
        header_revealer,
        content_stack,
        drawer_layer,
        drawer_revealer,
        drawer_backdrop,
        nav_home_btn,
        nav_settings_btn,
        search_entry,
        home_flow,
        home_subtitle,
        home_empty_box,
        home_scroll,
        folder_flow,
        folder_title_label,
        folder_subtitle_label,
        reset_thumb_btn,
        settings_folders_box,
        settings_status_label,
        player,
        watch_root,
        sidebar_revealer,
        info_revealer,
        player_aspect,
        player_overlay,
        player_title_label,
        player_meta_label,
        playlist_box,
        controls_revealer,
        play_pause_btn,
        seek_scale,
        time_label,
        speed_btn,
        sub_btn,
        audio_btn,
        mute_btn,
        volume_scale,
        fullscreen_btn,
        resume_modal,
        resume_subtitle,
        resume_continue_btn,
    });

    // Initial render
    refresh_home_grid(&ui, &state);
    refresh_settings_list(&ui, &state);

    // ================= EVENT WIRING =================
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        hamburger_btn.connect_clicked(move |_| {
            if ui_c.drawer_layer.is_visible() {
                close_drawer(&ui_c, &st_c);
            } else {
                open_drawer(&ui_c, &st_c);
            }
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        drawer_close_btn.connect_clicked(move |_| {
            close_drawer(&ui_c, &st_c);
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        let click = gtk4::GestureClick::new();
        click.connect_released(move |_, _, _, _| {
            close_drawer(&ui_c, &st_c);
        });
        ui.drawer_backdrop.add_controller(click);
    }

    // Drawer Navigation
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.nav_home_btn.connect_clicked(move |_| {
            close_drawer(&ui_c, &st_c);
            if st_c.borrow().active_page == ActivePage::Player {
                save_current_progress(&ui_c, &st_c);
                ui_c.player.stop();
            }
            {
                let mut st = st_c.borrow_mut();
                st.active_page = ActivePage::Home;
                st.active_folder_idx = None;
            }
            set_nav_active(&ui_c, true);
            ui_c.content_stack.set_visible_child_name("home");
            refresh_home_grid(&ui_c, &st_c);
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.nav_settings_btn.connect_clicked(move |_| {
            close_drawer(&ui_c, &st_c);
            let prev = st_c.borrow().active_page;
            if prev == ActivePage::Player {
                save_current_progress(&ui_c, &st_c);
                ui_c.player.set_pause(true);
                update_play_pause_icon(&ui_c);
            }
            {
                let mut st = st_c.borrow_mut();
                if prev != ActivePage::Settings {
                    st.previous_page = prev;
                }
                st.active_page = ActivePage::Settings;
            }
            set_nav_active(&ui_c, false);
            ui_c.content_stack.set_visible_child_name("settings");
            refresh_settings_list(&ui_c, &st_c);
        });
    }

    // Back to home from folder view or settings view
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        back_to_home_btn.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                st.active_page = ActivePage::Home;
                st.active_folder_idx = None;
            }
            set_nav_active(&ui_c, true);
            ui_c.content_stack.set_visible_child_name("home");
            refresh_home_grid(&ui_c, &st_c);
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        settings_back_btn.connect_clicked(move |_| {
            let target_page = {
                let mut st = st_c.borrow_mut();
                let prev = st.previous_page;
                st.active_page = prev;
                prev
            };
            set_nav_active(&ui_c, true);
            match target_page {
                ActivePage::Player => {
                    ui_c.content_stack.set_visible_child_name("player");
                    update_play_pause_icon(&ui_c);
                }
                ActivePage::Folder => {
                    ui_c.content_stack.set_visible_child_name("folder");
                    refresh_folder_grid(&ui_c, &st_c);
                }
                _ => {
                    st_c.borrow_mut().active_folder_idx = None;
                    ui_c.content_stack.set_visible_child_name("home");
                    refresh_home_grid(&ui_c, &st_c);
                }
            }
        });
    }

    // Change / Reset folder thumbnail buttons
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        change_thumb_btn.connect_clicked(move |_| {
            let folder_path = {
                let st = st_c.borrow();
                st.active_folder_idx
                    .and_then(|idx| st.folders.get(idx))
                    .map(|f| f.path.clone())
            };
            if let Some(path) = folder_path {
                pick_and_set_folder_thumbnail(&ui_c, &st_c, path);
            }
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.reset_thumb_btn.connect_clicked(move |_| {
            let folder_path = {
                let st = st_c.borrow();
                st.active_folder_idx
                    .and_then(|idx| st.folders.get(idx))
                    .map(|f| f.path.clone())
            };
            if let Some(path) = folder_path {
                st_c.borrow_mut().config.clear_folder_thumbnail(&path);
                ui_c.reset_thumb_btn.set_visible(false);
                refresh_home_grid(&ui_c, &st_c);
            }
        });
    }

    // Search live filter
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.search_entry.connect_changed(move |entry| {
            st_c.borrow_mut().search_query = entry.text().to_string();
            let page = st_c.borrow().active_page;
            match page {
                ActivePage::Home => refresh_home_grid(&ui_c, &st_c),
                ActivePage::Folder => refresh_folder_grid(&ui_c, &st_c),
                ActivePage::Player => refresh_playlist_sidebar(&ui_c, &st_c),
                ActivePage::Settings => {}
            }
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        search_btn.connect_clicked(move |_| {
            st_c.borrow_mut().search_query = ui_c.search_entry.text().to_string();
            let page = st_c.borrow().active_page;
            match page {
                ActivePage::Home => refresh_home_grid(&ui_c, &st_c),
                ActivePage::Folder => refresh_folder_grid(&ui_c, &st_c),
                ActivePage::Player => refresh_playlist_sidebar(&ui_c, &st_c),
                ActivePage::Settings => {}
            }
        });
    }

    // Add folder buttons
    for btn in [add_folder_header_btn, empty_add_btn, settings_add_folder_btn] {
        let ui_c = ui.clone();
        let st_c = state.clone();
        btn.connect_clicked(move |_| {
            pick_and_add_folder(&ui_c, &st_c);
        });
    }

    // Rescan button
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        rescan_btn.connect_clicked(move |_| {
            st_c.borrow_mut().rescan();
            refresh_home_grid(&ui_c, &st_c);
        });
    }

    // Clear thumbnail cache
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        clear_cache_btn.connect_clicked(move |_| {
            match thumbnails::clear_cache() {
                Ok(n) => ui_c
                    .settings_status_label
                    .set_text(&format!("{n} file cache thumbnail berhasil dibersihkan.")),
                Err(e) => ui_c
                    .settings_status_label
                    .set_text(&format!("Gagal membersihkan cache: {e}")),
            }
            refresh_home_grid(&ui_c, &st_c);
        });
    }

    // Settings SpinButtons persistence
    {
        let st_c = state.clone();
        seek_spin.connect_value_changed(move |spin| {
            let mut st = st_c.borrow_mut();
            st.config.seek_step_seconds = spin.value() as u32;
            let _ = st.config.save();
        });
    }
    {
        let st_c = state.clone();
        vol_spin.connect_value_changed(move |spin| {
            let mut st = st_c.borrow_mut();
            st.config.volume_step = spin.value() as u32;
            let _ = st.config.save();
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        anim_switch.connect_state_set(move |_, enabled| {
            {
                let mut st = st_c.borrow_mut();
                st.config.enable_animations = enabled;
                let _ = st.config.save();
            }
ui_c.content_stack.set_transition_type(if enabled {
                gtk4::StackTransitionType::Crossfade
            } else {
                gtk4::StackTransitionType::None
            });
            let dur = if enabled { 240 } else { 0 };
            ui_c.header_revealer.set_transition_duration(dur);
            ui_c.sidebar_revealer.set_transition_duration(dur);
            ui_c.info_revealer.set_transition_duration(dur);
            ui_c.controls_revealer.set_transition_duration(if enabled { 180 } else { 0 });
            glib::Propagation::Proceed
        });
    }
    {
        let st_c = state.clone();
        autoplay_switch.connect_state_set(move |_, enabled| {
            let mut st = st_c.borrow_mut();
            st.config.auto_play_next = enabled;
            let _ = st.config.save();
            glib::Propagation::Proceed
        });
    }

    // Show player controls on mouse motion (for auto-hide)
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_motion(move |_, _, _| {
            st_c.borrow_mut().controls_idle_ticks = 0;
            ui_c.controls_revealer.set_reveal_child(true);
        });
        ui.player_overlay.add_controller(motion);
    }

    // Click on video area to pause/play
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        let video_click = gtk4::GestureClick::new();
        video_click.connect_released(move |_, _, _, _| {
            st_c.borrow_mut().controls_idle_ticks = 0;
            ui_c.controls_revealer.set_reveal_child(true);
            ui_c.player.toggle_pause();
            update_play_pause_icon(&ui_c);
        });
        ui.player.gl_area.add_controller(video_click);
    }

    // Player controls
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        player_back_btn.connect_clicked(move |_| {
            exit_player(&ui_c, &st_c);
        });
    }
    {
        let ui_c = ui.clone();
        ui.play_pause_btn.connect_clicked(move |_| {
            ui_c.player.toggle_pause();
            update_play_pause_icon(&ui_c);
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        prev_btn.connect_clicked(move |_| {
            play_adjacent_video(&ui_c, &st_c, -1);
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        next_btn.connect_clicked(move |_| {
            play_adjacent_video(&ui_c, &st_c, 1);
        });
    }

    // Seek bar
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.seek_scale.connect_change_value(move |_, _, val| {
            st_c.borrow_mut().seeking_lock = true;
            ui_c.player.seek_absolute(val);
            st_c.borrow_mut().seeking_lock = false;
            glib::Propagation::Proceed
        });
    }

    // Volume & Mute
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.volume_scale.connect_value_changed(move |scale| {
            let v = scale.value();
            ui_c.player.set_volume(v);
            let mut st = st_c.borrow_mut();
            st.config.volume = v / 100.0;
            let _ = st.config.save();
        });
    }
    {
        let speed_popover = gtk4::Popover::new();
        speed_popover.set_parent(&ui.speed_btn);
        let speed_list = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        speed_list.set_margin_top(6);
        speed_list.set_margin_bottom(6);
        speed_list.set_margin_start(6);
        speed_list.set_margin_end(6);

        let speeds: &[(f64, &str)] = &[
            (0.5, "0.5×"),
            (0.75, "0.75×"),
            (1.0, "1.0× (Normal)"),
            (1.25, "1.25×"),
            (1.5, "1.5×"),
            (1.75, "1.75×"),
            (2.0, "2.0×"),
        ];

        for &(spd, label) in speeds {
            let opt_btn = gtk4::Button::with_label(label);
            opt_btn.add_css_class("back-btn");
            let pop_c = speed_popover.clone();
            let ui_c = ui.clone();
            let st_c = state.clone();
            opt_btn.connect_clicked(move |_| {
                pop_c.popdown();
                st_c.borrow_mut().playback_speed = spd;
                ui_c.player.set_speed(spd);
                let short_lbl = if (spd - 1.0).abs() < 0.01 {
                    "1.0×".to_string()
                } else {
                    format!("{spd}×")
                };
                ui_c.speed_btn.set_label(&short_lbl);
                if (spd - 1.0).abs() > 0.05 {
                    ui_c.speed_btn.add_css_class("active-toggle");
                } else {
                    ui_c.speed_btn.remove_css_class("active-toggle");
                }
            });
            speed_list.append(&opt_btn);
        }
        speed_popover.set_child(Some(&speed_list));

        let pop_open = speed_popover.clone();
        ui.speed_btn.connect_clicked(move |_| {
            pop_open.popup();
        });
    }
    {
        let ui_c = ui.clone();
        ui.sub_btn.connect_clicked(move |_| {
            ui_c.player.cycle_subtitle();
            update_track_toggle_styles(&ui_c);
        });
    }
    {
        let ui_c = ui.clone();
        ui.audio_btn.connect_clicked(move |_| {
            ui_c.player.cycle_audio();
            update_track_toggle_styles(&ui_c);
        });
    }
    {
        let ui_c = ui.clone();
        ui.mute_btn.connect_clicked(move |_| {
            let muted = !ui_c.player.is_muted();
            ui_c.player.set_mute(muted);
            ui_c.mute_btn.set_icon_name(if muted {
                "audio-volume-muted-symbolic"
            } else {
                "audio-volume-high-symbolic"
            });
            update_track_toggle_styles(&ui_c);
        });
    }

    // Fullscreen toggle
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.fullscreen_btn.connect_clicked(move |_| {
            toggle_fullscreen(&ui_c, &st_c);
        });
    }

    // Sinkronisasi Fullscreen / Unfullscreen (navbar hanya disembunyikan saat di Player)
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        window.connect_fullscreened_notify(move |win| {
            let is_fs = win.is_fullscreen();
            let (is_player, animate, should_maximize) = {
                let mut st = st_c.borrow_mut();
                st.is_fullscreen = is_fs;
                (
                    st.active_page == ActivePage::Player,
                    st.config.enable_animations,
                    st.was_maximized_before_fs,
                )
            };

            let hide_chrome = is_fs && is_player;
            ui_c.header_revealer.set_transition_duration(0);
            ui_c.sidebar_revealer.set_transition_duration(0);
            ui_c.info_revealer.set_transition_duration(0);

            ui_c.header_revealer.set_reveal_child(!hide_chrome);
            ui_c.sidebar_revealer.set_reveal_child(!hide_chrome);
            ui_c.info_revealer.set_reveal_child(!hide_chrome);

            if animate && is_player {
                ui_c.player_overlay.add_css_class("fs-fade");
                let ov_weak = ui_c.player_overlay.downgrade();
                glib::timeout_add_local_once(std::time::Duration::from_millis(45), move || {
                    if let Some(ov) = ov_weak.upgrade() {
                        ov.remove_css_class("fs-fade");
                    }
                });
            }

            if hide_chrome {
                ui_c.watch_root.set_margin_top(0);
                ui_c.watch_root.set_margin_bottom(0);
                ui_c.watch_root.set_margin_start(0);
                ui_c.watch_root.set_margin_end(0);
                ui_c.fullscreen_btn.set_icon_name("view-restore-symbolic");
            } else {
                ui_c.watch_root.set_margin_top(22);
                ui_c.watch_root.set_margin_bottom(22);
                ui_c.watch_root.set_margin_start(28);
                ui_c.watch_root.set_margin_end(28);
                ui_c.fullscreen_btn.set_icon_name("view-fullscreen-symbolic");

                if !is_fs && should_maximize && !win.is_maximized() {
                    win.maximize();
                }
            }
        });
    }

    // Reflow grid langsung saat Maximize / Unmaximize
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        window.connect_maximized_notify(move |win| {
            let w = win.width();
            if w > 100 {
                st_c.borrow_mut().last_win_width = w;
                apply_responsive_grid(&ui_c, &st_c, w);
            }
        });
    }

    // Smooth render ulang saat Restore dari Minimize
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        window.connect_is_active_notify(move |win| {
            if win.is_active() {
                ui_c.player.gl_area.queue_render();
                if st_c.borrow().config.enable_animations {
                    ui_c.content_stack.add_css_class("window-restore-fade");
                    let stack_weak = ui_c.content_stack.downgrade();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
                        if let Some(s) = stack_weak.upgrade() {
                            s.remove_css_class("window-restore-fade");
                        }
                    });
                }
            }
        });
    }

    // Keyboard shortcuts (Capture phase so Space/Arrows work regardless of button focus)
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        let key_ctrl = gtk4::EventControllerKey::new();
        key_ctrl.set_propagation_phase(gtk4::PropagationPhase::Capture);
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if st_c.borrow().active_page != ActivePage::Player {
                return glib::Propagation::Proceed;
            }
            if ui_c.search_entry.has_focus() || ui_c.resume_modal.is_visible() {
                return glib::Propagation::Proceed;
            }
            match key {
                gtk4::gdk::Key::space => {
                    ui_c.player.toggle_pause();
                    update_play_pause_icon(&ui_c);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Left => {
                    let step = f64::from(st_c.borrow().config.seek_step_seconds);
                    ui_c.player.seek_relative(-step);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Right => {
                    let step = f64::from(st_c.borrow().config.seek_step_seconds);
                    ui_c.player.seek_relative(step);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Up => {
                    let step = f64::from(st_c.borrow().config.volume_step);
                    let next = (ui_c.volume_scale.value() + step).clamp(0.0, 100.0);
                    ui_c.volume_scale.set_value(next);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Down => {
                    let step = f64::from(st_c.borrow().config.volume_step);
                    let next = (ui_c.volume_scale.value() - step).clamp(0.0, 100.0);
                    ui_c.volume_scale.set_value(next);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::f | gtk4::gdk::Key::F => {
                    toggle_fullscreen(&ui_c, &st_c);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::m | gtk4::gdk::Key::M => {
                    let muted = !ui_c.player.is_muted();
                    ui_c.player.set_mute(muted);
                    ui_c.mute_btn.set_icon_name(if muted {
                        "audio-volume-muted-symbolic"
                    } else {
                        "audio-volume-high-symbolic"
                    });
                    update_track_toggle_styles(&ui_c);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Escape => {
                    if st_c.borrow().is_fullscreen {
                        toggle_fullscreen(&ui_c, &st_c);
                    } else {
                        exit_player(&ui_c, &st_c);
                    }
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        window.add_controller(key_ctrl);
    }

    // Resume modal buttons
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        resume_restart_btn.connect_clicked(move |_| {
            ui_c.resume_modal.set_visible(false);
            let pending = st_c.borrow_mut().pending_resume.take();
            if let Some((fi, vi, _)) = pending {
                start_video(&ui_c, &st_c, fi, vi, None);
            }
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        ui.resume_continue_btn.connect_clicked(move |_| {
            ui_c.resume_modal.set_visible(false);
            let pending = st_c.borrow_mut().pending_resume.take();
            if let Some((fi, vi, pos)) = pending {
                start_video(&ui_c, &st_c, fi, vi, Some(pos));
            }
        });
    }
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        let click = gtk4::GestureClick::new();
        click.connect_released(move |_, _, _, _| {
            ui_c.resume_modal.set_visible(false);
            st_c.borrow_mut().pending_resume = None;
        });
        resume_backdrop.add_controller(click);
    }

    // Save progress when window closes
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        window.connect_close_request(move |_| {
            save_current_progress(&ui_c, &st_c);
            glib::Propagation::Proceed
        });
    }

    // Periodic player progress & responsive grid resize check (250ms)
    {
        let ui_c = ui.clone();
        let st_c = state.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
            let win_w = ui_c.window.width();
            if win_w > 100 {
                let changed = {
                    let mut st = st_c.borrow_mut();
                    if (st.last_win_width - win_w).abs() > 8 {
                        st.last_win_width = win_w;
                        true
                    } else {
                        false
                    }
                };
                if changed {
                    apply_responsive_grid(&ui_c, &st_c, win_w);
                }
            }

            if st_c.borrow().active_page == ActivePage::Player {
                let dur = ui_c.player.duration();
                let pos = ui_c.player.position();
                if dur > 0.0 && !st_c.borrow().seeking_lock {
                    ui_c.seek_scale.set_range(0.0, dur);
                    ui_c.seek_scale.set_value(pos.min(dur));
                }
                ui_c.time_label
                    .set_text(&format!("{} / {}", format_time(pos), format_time(dur)));
                update_play_pause_icon(&ui_c);
                update_track_toggle_styles(&ui_c);

                let should_save = {
                    let mut st = st_c.borrow_mut();
                    st.tick_counter = st.tick_counter.wrapping_add(1);
                    if !ui_c.player.is_paused() {
                        st.controls_idle_ticks = st.controls_idle_ticks.saturating_add(1);
                       if st.controls_idle_ticks >= 10 {
                            ui_c.controls_revealer.set_reveal_child(false);
                        }
                    } else {
                        st.controls_idle_ticks = 0;
                        ui_c.controls_revealer.set_reveal_child(true);
                    }
                    st.tick_counter % 12 == 0
                };
                if should_save && dur > 0.0 {
                    save_current_progress(&ui_c, &st_c);
                }

                // Auto-play next episode on EOF
                if dur > 0.0 && ui_c.player.is_eof() {
                    let next_info = {
                        let mut st = st_c.borrow_mut();
                        if st.eof_handled {
                            None
                        } else {
                            st.eof_handled = true;
                            let fi = st.active_folder_idx;
                            let vi = st.active_video_idx;
                            if let (Some(fi), Some(vi)) = (fi, vi) {
                                if let Some(path) = st
                                    .folders
                                    .get(fi)
                                    .and_then(|f| f.videos.get(vi))
                                    .map(|v| v.path.clone())
                                {
                                    st.config.mark_completed(&path);
                                }
                                if st.config.auto_play_next {
                                    let has_next = st
                                        .folders
                                        .get(fi)
                                        .map(|f| vi + 1 < f.videos.len())
                                        .unwrap_or(false);
                                    if has_next {
                                        Some((fi, vi + 1))
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }
                    };
                    if let Some((fi, next_vi)) = next_info {
                        start_video(&ui_c, &st_c, fi, next_vi, None);
                    } else {
                        refresh_playlist_sidebar(&ui_c, &st_c);
                    }
                }
            }
            glib::ControlFlow::Continue
        });
    }

    window.present();
}

fn open_drawer(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    let animate = state.borrow().config.enable_animations;
    ui.drawer_revealer
        .set_transition_duration(if animate { 280 } else { 0 });
    ui.drawer_layer.set_visible(true);
    ui.drawer_revealer.set_reveal_child(true);
    ui.drawer_backdrop.add_css_class("open");
}

fn close_drawer(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    let animate = state.borrow().config.enable_animations;
    ui.drawer_revealer
        .set_transition_duration(if animate { 280 } else { 0 });
    ui.drawer_revealer.set_reveal_child(false);
    ui.drawer_backdrop.remove_css_class("open");
    if animate {
        let layer_weak = ui.drawer_layer.downgrade();
        let rev_weak = ui.drawer_revealer.downgrade();
        glib::timeout_add_local_once(std::time::Duration::from_millis(290), move || {
            if let (Some(layer), Some(rev)) = (layer_weak.upgrade(), rev_weak.upgrade()) {
                if !rev.reveals_child() {
                    layer.set_visible(false);
                }
            }
        });
    } else {
        ui.drawer_layer.set_visible(false);
    }
}

fn set_nav_active(ui: &Rc<UiRefs>, home_active: bool) {
    if home_active {
        ui.nav_home_btn.add_css_class("active");
        ui.nav_settings_btn.remove_css_class("active");
    } else {
        ui.nav_home_btn.remove_css_class("active");
        ui.nav_settings_btn.add_css_class("active");
    }
}

fn clear_flowbox(flow: &gtk4::FlowBox) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }
}

fn compute_grid_metrics(win_w: i32) -> (u32, i32) {
    let w = if win_w > 100 { win_w } else { 1280 };
    let cols: i32 = if w >= 960 { 3 } else if w >= 620 { 2 } else { 1 };
    let total_margins = 64 + 22 * (cols - 1) + 18 * cols;
    let card_w = ((w - total_margins) / cols).max(240);
    let thumb_h = (card_w * 9) / 16;
    (cols as u32, thumb_h)
}

fn apply_responsive_grid(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>, win_w: i32) {
    let (cols, thumb_h) = compute_grid_metrics(win_w);
    ui.home_flow.set_min_children_per_line(cols);
    ui.home_flow.set_max_children_per_line(cols);
    ui.folder_flow.set_min_children_per_line(cols);
    ui.folder_flow.set_max_children_per_line(cols);

    let mut st = state.borrow_mut();
    st.active_thumbs.retain(|w| {
        if let Some(thumb) = w.upgrade() {
            thumb.set_size_request(-1, thumb_h);
            true
        } else {
            false
        }
    });
}

fn refresh_home_grid(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    clear_flowbox(&ui.home_flow);
    let win_w = ui.window.width();
    let (cols, thumb_h) = compute_grid_metrics(win_w);
    ui.home_flow.set_min_children_per_line(cols);
    ui.home_flow.set_max_children_per_line(cols);

    let mut new_thumbs = Vec::new();
    {
        let st = state.borrow();
        let query = st.search_query.trim().to_lowercase();

        let matching: Vec<(usize, &VideoFolder)> = st
            .folders
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                if query.is_empty() {
                    true
                } else {
                    f.name.to_lowercase().contains(&query)
                        || f.videos
                            .iter()
                            .any(|v| v.title.to_lowercase().contains(&query))
                }
            })
            .collect();

        if st.folders.is_empty() {
            ui.home_scroll.set_visible(false);
            ui.home_empty_box.set_visible(true);
            ui.home_subtitle
                .set_text("Tambahkan folder video di Pengaturan atau tombol + Tambah Folder");
            return;
        }

        ui.home_scroll.set_visible(true);
        ui.home_empty_box.set_visible(false);
        ui.home_subtitle.set_text(&format!(
            "{} folder ditemukan ({} total video)",
            matching.len(),
            matching.iter().map(|(_, f)| f.videos.len()).sum::<usize>()
        ));

        for (folder_idx, folder) in matching {
            let custom_thumb = st.config.get_folder_thumbnail(&folder.path).cloned();
            let preview_video = folder.videos.first().map(|v| v.path.clone());
            let badge = format!("{} video", folder.videos.len());
            let (card, thumb_overlay) = build_media_card(
                &folder.name,
                &folder.path.to_string_lossy(),
                &badge,
                preview_video,
                custom_thumb,
                true,
                None,
                thumb_h,
            );
            new_thumbs.push(thumb_overlay.downgrade());

            let ui_c = ui.clone();
            let st_c = state.clone();
            card.connect_clicked(move |_| {
                {
                    let mut st = st_c.borrow_mut();
                    st.active_folder_idx = Some(folder_idx);
                    st.active_page = ActivePage::Folder;
                }
                ui_c.content_stack.set_visible_child_name("folder");
                refresh_folder_grid(&ui_c, &st_c);
            });

            let right_click = gtk4::GestureClick::new();
            right_click.set_button(3);
            let ui_rc = ui.clone();
            let st_rc = state.clone();
            let folder_path = folder.path.clone();
            right_click.connect_released(move |_, _, _, _| {
                pick_and_set_folder_thumbnail(&ui_rc, &st_rc, folder_path.clone());
            });
            card.add_controller(right_click);

            ui.home_flow.insert(&card, -1);
        }
    }
    state.borrow_mut().active_thumbs = new_thumbs;
}

fn refresh_folder_grid(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    clear_flowbox(&ui.folder_flow);
    let win_w = ui.window.width();
    let (cols, thumb_h) = compute_grid_metrics(win_w);
    ui.folder_flow.set_min_children_per_line(cols);
    ui.folder_flow.set_max_children_per_line(cols);

    let mut new_thumbs = Vec::new();
    {
        let st = state.borrow();
        let Some(folder_idx) = st.active_folder_idx else {
            return;
        };
        let Some(folder) = st.folders.get(folder_idx) else {
            return;
        };

        ui.folder_title_label.set_text(&folder.name);
        ui.reset_thumb_btn
            .set_visible(st.config.get_folder_thumbnail(&folder.path).is_some());
        let query = st.search_query.trim().to_lowercase();
        let matching: Vec<(usize, &VideoItem)> = folder
            .videos
            .iter()
            .enumerate()
            .filter(|(_, v)| query.is_empty() || v.title.to_lowercase().contains(&query))
            .collect();

        ui.folder_subtitle_label
            .set_text(&format!("{} video", matching.len()));

        let animate = st.config.enable_animations;
        for (idx, (video_idx, video)) in matching.into_iter().enumerate() {
            let progress = st.config.get_progress(&video.path).cloned();
            let mut subtitle = format_file_size(video.size_bytes);
            if let Some(ref wp) = progress {
                if wp.completed {
                    subtitle = format!("{subtitle}  •  Selesai");
                } else if wp.position >= 5.0 {
                    subtitle = format!("{subtitle}  •  Terakhir {}", format_time(wp.position));
                }
            }
            let ext = video
                .path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("VIDEO")
                .to_uppercase();
            let (card, thumb_overlay) = build_media_card(
                &video.title,
                &subtitle,
                &ext,
                Some(video.path.clone()),
                None,
                false,
                progress.as_ref(),
                thumb_h,
            );
            new_thumbs.push(thumb_overlay.downgrade());

            if animate {
                card.add_css_class("card-enter");
                let card_weak = card.downgrade();
                let delay_ms = 40 + (idx.min(12) as u64) * 55;
                glib::timeout_add_local_once(std::time::Duration::from_millis(delay_ms), move || {
                    if let Some(c) = card_weak.upgrade() {
                        c.remove_css_class("card-enter");
                    }
                });
            }

            let ui_c = ui.clone();
            let st_c = state.clone();
            card.connect_clicked(move |_| {
                request_play_video(&ui_c, &st_c, folder_idx, video_idx);
            });

            attach_video_progress_menu(&card, &ui, &state, video.path.clone());

            ui.folder_flow.insert(&card, -1);
        }
    }
    state.borrow_mut().active_thumbs = new_thumbs;
}

fn build_thumbnail_overlay(
    thumb_source: Option<PathBuf>,
    custom_image: Option<PathBuf>,
    badge: Option<&str>,
    is_folder: bool,
    progress: Option<&WatchProgress>,
) -> gtk4::Overlay {
    let thumb_overlay = gtk4::Overlay::new();
    thumb_overlay.add_css_class("thumb-frame");
    thumb_overlay.set_overflow(gtk4::Overflow::Hidden);
    thumb_overlay.set_hexpand(true);
    thumb_overlay.set_vexpand(true);

    let placeholder = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    placeholder.add_css_class("thumb-placeholder");
    placeholder.set_hexpand(true);
    placeholder.set_vexpand(true);
    let icon = gtk4::Image::from_icon_name(if is_folder {
        "folder-videos-symbolic"
    } else {
        "video-x-generic-symbolic"
    });
    icon.set_pixel_size(40);
    icon.set_valign(gtk4::Align::Center);
    icon.set_halign(gtk4::Align::Center);
    icon.set_vexpand(true);
    placeholder.append(&icon);

    let picture = gtk4::Picture::new();
    picture.set_content_fit(gtk4::ContentFit::Cover);
    picture.set_can_shrink(true);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture.set_visible(false);

    thumb_overlay.set_child(Some(&placeholder));
    thumb_overlay.add_overlay(&picture);

    if let Some(badge_text) = badge {
        let badge_lbl = gtk4::Label::new(Some(badge_text));
        badge_lbl.add_css_class("count-badge");
        badge_lbl.set_halign(gtk4::Align::End);
        badge_lbl.set_valign(gtk4::Align::End);
        thumb_overlay.add_overlay(&badge_lbl);
    }

    if let Some(wp) = progress {
        if wp.completed {
            let done_lbl = gtk4::Label::new(Some("✓ Selesai"));
            done_lbl.add_css_class("completed-badge");
            done_lbl.set_halign(gtk4::Align::Start);
            done_lbl.set_valign(gtk4::Align::Start);
            thumb_overlay.add_overlay(&done_lbl);
        } else if wp.duration > 0.0 && wp.position >= 5.0 {
            let bar = gtk4::ProgressBar::new();
            bar.add_css_class("thumb-progress");
            bar.set_fraction((wp.position / wp.duration).clamp(0.02, 1.0));
            bar.set_valign(gtk4::Align::End);
            bar.set_hexpand(true);
            thumb_overlay.add_overlay(&bar);
        }
    }

    if let Some(img_path) = custom_image {
        picture.set_filename(Some(&img_path));
        picture.set_visible(true);
        placeholder.set_visible(false);
    } else if let Some(video_path) = thumb_source {
        let pic_weak = picture.downgrade();
        let placeholder_weak = placeholder.downgrade();
        glib::MainContext::default().spawn_local(async move {
            let res = gio::spawn_blocking(move || thumbnails::ensure_thumbnail(&video_path)).await;
            if let Ok(Some(thumb_path)) = res {
                if let (Some(pic), Some(ph)) = (pic_weak.upgrade(), placeholder_weak.upgrade()) {
                    pic.set_filename(Some(&thumb_path));
                    pic.set_visible(true);
                    ph.set_visible(false);
                }
            }
        });
    }

    thumb_overlay
}

fn build_thumbnail_widget(
    thumb_source: Option<PathBuf>,
    badge: Option<&str>,
    is_folder: bool,
    progress: Option<&WatchProgress>,
) -> gtk4::AspectFrame {
    let aspect = gtk4::AspectFrame::new(0.5, 0.5, 16.0 / 9.0, false);
    aspect.set_hexpand(true);
    let thumb_overlay = build_thumbnail_overlay(thumb_source, None, badge, is_folder, progress);
    aspect.set_child(Some(&thumb_overlay));
    aspect
}

fn build_media_card(
    title: &str,
    subtitle: &str,
    badge: &str,
    thumb_source: Option<PathBuf>,
    custom_image: Option<PathBuf>,
    is_folder: bool,
    progress: Option<&WatchProgress>,
    thumb_height: i32,
) -> (gtk4::Button, gtk4::Overlay) {
    let btn = gtk4::Button::new();
    btn.add_css_class("media-card");
    btn.set_hexpand(true);

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    vbox.set_hexpand(true);
    let thumb = build_thumbnail_overlay(thumb_source, custom_image, Some(badge), is_folder, progress);
    thumb.set_size_request(-1, thumb_height);

    let title_lbl = gtk4::Label::new(Some(title));
    title_lbl.add_css_class("card-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_xalign(0.0);
    title_lbl.set_wrap(true);
    title_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    title_lbl.set_lines(2);
    title_lbl.set_max_width_chars(24);
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let meta_lbl = gtk4::Label::new(Some(subtitle));
    meta_lbl.add_css_class("card-meta");
    meta_lbl.set_halign(gtk4::Align::Start);
    meta_lbl.set_xalign(0.0);
    meta_lbl.set_max_width_chars(28);
    meta_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);

    vbox.append(&thumb);
    vbox.append(&title_lbl);
    vbox.append(&meta_lbl);
    btn.set_child(Some(&vbox));

    (btn, thumb)
}

fn refresh_playlist_sidebar(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    while let Some(child) = ui.playlist_box.first_child() {
        ui.playlist_box.remove(&child);
    }

    let st = state.borrow();
    let Some(folder_idx) = st.active_folder_idx else {
        return;
    };
    let Some(folder) = st.folders.get(folder_idx) else {
        return;
    };
    let active_vid = st.active_video_idx;
    let query = st.search_query.trim().to_lowercase();

    for (video_idx, video) in folder.videos.iter().enumerate() {
        if !query.is_empty() && !video.title.to_lowercase().contains(&query) {
            continue;
        }

        let item_btn = gtk4::Button::new();
        item_btn.add_css_class("playlist-item");
        if Some(video_idx) == active_vid {
            item_btn.add_css_class("playing");
        }

        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);

        let progress = st.config.get_progress(&video.path).cloned();
        let thumb = build_thumbnail_widget(
            Some(video.path.clone()),
            None,
            false,
            progress.as_ref(),
        );
        thumb.set_hexpand(false);
        thumb.set_size_request(152, 86);

        let info_vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        info_vbox.set_hexpand(true);
        info_vbox.set_valign(gtk4::Align::Center);

        let title_lbl = gtk4::Label::new(Some(&video.title));
        title_lbl.add_css_class("card-title");
        title_lbl.set_halign(gtk4::Align::Start);
        title_lbl.set_xalign(0.0);
        title_lbl.set_wrap(true);
        title_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        title_lbl.set_lines(3);
        title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        let mut meta_text = format_file_size(video.size_bytes);
        if let Some(ref wp) = progress {
            if wp.completed {
                meta_text = format!("{meta_text} • Selesai");
            } else if wp.position >= 5.0 {
                meta_text = format!("{meta_text} • {}", format_time(wp.position));
            }
        }
        let meta_lbl = gtk4::Label::new(Some(&meta_text));
        meta_lbl.add_css_class("card-meta");
        meta_lbl.set_halign(gtk4::Align::Start);

        info_vbox.append(&title_lbl);
        info_vbox.append(&meta_lbl);

        row.append(&thumb);
        row.append(&info_vbox);
        item_btn.set_child(Some(&row));

        let ui_c = ui.clone();
        let st_c = state.clone();
        item_btn.connect_clicked(move |_| {
            request_play_video(&ui_c, &st_c, folder_idx, video_idx);
        });

        attach_video_progress_menu(&item_btn, ui, state, video.path.clone());

        ui.playlist_box.append(&item_btn);
    }
}

fn refresh_settings_list(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    while let Some(child) = ui.settings_folders_box.first_child() {
        ui.settings_folders_box.remove(&child);
    }

    let folders = state.borrow().config.library_folders.clone();
    if folders.is_empty() {
        let empty = gtk4::Label::new(Some("Belum ada folder sumber video yang ditambahkan."));
        empty.add_css_class("card-meta");
        empty.set_halign(gtk4::Align::Start);
        ui.settings_folders_box.append(&empty);
        return;
    }

    for folder in folders {
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        row.add_css_class("folder-row");

        let path_lbl = gtk4::Label::new(Some(&folder.to_string_lossy()));
        path_lbl.set_hexpand(true);
        path_lbl.set_halign(gtk4::Align::Start);
        path_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);

        let remove_btn = gtk4::Button::with_label("Hapus");
        remove_btn.add_css_class("danger-outline-btn");

        let ui_c = ui.clone();
        let st_c = state.clone();
        let folder_clone = folder.clone();
        remove_btn.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                st.config.remove_folder(&folder_clone);
                st.rescan();
            }
            refresh_settings_list(&ui_c, &st_c);
            refresh_home_grid(&ui_c, &st_c);
        });

        row.append(&path_lbl);
        row.append(&remove_btn);
        ui.settings_folders_box.append(&row);
    }
}

fn pick_and_set_folder_thumbnail(
    ui: &Rc<UiRefs>,
    state: &Rc<RefCell<AppState>>,
    folder_path: PathBuf,
) {
    let filter = gtk4::FileFilter::new();
    filter.set_name(Some("Gambar (PNG, JPG, WebP)"));
    filter.add_mime_type("image/png");
    filter.add_mime_type("image/jpeg");
    filter.add_mime_type("image/webp");

    let filters = gio::ListStore::new::<gtk4::FileFilter>();
    filters.append(&filter);

    let dialog = gtk4::FileDialog::builder()
        .title("Pilih Gambar Thumbnail Folder")
        .filters(&filters)
        .modal(true)
        .build();

    let ui_c = ui.clone();
    let st_c = state.clone();
    dialog.open(Some(&ui.window), gio::Cancellable::NONE, move |res| {
        if let Ok(file) = res {
            if let Some(img_path) = file.path() {
                let ui_saved = ui_c.clone();
                let st_saved = st_c.clone();
                let folder_for_save = folder_path.clone();
                cropper::open_crop_dialog(
                    &ui_c.window,
                    &img_path,
                    folder_path.clone(),
                    move |cropped_path| {
                        st_saved
                            .borrow_mut()
                            .config
                            .set_folder_thumbnail(&folder_for_save, cropped_path);
                        ui_saved.reset_thumb_btn.set_visible(true);
                        refresh_home_grid(&ui_saved, &st_saved);
                    },
                );
            }
        }
    });
}

fn pick_and_add_folder(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    let dialog = gtk4::FileDialog::builder()
        .title("Pilih Folder Video")
        .modal(true)
        .build();

    let ui_c = ui.clone();
    let st_c = state.clone();
    dialog.select_folder(Some(&ui.window), gio::Cancellable::NONE, move |res| {
        if let Ok(file) = res {
            if let Some(path) = file.path() {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.add_folder(path);
                    st.rescan();
                }
                refresh_home_grid(&ui_c, &st_c);
                refresh_settings_list(&ui_c, &st_c);
            }
        }
    });
}

fn save_current_progress(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    let path_opt = {
        let st = state.borrow();
        if st.active_page != ActivePage::Player {
            return;
        }
        let (Some(fi), Some(vi)) = (st.active_folder_idx, st.active_video_idx) else {
            return;
        };
        st.folders
            .get(fi)
            .and_then(|f| f.videos.get(vi))
            .map(|v| v.path.clone())
    };

    if let Some(path) = path_opt {
        let dur = ui.player.duration();
        let pos = ui.player.position();
        if dur > 0.0 {
            let mut st = state.borrow_mut();
            st.config.update_progress(&path, pos, dur);
            let _ = st.config.save();
        }
    }
}

fn request_play_video(
    ui: &Rc<UiRefs>,
    state: &Rc<RefCell<AppState>>,
    folder_idx: usize,
    video_idx: usize,
) {
    save_current_progress(ui, state);

    let saved_pos = {
        let st = state.borrow();
        st.folders
            .get(folder_idx)
            .and_then(|f| f.videos.get(video_idx))
            .and_then(|v| st.config.get_progress(&v.path))
            .and_then(|wp| {
                if !wp.completed && wp.position >= 5.0 {
                    Some(wp.position)
                } else {
                    None
                }
            })
    };

    if let Some(pos) = saved_pos {
        state.borrow_mut().pending_resume = Some((folder_idx, video_idx, pos));
        let time_str = format_time(pos);
        ui.resume_subtitle.set_text(&format!(
            "Video ini terakhir ditonton sampai menit {time_str}. Lanjutkan dari posisi tersebut atau mulai dari awal?"
        ));
        ui.resume_continue_btn
            .set_label(&format!("Lanjutkan ({time_str})"));
        ui.resume_modal.set_visible(true);
    } else {
        start_video(ui, state, folder_idx, video_idx, None);
    }
}

fn attach_video_progress_menu(
    target: &gtk4::Button,
    ui: &Rc<UiRefs>,
    state: &Rc<RefCell<AppState>>,
    video_path: PathBuf,
) {
    let popover = gtk4::Popover::new();
    popover.set_parent(target);
    let menu_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    menu_box.set_margin_top(6);
    menu_box.set_margin_bottom(6);
    menu_box.set_margin_start(6);
    menu_box.set_margin_end(6);

    let done_btn = gtk4::Button::with_label("✓ Tandai Selesai");
    done_btn.add_css_class("back-btn");

    let reset_btn = gtk4::Button::with_label("↺ Reset Progres");
    reset_btn.add_css_class("danger-outline-btn");

    menu_box.append(&done_btn);
    menu_box.append(&reset_btn);
    popover.set_child(Some(&menu_box));

    {
        let pop = popover.clone();
        let ui_c = ui.clone();
        let st_c = state.clone();
        let vp = video_path.clone();
        done_btn.connect_clicked(move |_| {
            pop.popdown();
            st_c.borrow_mut().config.mark_completed(&vp);
            let page = st_c.borrow().active_page;
            if page == ActivePage::Folder {
                refresh_folder_grid(&ui_c, &st_c);
            } else if page == ActivePage::Player {
                refresh_playlist_sidebar(&ui_c, &st_c);
            }
        });
    }
    {
        let pop = popover.clone();
        let ui_c = ui.clone();
        let st_c = state.clone();
        let vp = video_path;
        reset_btn.connect_clicked(move |_| {
            pop.popdown();
            st_c.borrow_mut().config.reset_progress(&vp);
            let page = st_c.borrow().active_page;
            if page == ActivePage::Folder {
                refresh_folder_grid(&ui_c, &st_c);
            } else if page == ActivePage::Player {
                refresh_playlist_sidebar(&ui_c, &st_c);
            }
        });
    }

    let right_click = gtk4::GestureClick::new();
    right_click.set_button(3);
    right_click.connect_released(move |_, _, _, _| {
        popover.popup();
    });
    target.add_controller(right_click);
}

fn start_video(
    ui: &Rc<UiRefs>,
    state: &Rc<RefCell<AppState>>,
    folder_idx: usize,
    video_idx: usize,
    seek_to: Option<f64>,
) {
    let (info, speed) = {
        let mut st = state.borrow_mut();
        st.active_folder_idx = Some(folder_idx);
        st.active_video_idx = Some(video_idx);
        st.active_page = ActivePage::Player;
        st.pending_seek = seek_to;
        st.eof_handled = false;
        st.controls_idle_ticks = 0;
        let info = st.folders.get(folder_idx).and_then(|f| {
            f.videos
                .get(video_idx)
                .map(|v| (f.name.clone(), v.clone()))
        });
        (info, st.playback_speed)
    };

    if let Some((folder_name, video)) = info {
        ui.controls_revealer.set_reveal_child(true);
        ui.player_title_label.set_text(&video.title);
        ui.player_meta_label
            .set_text(&format!("{}  •  {}", folder_name, format_file_size(video.size_bytes)));
        ui.content_stack.set_visible_child_name("player");
        refresh_playlist_sidebar(ui, state);
        ui.player.load_file(&video.path, seek_to);
        ui.player.set_speed(speed);
        update_play_pause_icon(ui);
    }
}

fn play_adjacent_video(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>, delta: isize) {
    let next_target = {
        let st = state.borrow();
        let (Some(fi), Some(vi)) = (st.active_folder_idx, st.active_video_idx) else {
            return;
        };
        let Some(folder) = st.folders.get(fi) else {
            return;
        };
        if folder.videos.is_empty() {
            return;
        }
        let len = folder.videos.len() as isize;
        let next = ((vi as isize + delta).rem_euclid(len)) as usize;
        (fi, next)
    };
    request_play_video(ui, state, next_target.0, next_target.1);
}

fn exit_player(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    save_current_progress(ui, state);
    ui.player.stop();
    if state.borrow().is_fullscreen {
        toggle_fullscreen(ui, state);
    }
    state.borrow_mut().active_page = ActivePage::Folder;
    ui.content_stack.set_visible_child_name("folder");
    refresh_folder_grid(ui, state);
}

fn toggle_fullscreen(ui: &Rc<UiRefs>, state: &Rc<RefCell<AppState>>) {
    let is_fs = ui.window.is_fullscreen();
    if !is_fs {
        state.borrow_mut().was_maximized_before_fs = ui.window.is_maximized();
        ui.window.fullscreen();
    } else {
        ui.window.unfullscreen();
    }
}

fn update_play_pause_icon(ui: &Rc<UiRefs>) {
    let paused = ui.player.is_paused();
    ui.play_pause_btn.set_icon_name(if paused {
        "media-playback-start-symbolic"
    } else {
        "media-playback-pause-symbolic"
    });
}

fn update_track_toggle_styles(ui: &Rc<UiRefs>) {
    if ui.player.is_sub_active() {
        ui.sub_btn.add_css_class("active-toggle");
    } else {
        ui.sub_btn.remove_css_class("active-toggle");
    }
    if ui.player.is_audio_active() {
        ui.audio_btn.add_css_class("active-toggle");
    } else {
        ui.audio_btn.remove_css_class("active-toggle");
    }
}

fn format_time(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
