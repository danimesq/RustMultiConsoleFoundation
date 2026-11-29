//! Horizon / Nintendo 3DS implementation of the Foundation host contracts.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ctru::linear::{LinearAllocation, LinearAllocator};
use ctru::services::apt::Apt;
use ctru::services::gfx::{Flush, Gfx, Screen, Swap};
use ctru::services::gspgpu::FramebufferFormat;
use ctru::services::hid::{Hid, KeyPad};
use ctru::services::ndsp::{
    wave::{Status as WaveStatus, Wave},
    AudioFormat, AudioMix, InterpolationType, Ndsp, OutputMode,
};
use ctru::services::romfs::RomFS;

use foundation_runtime::{
    audio::{generate_beep_pcm, MIXER_CHANNELS, MIXER_RATE_HZ},
    AudioClipId, AudioClipRegistrar, AudioRequest, ButtonState, Capabilities, CapabilityStatus,
    DisplayDescriptor, DisplayFrameOutput, DisplayId, DrawCommand, FrameOutput, InputSnapshot,
    MultiDisplayFrameOutput, MultiDisplayRuntimeHost, PadDirection, PlayerInputSnapshot, RgbaImage,
    RuntimeError, RuntimeHost, TextureId, TextureRegistrar,
};

use crate::{
    software::{copy_to_portrait_bgr8, rasterize},
    DISPLAY_BOTTOM, DISPLAY_TOP,
};

const TOP_WIDTH: u32 = 400;
const TOP_HEIGHT: u32 = 240;
const BOTTOM_WIDTH: u32 = 320;
const BOTTOM_HEIGHT: u32 = 240;
const NDSP_CHANNELS: u8 = 24;

/// Buffer allocated in the 3DS LINEAR memory pool so the DSP can read it directly.
struct LinearPcmBuffer(Vec<[i16; 2], LinearAllocator>);

impl AsRef<[u8]> for LinearPcmBuffer {
    fn as_ref(&self) -> &[u8] {
        let byte_len = self.0.len() * std::mem::size_of::<[i16; 2]>();
        // SAFETY: the vector contains initialized contiguous [i16; 2] frames; the
        // byte view is read-only and has exactly the allocation's initialized length.
        unsafe { std::slice::from_raw_parts(self.0.as_ptr().cast::<u8>(), byte_len) }
    }
}

// SAFETY: the inner Vec is constructed exclusively with LinearAllocator below.
unsafe impl LinearAllocation for LinearPcmBuffer {}

type DspWave = Wave<LinearPcmBuffer>;

struct ActiveWave {
    channel_id: u8,
    clip: Option<AudioClipId>,
    wave: DspWave,
}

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
    // WAV samples are decoded once to Foundation's canonical 44.1 kHz S16 stereo.
    audio_clips: HashMap<AudioClipId, Arc<[i16]>>,
    next_audio_clip_id: u64,
    // Keep each Wave alive until NDSP reports that its LINEAR buffer is no longer used.
    active_waves: Vec<ActiveWave>,
    // Keep the RomFS mount alive for the entire application lifetime.
    romfs: Option<RomFS>,
    romfs_error: Option<String>,
    ndsp: Option<Ndsp>,
    ndsp_error: Option<String>,
}

impl ThreeDsHost {
    /// Initialize Horizon application lifecycle, HID and both CPU-accessible LCD framebuffers.
    pub fn new() -> Result<Self, RuntimeError> {
        let apt = Apt::new().map_err(host_error)?;
        let hid = Hid::new().map_err(host_error)?;
        let gfx = Gfx::with_formats_shared(FramebufferFormat::Bgr8, FramebufferFormat::Bgr8)
            .map_err(host_error)?;

        // NDSP requires the user-dumped DSP firmware at sdmc:/3ds/dspfirm.cdc.
        // Keep the graphics/game host alive when it is missing, and report audio
        // as unavailable instead of aborting the whole application.
        // RomFS is optional for generic Foundation consumers. A game that bundles
        // assets can read them through `romfs:/`; without an archive, SD-card and
        // fallback paths remain available.
        let (romfs, romfs_error) = match RomFS::new() {
            Ok(mount) => (Some(mount), None),
            Err(error) => (None, Some(error.to_string())),
        };

        let (ndsp, ndsp_error) = match Ndsp::new() {
            Ok(mut device) => {
                device.set_output_mode(OutputMode::Stereo);
                (Some(device), None)
            }
            Err(error) => (None, Some(error.to_string())),
        };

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
            romfs,
            romfs_error,
            textures: HashMap::new(),
            next_texture_id: 1,
            displays,
            audio_clips: HashMap::new(),
            next_audio_clip_id: 1,
            active_waves: Vec::new(),
            ndsp,
            ndsp_error,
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

    /// Diagnostic returned when NDSP could not be initialized (usually missing DSP firmware).
    pub fn audio_initialization_error(&self) -> Option<&str> {
        self.ndsp_error.as_deref()
    }

    /// Whether the application's bundled read-only filesystem was mounted.
    pub fn romfs_is_mounted(&self) -> bool {
        self.romfs.is_some()
    }

    /// Diagnostic returned when the optional bundled RomFS could not be mounted.
    pub fn romfs_initialization_error(&self) -> Option<&str> {
        self.romfs_error.as_deref()
    }

    fn require_ndsp(&self) -> Result<&Ndsp, RuntimeError> {
        self.ndsp.as_ref().ok_or_else(|| {
            RuntimeError::Host(
                self.ndsp_error
                    .clone()
                    .unwrap_or_else(|| "Nintendo 3DS NDSP service is unavailable".to_owned()),
            )
        })
    }

    fn reap_completed_waves(&mut self) {
        let Some(ndsp) = self.ndsp.as_ref() else {
            self.active_waves.clear();
            return;
        };

        let mut index = 0;
        while index < self.active_waves.len() {
            if self.active_waves[index].wave.status() == WaveStatus::Done {
                let channel_id = self.active_waves[index].channel_id;
                if let Ok(mut channel) = ndsp.channel(channel_id) {
                    channel.clear_queue();
                }
                self.active_waves.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn stop_clip(&mut self, clip: AudioClipId) -> Result<(), RuntimeError> {
        let Some(ndsp) = self.ndsp.as_ref() else {
            return Err(RuntimeError::Host(self.ndsp_error.clone().unwrap_or_else(
                || "Nintendo 3DS NDSP service is unavailable".to_owned(),
            )));
        };

        // Borrow the disjoint NDSP and active-wave fields separately. ctru-rs
        // requires the wave to remain alive until its queue has been cleared.
        let mut index = 0;
        while index < self.active_waves.len() {
            if self.active_waves[index].clip == Some(clip) {
                let channel_id = self.active_waves[index].channel_id;
                ndsp.channel(channel_id).map_err(host_error)?.clear_queue();
                drop(self.active_waves.remove(index));
            } else {
                index += 1;
            }
        }
        Ok(())
    }

    fn stop_all_audio(&mut self) -> Result<(), RuntimeError> {
        let Some(ndsp) = self.ndsp.as_ref() else {
            return Err(RuntimeError::Host(self.ndsp_error.clone().unwrap_or_else(
                || "Nintendo 3DS NDSP service is unavailable".to_owned(),
            )));
        };
        for channel_id in 0..NDSP_CHANNELS {
            ndsp.channel(channel_id).map_err(host_error)?.clear_queue();
        }
        self.active_waves.clear();
        Ok(())
    }

    fn play_pcm(
        &mut self,
        clip: Option<AudioClipId>,
        pcm: Arc<[i16]>,
        looped: bool,
    ) -> Result<(), RuntimeError> {
        if pcm.len() < MIXER_CHANNELS || pcm.len() % MIXER_CHANNELS != 0 {
            return Err(RuntimeError::InvalidConfig(
                "Nintendo 3DS audio expects interleaved stereo PCM frames",
            ));
        }

        self.require_ndsp()?;
        self.reap_completed_waves();
        if let Some(clip_id) = clip {
            self.stop_clip(clip_id)?;
        }

        let channel_id = (0..NDSP_CHANNELS)
            .find(|candidate| {
                !self
                    .active_waves
                    .iter()
                    .any(|active| active.channel_id == *candidate)
            })
            .unwrap_or_else(|| {
                // A 3DS has 24 NDSP channels. Reclaim the oldest active voice when full.
                self.active_waves
                    .first()
                    .map(|active| active.channel_id)
                    .unwrap_or(0)
            });

        if let Some(index) = self
            .active_waves
            .iter()
            .position(|active| active.channel_id == channel_id)
        {
            self.ndsp
                .as_ref()
                .expect("NDSP was checked above")
                .channel(channel_id)
                .map_err(host_error)?
                .clear_queue();
            self.active_waves.remove(index);
        }

        let mut linear_frames: Vec<[i16; 2], LinearAllocator> =
            Vec::with_capacity_in(pcm.len() / MIXER_CHANNELS, LinearAllocator);
        for frame in pcm.chunks_exact(MIXER_CHANNELS) {
            linear_frames.push([frame[0], frame[1]]);
        }
        let buffer = LinearPcmBuffer(linear_frames);
        let mut wave = Wave::new(buffer, AudioFormat::PCM16Stereo, looped);

        let ndsp = self.ndsp.as_ref().expect("NDSP was checked above");
        let mut channel = ndsp.channel(channel_id).map_err(host_error)?;
        channel.init_parameters();
        channel.set_format(AudioFormat::PCM16Stereo);
        channel.set_interpolation(InterpolationType::Linear);
        channel.set_sample_rate(MIXER_RATE_HZ as f32);
        channel.set_mix(&AudioMix::default());
        channel.queue_wave(&mut wave).map_err(host_error)?;

        self.active_waves.push(ActiveWave {
            channel_id,
            clip,
            wave,
        });
        Ok(())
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
        // StreetChaves' four attack slots map to A/B/X/Y. L and R are
        // auxiliary preview buttons and remain outside the combat action slots.
        let keys = [
            KeyPad::A,
            KeyPad::B,
            KeyPad::X,
            KeyPad::Y,
            KeyPad::L,
            KeyPad::R,
        ];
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
            return Err(RuntimeError::Host(
                "libctru returned a null framebuffer pointer".into(),
            ));
        }

        // SAFETY: the mutable Screen borrow owns the framebuffer for this scope;
        // ctru-rs documents the pointer and dimensions, and byte_len is derived
        // from those dimensions for the configured BGR8 format.
        let target = unsafe { std::slice::from_raw_parts_mut(framebuffer.ptr, byte_len) };
        copy_to_portrait_bgr8(&physical_pixels, width as usize, height as usize, target)?;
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
            audio: if self.ndsp.is_some() {
                CapabilityStatus::Available
            } else {
                CapabilityStatus::Unavailable
            },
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

    fn audio(&mut self, request: &AudioRequest) -> Result<(), RuntimeError> {
        match request {
            AudioRequest::Beep {
                frequency_hz,
                duration_ms,
            } => self.play_pcm(
                None,
                Arc::from(generate_beep_pcm(*frequency_hz, *duration_ms)),
                false,
            ),
            AudioRequest::PlayClip { clip, looped } => {
                let pcm = self.audio_clips.get(clip).cloned().ok_or_else(|| {
                    RuntimeError::Host(format!("unknown 3DS audio clip ID {}", clip.0))
                })?;
                self.play_pcm(Some(*clip), pcm, *looped)
            }
            AudioRequest::StopClip { clip } => self.stop_clip(*clip),
            AudioRequest::StopAll => self.stop_all_audio(),
        }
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

impl AudioClipRegistrar for ThreeDsHost {
    fn register_audio_clip(&mut self, pcm: Arc<[i16]>) -> Result<AudioClipId, RuntimeError> {
        if pcm.len() < MIXER_CHANNELS || pcm.len() % MIXER_CHANNELS != 0 {
            return Err(RuntimeError::InvalidConfig(
                "Nintendo 3DS audio clips must be interleaved stereo PCM",
            ));
        }
        let id = AudioClipId(self.next_audio_clip_id);
        self.next_audio_clip_id = self.next_audio_clip_id.saturating_add(1);
        self.audio_clips.insert(id, pcm);
        Ok(id)
    }
}

impl Drop for ThreeDsHost {
    fn drop(&mut self) {
        // NDSP must stop reading LINEAR buffers before their Rust owners are dropped.
        if let Some(ndsp) = self.ndsp.as_ref() {
            for channel_id in 0..NDSP_CHANNELS {
                if let Ok(mut channel) = ndsp.channel(channel_id) {
                    channel.clear_queue();
                }
            }
        }
        self.active_waves.clear();
        self.ndsp.take();
    }
}

fn host_error(error: impl std::fmt::Display) -> RuntimeError {
    RuntimeError::Host(error.to_string())
}
