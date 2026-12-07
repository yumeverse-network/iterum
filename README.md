
# Iterum Engine

An engine focused on large open worlds.

- [License](#license)
- [Roadmap](#roadmap)
- [Installation](#installation)
- [Contributing](#contributing)
- [Authors](#authors)

## License

Iterum is licensed under the [MIT License](https://mit-license.org/).

Please see `LICENSE` for more detail.

## Roadmap

### Editor

- [ ] Inspector
- [ ] Files / Assets
- [ ] Hierarchy
- [ ] Play, Pause, Stop
- [ ] Export / Build
- [ ] Hot Reload
- [ ] Asset Importer
- [ ] Undo / Redo
- [ ] Scene Saving (and loading)
- [ ] Material Editor (shader tweaking etc. for runtime and editor)
- [X] Basic Object Shapes
- [ ] Basic Object Collision (default on)
- [ ] Asset Previews (Considering)
- [X] Console Log
- [ ] Multiplayer Editing (Considering)
- [X] Profiler (FPS, RAM, VRAM)
- [ ] Frame Graph (frame time)

### Nodes

- [ ] Camera 2D
- [ ] Camera 3D
- [ ] RigidBody 2D
- [ ] RigidBody 3D
- [ ] CharacterBody 2D
- [ ] CharacterBody 3D
- [ ] Directional Light 3D
- [ ] Lights
  - [ ] Spotlight 3D
  - [ ] Point Light 3D
- [ ] CollisionBox 2D (can act as a trigger zone)
- [ ] CollisionBox 3D (can act as a trigger zone)
- [ ] AudioSource 2D
- [ ] AudioSource 3D
- [ ] AudioSource 2D
- [ ] AudioSource 3D
- [ ] NaturalIK
- [ ] HumanoidIK
- [ ] RoboticIK
- [ ] AnimationPlayer
- [ ] AnimationTree (like Godot)
- [ ] UI
  - [ ] Blur
  - [ ] Button
  - [ ] Scrollable
  - [ ] Vertical Alignment Box
  - [ ] Horizontal Alignment Box
  - [ ] Label
  - [ ] Input
  - [ ] Slider

### 3D Graphics

- [ ] Realtime Shadows / Lighting
- [ ] Cell Shading
- [ ] Shadow LODs
- [ ] PCSS (softer shadows with distance) / PCF
- [ ] Deferred Rendering For World
- [ ] Forward Rendering For Characters (glass, hair strands, particle fx, transparent)
- [ ] Bindless Materials & Textures
- [ ] Light Culling
- [ ] Volumetric Fog
- [ ] Post Processing (Bloom, Tone Mapping, Color Grading)
- [ ] Anti-Aliasing (MSAA, FXAA, TAA)
- [ ] GPU Particles
- [ ] Shader Based Sky (no skybox)
- [ ] SSR
- [ ] LOD Dithering
- [ ] Automatic LODs
- [ ] GPU Only Rendering
- [ ] Occlusion Culling
- [ ] Virtual Texturing (Stream textures based on what is visible)
- [ ] GPU-Driven Visibility Culling
- [ ] Variable Rate Shading (shade less in flat areas)
- [ ] FSR Upscaling
- [ ] Animations
- [ ] Shader Hot Reload
- [ ] Async Asset Streaming
- [ ] World Streaming (world LODs)
- [ ] Multi Bounce AO

### 3D Animation

- [ ] Skeletal Import (glTF, etc.)
- [ ] Blend Shapes
- [ ] State Machines
- [ ] Animation Blending

### Audio

- [X] Formats (ogg, wav, flac)
- [X] Effects (reverb, delay, filter, limiter)
- [X] Buses
- [ ] HRTF, Doppler, Attenuation
- [ ] The actual implementation

### Utilities

- [ ] Automatic Asset Import
- [ ] Automatic Texture Compression (ASTC, BC7, etc.)
- [ ] Input API
- [ ] Custom Asset Pack Format

### Scripting

- [ ] C# Scripting (netcorehost, csbindgen)
- [ ] Get & set velocity (RigidBody)
- [ ] Get & set position (object, RigidBody)
- [ ] Get & set rotation (object, RigidBody)
- [ ] Get & set size (object, RigidBody)
- [ ] Release (cleanup and removal of a node; similar to `destroy()` in other engines)
- [ ] Delta (function)
- [ ] Void (function)
- [ ] Get child
- [ ] Set child
- [ ] Export variables
- [ ] Tween

### Platforms

- [ ] Windows x86_64 (Untested)
- [X] Linux x86_64
- [ ] Linux Arm64 (Untested)
- [X] macOS

## Installation

Iterum is currently source-only (no prebuilt binaries)

Requires [Rust](https://rustup.rs/) (stable). Clone the repo and build from the root:

```sh
git clone https://github.com/yumeverse-network/iterum.git
cd iterum
cargo build
```

## Contributing

Contributions are always welcome!

There is currently no contributing guide.
Please open an issue or pull request if you'd like to contribute.

## Authors

- [@zpeaxirious](https://www.github.com/zpeaxirious)
