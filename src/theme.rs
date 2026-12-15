pub const APP_CSS: &str = r#"
window, .app-root {
    background-color: #0D0D10;
    color: #F4F4F6;
    font-family: "Inter", "Cantarell", "Segoe UI", "Sans", sans-serif;
}

headerbar {
    background-color: #0D0D10;
    background-image: none;
    color: #F4F4F6;
    border-bottom: 1px solid #1E1A20;
    box-shadow: none;
    min-height: 36px;
}

headerbar windowcontrols button {
    color: #E4E4EA;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    border-radius: 6px;
    min-width: 28px;
    min-height: 28px;
}

headerbar windowcontrols button:hover {
    background-color: rgba(255, 255, 255, 0.14);
}

headerbar windowcontrols button.close:hover {
    background-color: #C82333;
    color: #FFFFFF;
}

/* Top Crimson/Maroon Header */
.top-header {
    background: linear-gradient(135deg, #560B19 0%, #8B152A 55%, #650D1D 100%);
    border-bottom: 1px solid rgba(255, 110, 130, 0.22);
    padding: 12px 24px;
    min-height: 64px;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.45);
}

.hamburger-btn {
    background-color: #FFFFFF;
    background-image: none;
    border: 1.5px solid #FFFFFF;
    border-radius: 10px;
    color: #6B1020;
    min-width: 40px;
    min-height: 40px;
    padding: 0;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.22);
    transition: all 150ms ease;
}

.hamburger-btn:hover {
    background-color: #F4E6E9;
    border-color: #F4E6E9;
}

.hamburger-line {
    background-color: #6B1020;
    border-radius: 999px;
    min-width: 18px;
    min-height: 2px;
}

/* Pill Search Bar */
.search-pill {
    background-color: #141216;
    border: 1.5px solid rgba(255, 255, 255, 0.22);
    border-radius: 999px;
    padding: 4px 5px 4px 20px;
    min-height: 44px;
    transition: border-color 150ms ease;
}

.search-pill:focus-within {
    border-color: #FF5A75;
    box-shadow: 0 0 0 2px rgba(200, 35, 51, 0.28);
}

.search-entry,
.search-entry:focus,
.search-entry:focus-within {
    background: transparent;
    border: none;
    box-shadow: none;
    outline: none;
    outline-width: 0;
    color: #F4F4F6;
    font-size: 14px;
    min-width: 180px;
}

.search-btn {
    background: linear-gradient(135deg, #C82333 0%, #9E1627 100%);
    color: #FFFFFF;
    border: none;
    border-radius: 999px;
    min-width: 54px;
    min-height: 38px;
    padding: 0 16px;
    transition: all 150ms ease;
}

.search-btn:hover {
    background: linear-gradient(135deg, #DC2F40 0%, #B31B2E 100%);
}

/* Header Action Buttons */
.header-action-btn {
    background-color: #FFFFFF;
    background-image: none;
    border: 1.5px solid #FFFFFF;
    border-radius: 10px;
    color: #6B1020;
    padding: 6px 14px;
    min-height: 36px;
    font-weight: 700;
    font-size: 13px;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.22);
    transition: all 150ms ease;
}

.header-action-btn:hover {
    background-color: #F4E6E9;
    border-color: #F4E6E9;
}

/* Section Title & Subheader */
.section-title {
    font-size: 20px;
    font-weight: 700;
    color: #F5F5F7;
}

.player-video-title {
    font-size: 22px;
    font-weight: 700;
    color: #F6F6F8;
}

.section-subtitle {
    font-size: 13px;
    color: #9A9AA6;
}

.back-btn {
    background-color: #1A171C;
    background-image: none;
    border: 1px solid #352128;
    border-radius: 10px;
    color: #F4F4F6;
    padding: 7px 14px;
    font-weight: 600;
    font-size: 13px;
}

.back-btn:hover {
    background-color: #6B1222;
    border-color: #B91C3B;
}

.navbar-accent-btn {
    background: linear-gradient(135deg, #560B19 0%, #8B152A 55%, #650D1D 100%);
    border: 1px solid rgba(255, 110, 130, 0.35);
    border-radius: 10px;
    color: #FFFFFF;
    padding: 7px 16px;
    font-weight: 600;
    font-size: 13px;
    transition: all 150ms ease;
}

.navbar-accent-btn:hover {
    background: linear-gradient(135deg, #6E1022 0%, #A61B33 55%, #7E1226 100%);
    border-color: rgba(255, 130, 150, 0.65);
}

/* Grid Cards (Folder & Video) */
.media-card {
    background-color: #121216;
    background-image: none;
    border: 1px solid #22222B;
    box-shadow: none;
    border-radius: 14px;
    padding: 8px;
    opacity: 1;
    transform: translateY(0px);
    transition: opacity 420ms ease-out, transform 420ms cubic-bezier(0.22, 1, 0.36, 1), background-color 160ms ease, border-color 160ms ease, box-shadow 160ms ease;
}

.media-card.card-enter {
    opacity: 0;
    transform: translateY(24px);
}

.media-card:hover {
    background-color: #181418;
    border-color: #B91C3B;
    box-shadow: 0 8px 24px rgba(185, 28, 59, 0.18);
}

.thumb-frame {
    background-color: #1F1B20;
    border-radius: 10px;
}

.thumb-placeholder {
    background: linear-gradient(145deg, #25151B 0%, #161419 100%);
    border-radius: 10px;
    color: #B91C3B;
}

.count-badge {
    background-color: rgba(13, 13, 16, 0.84);
    border: 1px solid rgba(200, 35, 51, 0.55);
    color: #F8E8EC;
    border-radius: 999px;
    padding: 3px 10px;
    font-size: 11px;
    font-weight: 600;
    margin: 8px;
}

.completed-badge {
    background-color: rgba(18, 92, 52, 0.90);
    border: 1px solid rgba(72, 210, 130, 0.65);
    color: #E8FFF1;
    border-radius: 999px;
    padding: 3px 10px;
    font-size: 11px;
    font-weight: 700;
    margin: 8px;
}

.thumb-progress {
    min-height: 4px;
    border-radius: 0;
}

.thumb-progress trough {
    background-color: rgba(255, 255, 255, 0.20);
    min-height: 4px;
    border-radius: 0;
}

.thumb-progress progress {
    background-color: #E0243C;
    min-height: 4px;
    border-radius: 0;
}

.resume-modal-card {
    background-color: #161216;
    border: 1.5px solid #B91C3B;
    border-radius: 16px;
    padding: 24px 28px;
    min-width: 380px;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.78);
}

.card-title {
    font-size: 15px;
    font-weight: 600;
    color: #F2F2F5;
    margin-top: 6px;
}

.card-meta {
    font-size: 12px;
    color: #8E8E9B;
}

/* Slide-over Sidebar Drawer */
.drawer-backdrop {
    background-color: rgba(6, 6, 9, 0.62);
    opacity: 0;
    transition: opacity 280ms ease;
}

.drawer-backdrop.open {
    opacity: 1;
}

.drawer-panel {
    background: linear-gradient(180deg, #4C0A17 0%, #26080F 50%, #15080C 100%);
    border-right: 1px solid rgba(220, 50, 75, 0.35);
    padding: 20px 16px;
    min-width: 260px;
    box-shadow: 8px 0 32px rgba(0, 0, 0, 0.65);
}

.drawer-brand {
    font-size: 18px;
    font-weight: 800;
    color: #FFFFFF;
    letter-spacing: 0.4px;
}

.drawer-nav-btn {
    background: transparent;
    background-image: none;
    box-shadow: none;
    border: 1px solid transparent;
    border-radius: 10px;
    color: #EADEE1;
    padding: 11px 14px;
    font-size: 15px;
    font-weight: 600;
}

.drawer-nav-btn:hover {
    background-color: rgba(255, 255, 255, 0.10);
    color: #FFFFFF;
}

.drawer-nav-btn.active {
    background-color: rgba(200, 35, 51, 0.45);
    border-color: rgba(255, 110, 130, 0.45);
    color: #FFFFFF;
}

/* Settings Panel */
.settings-card {
    background-color: #16161B;
    border: 1px solid #28242C;
    border-radius: 14px;
    padding: 18px 20px;
}

.folder-row {
    background-color: #1E1A20;
    border: 1px solid #2F262C;
    border-radius: 10px;
    padding: 10px 14px;
}

.primary-crimson-btn {
    background: linear-gradient(135deg, #C82333 0%, #8E1528 100%);
    color: #FFFFFF;
    border: none;
    border-radius: 10px;
    padding: 8px 16px;
    font-weight: 600;
}

.primary-crimson-btn:hover {
    background: linear-gradient(135deg, #DF2D3E 0%, #A61B31 100%);
}

.danger-outline-btn {
    background: transparent;
    background-image: none;
    box-shadow: none;
    border: 1px solid rgba(220, 53, 69, 0.55);
    color: #FF7B89;
    border-radius: 8px;
    padding: 5px 12px;
}

.danger-outline-btn:hover {
    background-color: rgba(220, 53, 69, 0.18);
}

switch:checked {
    background-color: #C82333;
    background-image: none;
}

/* Watch / Video Player View */
.player-stage {
    background-color: #050507;
    border-radius: 16px;
    border: 1px solid #261B20;
    opacity: 1;
    transition: opacity 220ms ease-out;
}

.player-stage.fs-fade {
    opacity: 0.25;
}

.player-controls {
    background: linear-gradient(0deg, rgba(16, 8, 11, 0.94) 0%, rgba(16, 8, 11, 0.72) 70%, rgba(16, 8, 11, 0.0) 100%);
    padding: 18px 20px 14px 20px;
}

.player-btn {
    background-color: rgba(20, 16, 20, 0.78);
    background-image: none;
    box-shadow: none;
    border: 1px solid rgba(255, 255, 255, 0.22);
    border-radius: 10px;
    color: #FFFFFF;
    min-width: 38px;
    min-height: 36px;
    padding: 4px 10px;
}

.player-btn:hover {
    background-color: rgba(200, 35, 51, 0.65);
    border-color: #FF5A75;
}

.player-btn.active-toggle {
    background: linear-gradient(135deg, #C82333 0%, #8E1528 100%);
    border-color: #FF5A75;
    color: #FFFFFF;
}

.player-play-btn {
    background: linear-gradient(135deg, #C82333 0%, #8E1528 100%);
    border: none;
    border-radius: 999px;
    color: #FFFFFF;
    min-width: 44px;
    min-height: 44px;
}

.player-play-btn:hover {
    background: linear-gradient(135deg, #E02E40 0%, #A81B32 100%);
}

/* Right-side Playlist Items in Watch View */
.playlist-item {
    background-color: #141418;
    background-image: none;
    box-shadow: none;
    border: 1px solid #24242D;
    border-radius: 12px;
    padding: 8px;
    transition: all 140ms ease;
}

.playlist-item:hover {
    background-color: #1D161A;
    border-color: #9E1B32;
}

.playlist-item.playing {
    background-color: #241218;
    border-color: #D92644;
    box-shadow: 0 0 0 1px rgba(217, 38, 68, 0.35);
}

scale trough {
    background-color: rgba(255, 255, 255, 0.18);
    border-radius: 999px;
    min-height: 6px;
}

scale highlight {
    background-color: #D92644;
    border-radius: 999px;
}

scale slider {
    background-color: #FFFFFF;
    border: 2px solid #D92644;
    border-radius: 999px;
    min-width: 14px;
    min-height: 14px;
}
"#;
