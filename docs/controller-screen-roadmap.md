# Controller Screen / AirConsole roadmap

This roadmap uses the shared touch-input contract and Controller Screen IR as the common layer. It intentionally separates authoring, packaging, network transport, and console hardware adapters.

## Slices

1. **Foundation: AirConsole exporter + paired screen packaging** (PR #25)
   - Consume the Foundation Web/WASM bundle.
   - Generate the main-screen bridge and controller-screen package.
   - Include a \`standard\` and \`sling\` phone layout preset.
   - Produce static output and an optional ZIP.
   - Initial bridge seam uses logical actions; full engine/WASM integration is still follow-up.

2. **ImpossibleEngine: AirConsole plugin and Controller Screen authoring**
   - Project/plugin metadata and controller-screen resource indexing.
   - Visual controller editor and preview.
   - Logical Input Mapping independent of physical device or AirConsole transport.
   - Exporter consumes Controller Screen IR and diagnostics for unsupported widgets/targets.

3. **Foundation: hardware input backends**
   - Real Nintendo 3DS touchscreen/stylus polling, mapped to the shared normalized \`TouchEvent\` contract.
   - Nintendo DS backend as a separate target/backend, not an assumed 3DS port.
   - Hardware validation and input lifecycle tests (release/cancel/focus transitions).

## Shared constraints

- Main Screen and Controller Screen are separate outputs and resources.
- DS and 3DS touch are single-contact; do not author multitouch-only semantics as guaranteed.
- Coordinates are normalized in the shared contract; each backend converts to its native screen dimensions.
- AirConsole device IDs are runtime IDs and must not be treated as stable player IDs.
- Unsupported widget features should produce explicit diagnostics rather than silently changing logical actions.

The exporter slice is a packaging prototype. Simulator/browser testing and player-assignment handling remain required before treating it as production-ready.
