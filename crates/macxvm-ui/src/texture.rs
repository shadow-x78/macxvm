// MacXVM - RGBA to GTK textures (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use gtk4::{gdk, glib};

pub(crate) fn rgba_texture(rgba: &[u8], width: u32, height: u32) -> gdk::MemoryTexture {
    let bytes = glib::Bytes::from(rgba);
    gdk::MemoryTexture::new(
        width as i32,
        height as i32,
        gdk::MemoryFormat::R8g8b8a8,
        &bytes,
        width as usize * 4,
    )
}
