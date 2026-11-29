//! Horizon / Nintendo 3DS implementation of the Foundation host contracts.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use ctru::services::apt::Apt;
use ctru::services::gfx::{Flush, Gfx, Screen, Swap};
use ctru::services::gspgpu::FramebufferFormat;
use ctru::services::hid::{Hid, KeyPad};

use foundation_runtime::{
    AudioRequest, ButtonState, Capabilities, CapabilityStatus, DisplayDescriptor,
    DisplayFrameOutput, DisplayId, DrawCommand, FrameOutput, InputSnapshot,
    MultiDisplayFrameOutput, MultiDisplayRuntimeHost, PadDirection,
    PlayerInputSnapshot, RgbaImage, RuntimeError, RuntimeHost, TextureId,
    TextureRegistrar,
};

use crate::{
    software::{copy_to_portrait_bgr8, rasterize},
    DISPLAY_BOTTOM, DISPLAY_TOP,
};

const TOP_WIDTH: u32 = 400;
const TOP_HEIGHT: u32 = 240;
const BOTTOM_WIDTH: u32 = 320;
const BOTTOM_HEIGHT: u32 = 240;

/// Foundation host for the original Nintendo 3DS / 2DS family.
///
/// This first slice uses libctru's CPU-accessible BGR8 framebuffers. It is a
/// real pixel renderer for Clear, Rect and Texture commands, not an SDL window
/// or a simulated desktop display. Stereo output and NDSP audio are separate
/// follow-up backends; this host reports those capabilities honestly.
pub struct ThreeDsHost {
    apt: Apt,
    hid: Hid,
    gfx: Gfx,
    started_at: Instant,
    textures: HashMap<TextureId, RgbaImage>,
    next_texture_id: u64,
    displays: [DisplayDescriptor; 2],
}

impl ThreeDsHost {
    /// Initialize Horizon application lifecycle, HID and both CPU-accessible LCD framebuffers.
    pub fn new() -> Result<Self, RuntimeError> {
        let apt = Apt::new().map_err(host_error)?;
        let hid = Hid::new().map_err(host_error)?;
        let gfx = Gfx::with_formats_shared(
            FramebufferFormat::Bgr8,
            FramebufferFormat::Bgr8,
        )
        .map_err(host_error)?;

        let displays = [
            DisplayDescriptor {
                id: DISPLAY_TOP,
                width: TOP_WIDTH,
                height: TOP_HEIGHT,
                touch: false,
                stereoscopic: false,
            },
            DisplayDescriptor {
                id: DISPLAY_BOTTOM,
                width: BOTTOM_WIDTH,
                height: BOTTOM_HEIGHT,
                touch: true,
                stereoscopic: false,
            },
        ];

        Ok(Self {
            apt,
            hid,
            gfx,
            started_at: Instant::now(),
            textures: HashMap::new(),
            next_texture_id: 1,
            displays,
        })
    }

    /// Check the application lifecycle before producing another frame.
    pub fn main_loop(&self) -> bool {
        self.apt.main_loop()
    }

    /// Wait for the LCD vertical blank interval.
    pub fn wait_for_vblank(&self) {
        self.gfx.wait_for_vblank();
    }

    fn button_state(held: KeyPad, down: KeyPad, up: KeyPad, mask: KeyPad) -> ButtonState {
        ButtonState {
            pressed: down.intersects(mask),
            held: held.intersects(mask),
            released: up.intersects(mask),
        }
    }

    fn direction(held: KeyPad) -> PadDirection {
        let up = held.intersects(KeyPad::DPAD_UP | KeyPad::CPAD_UP);
        let down = held.intersects(KeyPad::DPAD_DOWN | KeyPad::CPAD_DOWN);
        let left = held.intersects(KeyPad::DPAD_LEFT | KeyPad::CPAD_LEFT);
        let right = held.intersects(KeyPad::DPAD_RIGHT | KeyPad::CPAD_RIGHT);

        match (up && !down, down && !up, left && !right, right && !left) {
            (true, false, true, false) => PadDirection::UpLeft,
            (true, false, false, true) => PadDirection::UpRight,
            (false, true, true, false) => PadDirection::DownLeft,
            (false, true, false, true) => PadDirection::DownRight,
            (true, false, _, _) => PadDirection::Up,
            (false, true, _, _) => PadDirection::Down,
            (_, _, true, false) => PadDirection::Left,
            (_, _, false, true) => PadDirection::Right,
            _ => PadDirection::Neutral,
        }
    }

    fn player_input(held: KeyPad, down: KeyPad, up: KeyPad) -> PlayerInputSnapshot {
        // StreetChaves' four ordinary attack slots map to A, B, X and Y.
        let keys = [KeyPad::A, KeyPad::B, KeyPad::X, KeyPad::Y];
        let mut snapshot = PlayerInputSnapshot {
            direction: Self::direction(held),
            ..PlayerInputSnapshot::default()
        };

        for (index, key) in keys.into_iter().enumerate() {
            let bit = 1_u32 << index;
            if held.contains(key) {
                snapshot.held_buttons |= bit;
            }
            if down.contains(key) {
                snapshot.pressed_buttons |= bit;
            }
            if up.contains(key) {
                snapshot.released_buttons |= bit;
            }
        }

        snapshot
    }

    fn render_screen<S: Screen + Flush + Swap>(
        screen: &mut S,
        width: u32,
        height: u32,
        commands: &[DrawCommand],
        textures: &HashMap<TextureId, RgbaImage>,
    ) -> Result<(), RuntimeError> {
        let physical_pixels = rasterize(width as usize, height as usize, commands, textures)?;
        let framebuffer = screen.raw_framebuffer();

        // libctru returns a portrait-oriented CPU framebuffer: height x width.
        // Do not retain the raw pointer; ctru-rs explicitly warns that its address
        // may change whenever double buffering swaps.
        if framebuffer.width != height as usize || framebuffer.height != width as usize {
            return Err(RuntimeError::Host(format!(
                "unexpected 3DS framebuffer shape {}x{} for logical display {}x{}",
                framebuffer.width, framebuffer.height, width, height
            )));
        }

        let byte_len = framebuffer
            .width
            .checked_mul(framebuffer.height)
            .and_then(|pixels| pixels.checked_mul(3))
            .ok_or(RuntimeError::InvalidConfig("3DS framebuffer size overflow"))?;

        if framebuffer.ptr.is_null() {
            return Err(RuntimeError::Host("libctru returned a null framebuffer pointer".into()));
        }

        // SAFETY: the mutable Screen borrow owns the framebuffer for this scope;
        // ctru-rs documents the pointer and dimensions, and byte_len is derived
        // from those dimensions for the configured BGR8 format.
        let target = unsafe {
            std::slice::from_raw_parts_mut(framebuffer.ptr, byte_len)
        };
        copy_to_portrait_bgr8(
            &physical_pixels,
            width as usize,
            height as usize,
            target,
        )?;
        drop(framebuffer);

        screen.flush_buffers();
        screen.swap_buffers();
        Ok(())
    }

    fn present_top(&mut self, commands: &[DrawCommand]) -> Result<(), RuntimeError> {
        let mut screen = self.gfx.top_screen.borrow_mut();
        Self::render_screen(
            &mut *screen,
            TOP_WIDTH,
            TOP_HEIGHT,
            commands,
            &self.textures,
        )
    }

    fn present_bottom(&mut self, commands: &[DrawCommand]) -> Result<(), RuntimeError> {
        let mut screen = self.gfx.bottom_screen.borrow_mut();
        Self::render_screen(
            &mut *screen,
            BOTTOM_WIDTH,
            BOTTOM_HEIGHT,
            commands,
            &self.textures,
        )
    }
}

impl RuntimeHost for ThreeDsHost {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            display: CapabilityStatus::Available,
            keyboard: CapabilityStatus::Unavailable,
            pointer: CapabilityStatus::Available,
            gamepad: CapabilityStatus::Available,
            // NDSP playback is deliberately not advertised until the audio backend
            // and user-supplied DSP firmware path are implemented and tested.
            audio: CapabilityStatus::Unavailable,
            storage: CapabilityStatus::Unknown,
        }
    }

    fn now(&self) -> Duration {
        self.started_at.elapsed()
    }

    fn poll_input(&mut self) -> Result<InputSnapshot, RuntimeError> {
        self.hid.scan_input();
        let held = self.hid.keys_held();
        let down = self.hid.keys_down();
        let up = self.hid.keys_up();
        let (touch_x, touch_y) = self.hid.touch_position();

        let direction_keys =
            KeyPad::DPAD_UP | KeyPad::DPAD_DOWN | KeyPad::DPAD_LEFT | KeyPad::DPAD_RIGHT
            | KeyPad::CPAD_UP | KeyPad::CPAD_DOWN | KeyPad::CPAD_LEFT | KeyPad::CPAD_RIGHT;

        Ok(InputSnapshot {
            up: Self::button_state(held, down, up, KeyPad::DPAD_UP | KeyPad::CPAD_UP),
            down: Self::button_state(held, down, up, KeyPad::DPAD_DOWN | KeyPad::CPAD_DOWN),
            left: Self::button_state(held, down, up, KeyPad::DPAD_LEFT | KeyPad::CPAD_LEFT),
            right: Self::button_state(held, down, up, KeyPad::DPAD_RIGHT | KeyPad::CPAD_RIGHT),
            confirm: Self::button_state(held, down, up, KeyPad::A),
            cancel: Self::button_state(held, down, up, KeyPad::B),
            pointer_x: touch_x as i32,
            pointer_y: touch_y as i32,
            pointer_primary: Self::button_state(held, down, up, KeyPad::TOUCH),
            quit_requested: down.contains(KeyPad::START),
            physical_key_pressed: None,
            players: [
                Self::player_input(held, down, up),
                PlayerInputSnapshot::default(),
            ],
        })
    }

    fn present(&mut self, output: &FrameOutput) -> Result<(), RuntimeError> {
        self.present_top(&output.draw_commands)
    }

    fn audio(&mut self, _request: &AudioRequest) -> Result<(), RuntimeError> {
        Err(RuntimeError::Unsupported(
            "Nintendo 3DS NDSP audio backend is not implemented in this slice",
        ))
    }
}

impl MultiDisplayRuntimeHost for ThreeDsHost {
    fn displays(&self) -> &[DisplayDescriptor] {
        &self.displays
    }

    fn present_displays(&mut self, output: &MultiDisplayFrameOutput) -> Result<(), RuntimeError> {
        let mut top_seen = false;
        let mut bottom_seen = false;

        for frame in &output.displays {
            match frame.display {
                DISPLAY_TOP if !top_seen => {
                    top_seen = true;
                    self.present_top(&frame.draw_commands)?;
                }
                DISPLAY_BOTTOM if !bottom_seen => {
                    bottom_seen = true;
                    self.present_bottom(&frame.draw_commands)?;
                }
                DISPLAY_TOP | DISPLAY_BOTTOM => {
                    return Err(RuntimeError::Host(format!(
                        "display {:?} was submitted more than once in one frame",
                        frame.display
                    )));
                }
                unknown => {
                    return Err(RuntimeError::Host(format!(
                        "3DS backend does not expose display ID {:?}",
                        unknown
                    )));
                }
            }
        }

        Ok(())
    }
}

impl TextureRegistrar for ThreeDsHost {
    fn register_texture(&mut self, image: &RgbaImage) -> Result<TextureId, RuntimeError> {
        // Validate/clone before assigning an ID so a bad resource is not registered.
        RgbaImage::new(image.width, image.height, image.pixels.clone())?;
        let id = TextureId(self.next_texture_id);
        self.next_texture_id = self.next_texture_id.saturating_add(1);
        self.textures.insert(id, image.clone());
        Ok(id)
    }
}

fn host_error(error: impl std::fmt::Display) -> RuntimeError {
    RuntimeError::Host(error.to_string())
}
