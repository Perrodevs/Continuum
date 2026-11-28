# Visual explanations in Continuum

Open **Try a visual explanation** in Chat for a built-in walkthrough without a model. For a custom explanation, ask for an animated diagram, for example *Explain binary search with an animated diagram in three steps*. Open the visual in a completed reply and move step by step or play the sequence. Every step includes text describing the nodes and connections. Reduced motion keeps manual navigation and removes playback effects.

Choose **Export visual → Save step as PNG** to pause playback and save the current step with its title, step number, diagram and caption. The native dialog lets you choose the destination. Use a new file name if one already exists.

## Upstream repositories

| Project | Use in Continuum |
| --- | --- |
| [Motion](https://github.com/motiondivision/motion) · `motion@14.14.0` | Animates transitions between steps in the React view. |
| [Konva](https://github.com/konvajs/konva) · `konva@10.11.0` | Draws the 2D diagram and directed connections in Canvas. |
| [Proton](https://github.com/drawcall/Proton) · `proton-engine@7.1.5` | Provides one short, bounded highlight for the active node. |
| [Motion Canvas](https://github.com/motion-canvas/motion-canvas) | Copy a TSX scene into an existing Motion Canvas project. Register the scene in that project's entry point to render it. [Motion Canvas quickstart](https://motioncanvas.io/docs/quickstart/) |
| [Manim Community](https://github.com/ManimCommunity/manim) | Copy a Python scene containing `ContinuumExplanation` for use with your own Manim installation. [Manim installation](https://docs.manim.community/en/stable/installation.html) |
| [Tintero](https://github.com/GodGMN/tintero) | Future provider research. Upstream documents Linux, NVIDIA CUDA or AMD HIP, and 24 GB or more of VRAM. Apple Silicon acceleration and Continuum compatibility are unverified. Tintero is absent from the desktop bundle. |

The frontend packages use exact lockfile versions. The macOS bundle carries the [runtime license notices](licenses/visuals). Remotion, general 3D engines and video editors are outside this implementation. The native feature focuses on flows and sequential diagrams.

## Scene boundary

Chat accepts a fenced `continuum-scene` block with a versioned JSON structure. A scene supports six steps, four text nodes and four directed edges per step. The React viewer loads on demand. Automatic playback stops progressing while hidden. Diagram labels are rendered as text. The scene can neither run code nor fetch content, choose a save destination or invoke tools. Invalid or incomplete blocks render as code. A user can copy source text or save a PNG through the native dialog. The backend validates the image dimensions and format, strips metadata and publishes a new file.

## Verification

- Native macOS test with a fresh profile on Apple Silicon. Opened the built-in example without a model, advanced through the diagram, observed the highlight, and inspected both export panels.
- A synthetic local provider verified the Chat instructions and streamed one structured fixture. Continuum rendered the diagram, kept it after restart and advanced playback to the final step. This checks the application path. Model-generated scene quality and spoken VoiceOver were outside this run.
- The TSX export passed strict TypeScript against Motion Canvas 3.17.2. Python parsed the Manim source and recovered the original scene and quoted characters. Video rendering in either external engine has not been qualified.
- 200 Rust tests, 39 frontend tests and two packaging tests passed. Formatting, strict Clippy, the frontend build and the arm64 native build passed. SQLite schema 015 passed integrity and foreign-key checks in the disposable profile.
- The PNG follow-up saved step two from the native arm64 app. The resulting 1280 × 480 image was opened and its text, nodes and arrow were inspected. Cancelling a second save returned to the visual. Rust tests covered preserving existing files and rejecting an invalid image or destination symlink.
