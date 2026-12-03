use crate::config::thumbnail_cache_dir;
use gtk4::cairo;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const PREVIEW_W: f64 = 560.0;
const PREVIEW_H: f64 = 315.0; // exact 16:9
const OUTPUT_W: i32 = 960;
const OUTPUT_H: i32 = 540; // exact 16:9

struct CropState {
    pixbuf: Pixbuf,
    zoom: f64,
    offset_x: f64, // normalized offset in preview pixels from center
    offset_y: f64,
    drag_start_x: f64,
    drag_start_y: f64,
}

impl CropState {
    fn new(pixbuf: Pixbuf) -> Self {
        Self {
            pixbuf,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
        }
    }

    fn base_scale(&self, target_w: f64, target_h: f64) -> f64 {
        let iw = self.pixbuf.width() as f64;
        let ih = self.pixbuf.height() as f64;
        (target_w / iw).max(target_h / ih) * self.zoom
    }

    fn clamp_offsets(&mut self) {
        let scale = self.base_scale(PREVIEW_W, PREVIEW_H);
        let draw_w = self.pixbuf.width() as f64 * scale;
        let draw_h = self.pixbuf.height() as f64 * scale;
        let max_x = ((draw_w - PREVIEW_W) / 2.0).max(0.0);
        let max_y = ((draw_h - PREVIEW_H) / 2.0).max(0.0);
        self.offset_x = self.offset_x.clamp(-max_x, max_x);
        self.offset_y = self.offset_y.clamp(-max_y, max_y);
    }

    fn render_to_file(&self, out_path: &Path) -> Result<(), String> {
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, OUTPUT_W, OUTPUT_H)
            .map_err(|e| e.to_string())?;
        {
            let cr = cairo::Context::new(&surface).map_err(|e| e.to_string())?;
            let out_w = OUTPUT_W as f64;
            let out_h = OUTPUT_H as f64;
            let scale = self.base_scale(out_w, out_h);
            let ratio = out_w / PREVIEW_W;
            let draw_w = self.pixbuf.width() as f64 * scale;
            let draw_h = self.pixbuf.height() as f64 * scale;
            let x = (out_w - draw_w) / 2.0 + self.offset_x * ratio;
            let y = (out_h - draw_h) / 2.0 + self.offset_y * ratio;

            cr.translate(x, y);
            cr.scale(scale, scale);
            cr.set_source_pixbuf(&self.pixbuf, 0.0, 0.0);
            cr.paint().map_err(|e| e.to_string())?;
        }
        surface.flush();
        let out_pixbuf = gtk4::gdk::pixbuf_get_from_surface(&surface, 0, 0, OUTPUT_W, OUTPUT_H)
            .ok_or_else(|| "Gagal mengambil hasil crop".to_string())?;
        out_pixbuf
            .savev(out_path, "png", &[])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn folder_thumb_output_path(folder_path: &Path) -> PathBuf {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in folder_path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    thumbnail_cache_dir()
        .join("folders")
        .join(format!("{hash:016x}.png"))
}

pub fn open_crop_dialog<F>(
    parent: &gtk4::ApplicationWindow,
    image_path: &Path,
    folder_path: PathBuf,
    on_saved: F,
) where
    F: Fn(PathBuf) + 'static,
{
    let Ok(pixbuf) = Pixbuf::from_file(image_path) else {
        return;
    };

    let state = Rc::new(RefCell::new(CropState::new(pixbuf)));

    let dialog = gtk4::Window::builder()
        .title("Sesuaikan Thumbnail Folder (16:9)")
        .transient_for(parent)
        .modal(true)
        .resizable(false)
        .build();
    dialog.add_css_class("app-root");

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    root.set_margin_top(20);
    root.set_margin_bottom(20);
    root.set_margin_start(22);
    root.set_margin_end(22);

    let hint = gtk4::Label::new(Some(
        "Seret gambar untuk mengatur posisi, gunakan zoom untuk menyesuaikan crop 16:9.",
    ));
    hint.add_css_class("section-subtitle");
    hint.set_halign(gtk4::Align::Start);
    root.append(&hint);

    let frame = gtk4::Frame::new(None);
    frame.add_css_class("player-stage");
    frame.set_overflow(gtk4::Overflow::Hidden);

    let area = gtk4::DrawingArea::new();
    area.set_content_width(PREVIEW_W as i32);
    area.set_content_height(PREVIEW_H as i32);

    {
        let st_c = state.clone();
        area.set_draw_func(move |_, cr, w, h| {
            let st = st_c.borrow();
            let wf = w as f64;
            let hf = h as f64;
            let scale = st.base_scale(wf, hf);
            let draw_w = st.pixbuf.width() as f64 * scale;
            let draw_h = st.pixbuf.height() as f64 * scale;
            let x = (wf - draw_w) / 2.0 + st.offset_x;
            let y = (hf - draw_h) / 2.0 + st.offset_y;

            let _ = cr.save();
            cr.translate(x, y);
            cr.scale(scale, scale);
            cr.set_source_pixbuf(&st.pixbuf, 0.0, 0.0);
            let _ = cr.paint();
            let _ = cr.restore();

            // Subtle 16:9 rule-of-thirds guide lines
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.22);
            cr.set_line_width(1.0);
            for i in 1..3 {
                let gx = wf * (i as f64) / 3.0;
                cr.move_to(gx, 0.0);
                cr.line_to(gx, hf);
                let gy = hf * (i as f64) / 3.0;
                cr.move_to(0.0, gy);
                cr.line_to(wf, gy);
            }
            let _ = cr.stroke();
        });
    }

    // Drag to pan
    {
        let st_c = state.clone();
        let area_c = area.clone();
        let drag = gtk4::GestureDrag::new();
        drag.connect_drag_begin(move |_, _, _| {
            let mut st = st_c.borrow_mut();
            st.drag_start_x = st.offset_x;
            st.drag_start_y = st.offset_y;
        });
        let st_c2 = state.clone();
        drag.connect_drag_update(move |_, dx, dy| {
            {
                let mut st = st_c2.borrow_mut();
                st.offset_x = st.drag_start_x + dx;
                st.offset_y = st.drag_start_y + dy;
                st.clamp_offsets();
            }
            area_c.queue_draw();
        });
        area.add_controller(drag);
    }

    frame.set_child(Some(&area));
    root.append(&frame);

    // Zoom row
    let zoom_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    let zoom_lbl = gtk4::Label::new(Some("Zoom"));
    zoom_lbl.add_css_class("card-meta");
    let zoom_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 1.0, 3.5, 0.05);
    zoom_scale.set_draw_value(false);
    zoom_scale.set_hexpand(true);
    zoom_scale.set_value(1.0);

    let reset_btn = gtk4::Button::with_label("Reset Posisi");
    reset_btn.add_css_class("back-btn");

    zoom_row.append(&zoom_lbl);
    zoom_row.append(&zoom_scale);
    zoom_row.append(&reset_btn);
    root.append(&zoom_row);

    // Scroll to zoom on preview
    {
        let zoom_c = zoom_scale.clone();
        let scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
        scroll.connect_scroll(move |_, _, dy| {
            let next = (zoom_c.value() - dy * 0.15).clamp(1.0, 3.5);
            zoom_c.set_value(next);
            gtk4::glib::Propagation::Stop
        });
        area.add_controller(scroll);
    }

    {
        let st_c = state.clone();
        let area_c = area.clone();
        zoom_scale.connect_value_changed(move |scale| {
            {
                let mut st = st_c.borrow_mut();
                st.zoom = scale.value();
                st.clamp_offsets();
            }
            area_c.queue_draw();
        });
    }

    {
        let st_c = state.clone();
        let area_c = area.clone();
        let zoom_c = zoom_scale.clone();
        reset_btn.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                st.zoom = 1.0;
                st.offset_x = 0.0;
                st.offset_y = 0.0;
            }
            zoom_c.set_value(1.0);
            area_c.queue_draw();
        });
    }

    // Bottom Action Buttons
    let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    btn_row.set_halign(gtk4::Align::End);
    btn_row.set_margin_top(4);

    let cancel_btn = gtk4::Button::with_label("Batal");
    cancel_btn.add_css_class("back-btn");

    let save_btn = gtk4::Button::with_label("Simpan Thumbnail");
    save_btn.add_css_class("primary-crimson-btn");

    btn_row.append(&cancel_btn);
    btn_row.append(&save_btn);
    root.append(&btn_row);

    {
        let dlg = dialog.clone();
        cancel_btn.connect_clicked(move |_| {
            dlg.close();
        });
    }

    {
        let dlg = dialog.clone();
        let st_c = state.clone();
        save_btn.connect_clicked(move |_| {
            let out_path = folder_thumb_output_path(&folder_path);
            if st_c.borrow().render_to_file(&out_path).is_ok() {
                on_saved(out_path);
            }
            dlg.close();
        });
    }

    dialog.set_child(Some(&root));
    dialog.present();
}
