# Foundation AirConsole Export

Consumes a completed Foundation Web/WASM bundle. Build WASM with \`foundation-web-build\`, then set \`bundle-dir\` to its published directory and export:

\`\`\`sh
cargo run -p foundation-packaging --bin foundation-airconsole-export -- --config AirConsoleExport.toml
\`\`\`

Generated output includes copied bundle assets, \`screen.html\` + \`screen.js\`, \`controller/controller.html\` + \`controller.js\`, \`airconsole-export.json\`, and an optional ZIP.

## Controller presets
- \`standard\`: compact conventional directional cluster plus primary/secondary buttons.
- \`sling\`: split directional cluster at left and larger action buttons at right, with phone-friendly touch spacing, designed for landscape controllers.

Both layouts send logical action IDs over AirConsole messaging. Main screen dispatches \`foundation-controller-action\` DOM events so game glue can subscribe. This is a packaging/bridge foundation, not a complete game-engine hookup. Testing in AirConsole's simulator/browser is still required; player assignment, multi-player routing, generated Controller Screen IR import, joystick widgets, and direct wasm-game integration are follow-up work.

The controller loads AirConsole's SDK from the official CDN; an internet connection is required at runtime.
