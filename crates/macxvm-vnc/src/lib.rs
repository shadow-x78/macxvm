// MacXVM - RFB client for QEMU's patched VNC socket (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::io::{self, Read, Write};

use macxvm_window::{Rect, Size};

pub const MAX_NAME: usize = 1024 * 1024;
pub const MAX_RECTS: usize = 4096;
pub const MAX_CUT_TEXT: usize = 16 * 1024 * 1024;

const SEC_NONE: u8 = 1;
const SEC_VNC_AUTH: u8 = 2;
const ENC_RAW: i32 = 0;
const ENC_COPY_RECT: i32 = 1;
const ENC_DESKTOP_SIZE: i32 = -223;

#[derive(Debug, thiserror::Error)]
pub enum VncError {
    #[error("RFB I/O: {0}")]
    Io(#[from] io::Error),
    #[error("RFB protocol: {0}")]
    Protocol(String),
    #[error("unsupported RFB version {0}")]
    Version(String),
    #[error("unsupported security type {0}")]
    Security(u8),
    #[error("the server refused: {0}")]
    Refused(String),
    #[error("unsupported encoding {0}")]
    Encoding(i32),
    #[error("the server announced {width}x{height}, past the bounds")]
    TooLarge { width: u32, height: u32 },
    #[error("a rectangle lies outside the {width}x{height} framebuffer")]
    RectOutside { width: u32, height: u32 },
}

fn bgrx_format() -> [u8; 16] {
    let mut raw = [0u8; 16];
    raw[0] = 32;
    raw[1] = 24;
    raw[3] = 1;
    raw[5] = 255;
    raw[7] = 255;
    raw[9] = 255;
    raw[10] = 16;
    raw[11] = 8;
    raw
}

#[derive(Debug, Clone)]
pub struct Framebuffer {
    size: Size,
    rgba: Vec<u8>,
}

impl Framebuffer {
    fn new(width: u32, height: u32) -> Result<Self, VncError> {
        let size = Size::new(width, height).map_err(|_| VncError::TooLarge { width, height })?;
        Ok(Self {
            size,
            rgba: vec![0; size.pixels() * 4],
        })
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), VncError> {
        let size = Size::new(width, height).map_err(|_| VncError::TooLarge { width, height })?;
        self.size = size;
        self.rgba = vec![0; size.pixels() * 4];
        Ok(())
    }

    fn bounds_check(&self, rect: Rect) -> Result<(), VncError> {
        if rect.x < 0
            || rect.y < 0
            || rect.right() > i64::from(self.size.width)
            || rect.bottom() > i64::from(self.size.height)
        {
            return Err(VncError::RectOutside {
                width: self.size.width,
                height: self.size.height,
            });
        }
        Ok(())
    }

    fn write_bgrx(&mut self, rect: Rect, raw: &[u8]) -> Result<(), VncError> {
        self.bounds_check(rect)?;
        let stride = self.size.width as usize * 4;
        for row in 0..rect.height as usize {
            let dst_y = rect.y as usize + row;
            let src = row * rect.width as usize * 4;
            let dst = dst_y * stride + rect.x as usize * 4;
            for col in 0..rect.width as usize {
                let px = src + col * 4;
                self.rgba[dst + col * 4] = raw[px + 2];
                self.rgba[dst + col * 4 + 1] = raw[px + 1];
                self.rgba[dst + col * 4 + 2] = raw[px];
                self.rgba[dst + col * 4 + 3] = 255;
            }
        }
        Ok(())
    }

    fn copy_rect(&mut self, dst: Rect, src_x: u16, src_y: u16) -> Result<(), VncError> {
        self.bounds_check(dst)?;
        let src = Rect {
            x: i32::from(src_x),
            y: i32::from(src_y),
            width: dst.width,
            height: dst.height,
        };
        self.bounds_check(src)?;
        let stride = self.size.width as usize * 4;
        let mut rows = Vec::with_capacity(dst.height as usize);
        for row in 0..dst.height as usize {
            let start = (src.y as usize + row) * stride + src.x as usize * 4;
            rows.push(self.rgba[start..start + dst.width as usize * 4].to_vec());
        }
        for (row, data) in rows.into_iter().enumerate() {
            let start = (dst.y as usize + row) * stride + dst.x as usize * 4;
            self.rgba[start..start + data.len()].copy_from_slice(&data);
        }
        Ok(())
    }
}

pub struct VncClient<S> {
    stream: S,
    framebuffer: Framebuffer,
}

impl<S: Read + Write> VncClient<S> {
    pub fn new(stream: S) -> Result<Self, VncError> {
        let mut client = Self {
            stream,
            framebuffer: Framebuffer::new(1, 1)?,
        };
        client.handshake()?;
        Ok(client)
    }

    pub fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    #[cfg(test)]
    pub fn inner(&self) -> &S {
        &self.stream
    }

    pub fn request_update(&mut self, incremental: bool) -> Result<(), VncError> {
        let size = self.framebuffer.size;
        let mut msg = [0u8; 10];
        msg[0] = 3;
        msg[1] = u8::from(incremental);
        msg[2..4].copy_from_slice(&0u16.to_be_bytes());
        msg[4..6].copy_from_slice(&0u16.to_be_bytes());
        msg[6..8].copy_from_slice(&(size.width as u16).to_be_bytes());
        msg[8..10].copy_from_slice(&(size.height as u16).to_be_bytes());
        self.stream.write_all(&msg)?;
        Ok(())
    }

    fn handshake(&mut self) -> Result<(), VncError> {
        let mut version = [0u8; 12];
        self.stream.read_exact(&mut version)?;
        let text = String::from_utf8_lossy(&version).to_string();
        if !text.starts_with("RFB ") {
            return Err(VncError::Protocol("not an RFB server".into()));
        }
        let minor = text
            .trim()
            .strip_prefix("RFB 003.")
            .and_then(|s| s.parse::<u32>().ok())
            .ok_or_else(|| VncError::Version(text.clone()))?;

        if minor < 7 {
            return Err(VncError::Version(text.trim().to_string()));
        }

        self.stream.write_all(b"RFB 003.008\n")?;
        let count = read_u8(&mut self.stream)? as usize;
        if count > 32 {
            return Err(VncError::Protocol(format!("{count} security types")));
        }
        let types = read_vec(&mut self.stream, count)?;
        if !types.contains(&SEC_NONE) {
            if types.contains(&SEC_VNC_AUTH) {
                return Err(VncError::Security(SEC_VNC_AUTH));
            }
            return Err(VncError::Security(types.first().copied().unwrap_or(0)));
        }
        self.stream.write_all(&[SEC_NONE])?;

        let result = read_u32(&mut self.stream)?;
        if result != 0 {
            let len = read_u32(&mut self.stream)? as usize;
            if len > MAX_NAME {
                return Err(VncError::Protocol("security reason too long".into()));
            }
            let reason = read_vec(&mut self.stream, len)?;
            return Err(VncError::Refused(String::from_utf8_lossy(&reason).into()));
        }

        self.stream.write_all(&[1])?;

        let width = u16::from_be_bytes(read_array::<2, _>(&mut self.stream)?) as u32;
        let height = u16::from_be_bytes(read_array::<2, _>(&mut self.stream)?) as u32;
        Size::new(width, height).map_err(|_| VncError::TooLarge { width, height })?;
        let _server_format = read_vec(&mut self.stream, 16)?;
        let name_len = read_u32(&mut self.stream)? as usize;
        if name_len > MAX_NAME {
            return Err(VncError::Protocol("server name too long".into()));
        }
        let _name = read_vec(&mut self.stream, name_len)?;
        self.framebuffer.resize(width, height)?;

        let mut set_format = [0u8; 20];
        set_format[0] = 0;
        set_format[4..20].copy_from_slice(&bgrx_format());
        self.stream.write_all(&set_format)?;

        let mut set_encodings = Vec::with_capacity(18);
        set_encodings.extend_from_slice(&[2, 0]);
        set_encodings.extend_from_slice(&3u16.to_be_bytes());
        set_encodings.extend_from_slice(&ENC_RAW.to_be_bytes());
        set_encodings.extend_from_slice(&ENC_COPY_RECT.to_be_bytes());
        set_encodings.extend_from_slice(&ENC_DESKTOP_SIZE.to_be_bytes());
        self.stream.write_all(&set_encodings)?;
        self.request_update(false)?;
        Ok(())
    }

    pub fn read_update(&mut self) -> Result<Vec<Rect>, VncError> {
        loop {
            let kind = read_u8(&mut self.stream)?;
            match kind {
                0 => return self.read_framebuffer_update(),
                1 => {
                    let _padding = read_u8(&mut self.stream)?;
                    let _first = read_u16(&mut self.stream)?;
                    let count = read_u16(&mut self.stream)? as usize;
                    let bytes = count * 6;
                    if bytes > MAX_CUT_TEXT {
                        return Err(VncError::Protocol("colour map too long".into()));
                    }
                    let _ = read_vec(&mut self.stream, bytes)?;
                }
                2 => {}
                3 => {
                    let _padding = read_vec(&mut self.stream, 3)?;
                    let len = read_u32(&mut self.stream)? as usize;
                    if len > MAX_CUT_TEXT {
                        return Err(VncError::Protocol("cut text too long".into()));
                    }
                    let _ = read_vec(&mut self.stream, len)?;
                }
                other => {
                    return Err(VncError::Protocol(format!(
                        "unknown server message {other}"
                    )))
                }
            }
        }
    }

    fn read_framebuffer_update(&mut self) -> Result<Vec<Rect>, VncError> {
        let _padding = read_u8(&mut self.stream)?;
        let count = read_u16(&mut self.stream)? as usize;
        if count > MAX_RECTS {
            return Err(VncError::Protocol(format!("{count} rectangles")));
        }
        let mut changed = Vec::with_capacity(count);
        for _ in 0..count {
            let x = i32::from(read_u16(&mut self.stream)?);
            let y = i32::from(read_u16(&mut self.stream)?);
            let width = u32::from(read_u16(&mut self.stream)?);
            let height = u32::from(read_u16(&mut self.stream)?);
            let encoding = read_i32(&mut self.stream)?;
            let rect = Rect {
                x,
                y,
                width,
                height,
            };
            match encoding {
                ENC_RAW => {
                    self.framebuffer.bounds_check(rect)?;
                    let len = width as usize * height as usize * 4;
                    let raw = read_vec(&mut self.stream, len)?;
                    self.framebuffer.write_bgrx(rect, &raw)?;
                    changed.push(rect);
                }
                ENC_COPY_RECT => {
                    let src_x = read_u16(&mut self.stream)?;
                    let src_y = read_u16(&mut self.stream)?;
                    self.framebuffer.copy_rect(rect, src_x, src_y)?;
                    changed.push(rect);
                }
                ENC_DESKTOP_SIZE => {
                    self.framebuffer.resize(width, height)?;
                }
                other => return Err(VncError::Encoding(other)),
            }
        }
        Ok(changed)
    }
}

#[cfg(unix)]
impl VncClient<std::os::unix::net::UnixStream> {
    pub fn connect_unix(path: &std::path::Path) -> Result<Self, VncError> {
        let stream = std::os::unix::net::UnixStream::connect(path)?;
        Self::new(stream)
    }
}

fn read_u8<R: Read>(r: &mut R) -> Result<u8, VncError> {
    Ok(read_array::<1, _>(r)?[0])
}

fn read_u16<R: Read>(r: &mut R) -> Result<u16, VncError> {
    Ok(u16::from_be_bytes(read_array::<2, _>(r)?))
}

fn read_u32<R: Read>(r: &mut R) -> Result<u32, VncError> {
    Ok(u32::from_be_bytes(read_array::<4, _>(r)?))
}

fn read_i32<R: Read>(r: &mut R) -> Result<i32, VncError> {
    Ok(i32::from_be_bytes(read_array::<4, _>(r)?))
}

fn read_array<const N: usize, R: Read>(r: &mut R) -> Result<[u8; N], VncError> {
    let mut out = [0u8; N];
    r.read_exact(&mut out)?;
    Ok(out)
}

fn read_vec<R: Read>(r: &mut R, len: usize) -> Result<Vec<u8>, VncError> {
    let mut out = vec![0; len];
    r.read_exact(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct Duplex {
        read: Cursor<Vec<u8>>,
        write: Vec<u8>,
    }

    impl Read for Duplex {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.read.read(buf)
        }
    }

    impl Write for Duplex {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.write.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn server_bytes(update: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"RFB 003.008\n");
        out.push(1);
        out.push(SEC_NONE);
        out.extend_from_slice(&0u32.to_be_bytes());
        out.extend_from_slice(&2u16.to_be_bytes());
        out.extend_from_slice(&2u16.to_be_bytes());
        let mut fmt = [0u8; 16];
        fmt[0] = 32;
        fmt[1] = 24;
        fmt[3] = 1;
        out.extend_from_slice(&fmt);
        out.extend_from_slice(&0u32.to_be_bytes());
        out.extend_from_slice(update);
        out
    }

    fn raw_update() -> Vec<u8> {
        let mut out = Vec::new();
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&2u16.to_be_bytes());
        out.extend_from_slice(&2u16.to_be_bytes());
        out.extend_from_slice(&ENC_RAW.to_be_bytes());

        out.extend_from_slice(&[0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0]);
        out
    }

    #[test]
    fn handshake_and_one_raw_update() {
        let stream = Duplex {
            read: Cursor::new(server_bytes(&raw_update())),
            write: Vec::new(),
        };
        let mut client = VncClient::new(stream).unwrap();
        let written = String::from_utf8_lossy(&client.inner().write);
        assert!(written.starts_with("RFB 003.008\n"), "{written:?}");
        assert_eq!(client.framebuffer().size().width, 2);
        let changed = client.read_update().unwrap();
        assert_eq!(changed.len(), 1);
        let rgba = client.framebuffer().rgba();
        assert_eq!(&rgba[0..4], &[255, 0, 0, 255]);
        assert_eq!(&rgba[4..8], &[0, 255, 0, 255]);
    }

    #[test]
    fn a_rectangle_outside_the_framebuffer_is_refused_before_reading_pixels() {
        let mut update = Vec::new();
        update.push(0);
        update.push(0);
        update.extend_from_slice(&1u16.to_be_bytes());
        update.extend_from_slice(&0u16.to_be_bytes());
        update.extend_from_slice(&0u16.to_be_bytes());
        update.extend_from_slice(&100u16.to_be_bytes());
        update.extend_from_slice(&100u16.to_be_bytes());
        update.extend_from_slice(&ENC_RAW.to_be_bytes());
        let stream = Duplex {
            read: Cursor::new(server_bytes(&update)),
            write: Vec::new(),
        };
        let mut client = VncClient::new(stream).unwrap();
        assert!(matches!(
            client.read_update(),
            Err(VncError::RectOutside { .. })
        ));
    }

    #[test]
    fn an_unknown_encoding_stops_the_stream() {
        let mut update = Vec::new();
        update.push(0);
        update.push(0);
        update.extend_from_slice(&1u16.to_be_bytes());
        update.extend_from_slice(&0u16.to_be_bytes());
        update.extend_from_slice(&0u16.to_be_bytes());
        update.extend_from_slice(&1u16.to_be_bytes());
        update.extend_from_slice(&1u16.to_be_bytes());
        update.extend_from_slice(&99i32.to_be_bytes());
        let stream = Duplex {
            read: Cursor::new(server_bytes(&update)),
            write: Vec::new(),
        };
        let mut client = VncClient::new(stream).unwrap();
        assert!(matches!(client.read_update(), Err(VncError::Encoding(99))));
    }

    #[test]
    fn bgrx_conversion_is_correct() {
        let mut fb = Framebuffer::new(2, 2).unwrap();
        let raw = [0u8, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0];
        fb.write_bgrx(
            Rect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            },
            &raw,
        )
        .unwrap();
        assert_eq!(&fb.rgba()[0..4], &[255, 0, 0, 255]);
        assert_eq!(&fb.rgba()[4..8], &[0, 255, 0, 255]);
    }
}
