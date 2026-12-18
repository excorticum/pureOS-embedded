//! Framebuffer driver
//!
//! This driver consumes the framebuffer information provided by the Multiboot2
//! information structure (which itself usually comes from UEFI GOP via GRUB).
//! It provides a minimal, safe API for pixel plotting and screen clearing.

use core::ptr;

/// Pixel format we currently support
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// 32-bit XRGB (0x00RRGGBB) – most common
    XRGB8888,
    /// 32-bit XBGR
    XBGR8888,
    /// Unsupported / unknown
    Unknown,
}

/// Framebuffer description obtained from Multiboot2
#[derive(Debug, Clone, Copy)]
pub struct Framebuffer {
    pub addr: usize,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bpp: u8,
    pub format: PixelFormat,
}

impl Framebuffer {
    /// Create a framebuffer from raw Multiboot2 values
    pub fn new(addr: u64, width: u32, height: u32, pitch: u32, bpp: u8) -> Option<Self> {
        if addr == 0 || width == 0 || height == 0 || pitch == 0 {
            return None;
        }

        // We only support 32 bpp for the prototype
        if bpp != 32 {
            return None;
        }

        Some(Self {
            addr: addr as usize,
            width,
            height,
            pitch,
            bpp,
            format: PixelFormat::XRGB8888, // Assume XRGB for now; can be refined later
        })
    }

    /// Clear the entire screen to a solid color
    ///
    /// # Safety
    /// The caller must guarantee that this framebuffer is still valid and that
    /// no other code is concurrently writing to it.
    pub unsafe fn clear(&self, color: u32) {
        let pixels = (self.pitch / 4) * self.height;
        let ptr = self.addr as *mut u32;

        for i in 0..pixels {
            ptr::write_volatile(ptr.add(i as usize), color);
        }
    }

    /// Plot a single pixel
    ///
    /// Coordinates are silently ignored if they fall outside the screen.
    pub unsafe fn put_pixel(&self, x: u32, y: u32, color: u32) {
        if x >= self.width || y >= self.height {
            return;
        }

        let offset = (y * (self.pitch / 4) + x) as usize;
        let ptr = (self.addr as *mut u32).add(offset);
        ptr::write_volatile(ptr, color);
    }

    /// Fill a rectangle
    pub unsafe fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, color: u32) {
        let x2 = core::cmp::min(x + w, self.width);
        let y2 = core::cmp::min(y + h, self.height);

        for cy in y..y2 {
            for cx in x..x2 {
                self.put_pixel(cx, cy, color);
            }
        }
    }

    /// Draw a very simple 8x8 bitmap character (for early debug)
    /// Currently only supports a tiny subset of ASCII for status messages.
    pub unsafe fn draw_char(&self, x: u32, y: u32, c: u8, color: u32) {
        // Extremely minimal font – just enough for "OK" / "BOOT" debugging
        // In a real system we would embed a proper font.
        let glyph = match c {
            b'O' | b'o' => [
                0b00111100,
                0b01100110,
                0b01100110,
                0b01100110,
                0b01100110,
                0b01100110,
                0b00111100,
                0b00000000,
            ],
            b'K' | b'k' => [
                0b01100110,
                0b01101100,
                0b01111000,
                0b01110000,
                0b01111000,
                0b01101100,
                0b01100110,
                0b00000000,
            ],
            b'B' | b'b' => [
                0b01111100,
                0b01100110,
                0b01100110,
                0b01111100,
                0b01100110,
                0b01100110,
                0b01111100,
                0b00000000,
            ],
            b'T' | b't' => [
                0b01111110,
                0b00011000,
                0b00011000,
                0b00011000,
                0b00011000,
                0b00011000,
                0b00011000,
                0b00000000,
            ],
            _ => [0u8; 8],
        };

        for row in 0..8u32 {
            let bits = glyph[row as usize];
            for col in 0..8u32 {
                if bits & (0x80 >> col) != 0 {
                    self.put_pixel(x + col, y + row, color);
                }
            }
        }
    }

    /// Draw a short ASCII string using the tiny font
    pub unsafe fn draw_string(&self, mut x: u32, y: u32, s: &[u8], color: u32) {
        for &c in s {
            self.draw_char(x, y, c, color);
            x += 9;
        }
    }
}

/// Global framebuffer instance (set once during boot)
static mut FB: Option<Framebuffer> = None;

/// Initialize the global framebuffer from Multiboot2 information
pub unsafe fn init_from_multiboot(info: *const crate::multiboot2::Multiboot2Info) {
    if let Some(raw) = crate::multiboot2::find_framebuffer(info) {
        if let Some(fb) = Framebuffer::new(raw.addr, raw.width, raw.height, raw.pitch, raw.bpp) {
            // Clear to a dark blue so we know graphics are working
            fb.clear(0x001a1a2e);
            // Draw a simple status
            fb.draw_string(20, 20, b"BOOT OK", 0x00e0e0ff);
            FB = Some(fb);
        }
    }
}

/// Get a reference to the global framebuffer (if available)
pub fn get() -> Option<&'static Framebuffer> {
    unsafe { FB.as_ref() }
}
