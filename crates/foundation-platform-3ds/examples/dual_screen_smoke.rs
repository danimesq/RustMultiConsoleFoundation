//! Dual-screen 3DS graphics and input smoke test.
//!
//! Press START to exit. The upper and lower screens render different command
//! lists through the same renderer-neutral Foundation API.

#[cfg(target_os = "horizon")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use foundation_platform_3ds::{
        AudioRequest, DisplayFrameOutput, DrawCommand, MultiDisplayFrameOutput, Runtime,
        RuntimeConfig, ThreeDsHost, DISPLAY_BOTTOM, DISPLAY_TOP,
    };
    use foundation_runtime::Rect;

    let host = ThreeDsHost::new()?;
    let mut runtime = Runtime::new(
        host,
        RuntimeConfig {
            title: "Foundation 3DS dual-screen smoke".into(),
            width: 400,
            height: 240,
            pixel_art: true,
        },
    )?;

    loop {
        if !runtime.host().main_loop() {
            break;
        }

        let audio_ready = runtime.host().audio_initialization_error().is_none();
        let frame = runtime.step_multi_display(|context| {
            let pulse = ((context.frame_number / 20) % 2) as u8;
            MultiDisplayFrameOutput {
                displays: vec![
                    DisplayFrameOutput {
                        display: DISPLAY_TOP,
                        draw_commands: vec![
                            DrawCommand::Clear {
                                rgba: [12, 18, 34, 255],
                            },
                            // Fighter-like silhouettes and two health bars.
                            DrawCommand::Rect {
                                rect: Rect::new(28, 36, 344, 168),
                                rgba: [28, 42, 66, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(42, 50, 136, 18),
                                rgba: [220, 56, 64, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(222, 50, 136, 18),
                                rgba: [56, 112, 230, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(70, 96, 74, 92),
                                rgba: [236, 176, 72, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(256, 96, 74, 92),
                                rgba: [90, 196, 152, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(188, 104, 24, 24),
                                rgba: if pulse == 0 {
                                    [255, 238, 100, 255]
                                } else {
                                    [250, 118, 80, 255]
                                },
                            },
                        ],
                    },
                    DisplayFrameOutput {
                        display: DISPLAY_BOTTOM,
                        draw_commands: vec![
                            DrawCommand::Clear {
                                rgba: [18, 28, 40, 255],
                            },
                            // Four tactile-looking tiles to prove the lower display
                            // has an independent 320x240 coordinate space.
                            DrawCommand::Rect {
                                rect: Rect::new(18, 18, 132, 86),
                                rgba: [64, 132, 204, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(170, 18, 132, 86),
                                rgba: [200, 88, 84, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(18, 126, 132, 86),
                                rgba: [84, 172, 128, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(170, 126, 132, 86),
                                rgba: [192, 148, 68, 255],
                            },
                            DrawCommand::Rect {
                                rect: Rect::new(
                                    24 + (context.input.pointer_x.clamp(0, 319) * 1),
                                    112,
                                    8,
                                    8,
                                ),
                                rgba: [255, 255, 255, 255],
                            },
                        ],
                    },
                ],
                audio: if context.frame_number == 0 && audio_ready {
                    vec![AudioRequest::Beep {
                        frequency_hz: 880,
                        duration_ms: 160,
                    }]
                } else {
                    Vec::new()
                },
            }
        })?;

        if frame.input.quit_requested {
            break;
        }
        runtime.host().wait_for_vblank();
    }

    Ok(())
}

#[cfg(not(target_os = "horizon"))]
fn main() {
    eprintln!("This example must be cross-compiled for armv6k-nintendo-3ds with cargo-3ds.");
}
