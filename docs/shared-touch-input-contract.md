# Shared Touch Input Contract

The Foundation touch-input layer is device- and transport-neutral. It represents touch
contacts and authored controller hit regions in normalized display coordinates, then
lets platform adapters convert to physical pixels at the boundary.

## Device facts and scope

- DS bottom LCD: 256×192 resistive touchscreen, one stylus contact.
- 3DS bottom LCD: 320×240 resistive touchscreen, one stylus contact.
- Both devices are single-touch. The contact identifier in the shared event type is
  reserved for identity and does not claim multitouch support.
- AirConsole controller transport is remote/networked. DS and 3DS touch input is local.
  Gameplay consumes logical actions, not transport-specific payloads.

## Contract

- Convert physical pixels into normalized `[0,1]` coordinates at the platform adapter.
- Use normalized authored hit regions for reusable Controller Screen layouts.
- Convert normalized positions back to pixels only when a target needs display-space
  coordinates.
- Preserve Started/Moved/Ended/Cancelled phases to prevent stuck actions on release,
  app suspension or focus loss.
- Pressure is optional. Targets without a reliable pressure sensor report `None`.
- Unsupported gestures/widget types are capability diagnostics; adapters must not silently
  invent behavior.

## Implemented in this slice

`foundation_runtime::touch_input` provides normalized coordinate conversion, event types,
logical action payloads, and normalized hit-region testing. Tests cover cross-resolution
conversion, clamping/invalid dimensions, and rectangle edge semantics.

## Follow-up work

1. Connect 3DS HID polling to Foundation touch events, verifying ctru-rs/libctru API
   semantics and handling app pause/release.
2. Add DS target/backend and real stylus polling. This is a new target, not inferred from
   3DS support.
3. Implement Controller Screen runtime hit-testing and widget rendering in adapters.
4. Implement AirConsole transport and WebAssembly package/export integration.
5. Add target capability diagnostics and hardware/emulator acceptance tests.

This PR deliberately does not claim hardware input polling or AirConsole networking is
implemented yet; it establishes and tests the shared contract first.
