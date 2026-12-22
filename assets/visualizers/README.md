# Cardify visualizers

31 audio-reactive visualizers written as GLSL ES 3.0 shaders for Cardify, and `own-design.frag`, the eight styles behind "Make your own". The first 26 came with a player, described below; 27 to 31 were added in the app. They were written from scratch for this project, not copied from Shadertoy or any other library, so you can license them however you like.

## What's in here

- `player.html`: open it in a browser to watch all 26 with the demo loop or your own song. "Copy shader" copies the one on screen.
- `shaders/NN-name.frag`: one complete, standalone shader per visualizer. Each file already includes the shared helpers.
- `shaders/_common.glsl`: the shared section (helpers and inputs) that every shader starts with, for reference.

## The 31

| # | Name | File | Trails |
|---|------|------|--------|
| 1 | Liquid chrome | `shaders/01-liquid-chrome.frag` | no |
| 2 | Neon tunnel | `shaders/02-neon-tunnel.frag` | no |
| 3 | Glow orb | `shaders/03-glow-orb.frag` | no |
| 4 | Gradient mesh | `shaders/04-gradient-mesh.frag` | no |
| 5 | Spectrum halo | `shaders/05-spectrum-halo.frag` | no |
| 6 | Voice ribbons | `shaders/06-voice-ribbons.frag` | no |
| 7 | Spectral hills | `shaders/07-spectral-hills.frag` | no |
| 8 | Metaballs | `shaders/08-metaballs.frag` | no |
| 9 | Glass cells | `shaders/09-glass-cells.frag` | no |
| 10 | Fluid smoke | `shaders/10-fluid-smoke.frag` | yes |
| 11 | Kaleido bloom | `shaders/11-kaleido-bloom.frag` | no |
| 12 | Ripples | `shaders/12-ripples.frag` | no |
| 13 | Pill equalizer | `shaders/13-pill-equalizer.frag` | no |
| 14 | Glow scope | `shaders/14-glow-scope.frag` | yes |
| 15 | Silk | `shaders/15-silk.frag` | no |
| 16 | Hex pulse | `shaders/16-hex-pulse.frag` | no |
| 17 | Gyroid flight | `shaders/17-gyroid-flight.frag` | no |
| 18 | Orbit rings | `shaders/18-orbit-rings.frag` | no |
| 19 | Halftone | `shaders/19-halftone.frag` | no |
| 20 | Lava lamp | `shaders/20-lava-lamp.frag` | no |
| 21 | Lissajous | `shaders/21-lissajous.frag` | no |
| 22 | Laser fan | `shaders/22-laser-fan.frag` | no |
| 23 | Dunes | `shaders/23-dunes.frag` | no |
| 24 | Sound bubble | `shaders/24-sound-bubble.frag` | no |
| 25 | Flow field | `shaders/25-flow-field.frag` | yes |
| 26 | Crystal | `shaders/26-crystal.frag` | no |
| 27 | Pulse ring | `27-pulse-ring.frag` | no |
| 28 | Particle sphere | `28-particle-sphere.frag`, dots | no |
| 29 | Flow sphere | `29-flow-sphere.frag`, dots | no |
| 30 | Neon sphere | `30-neon-sphere.frag`, dots | no |
| 31 | Spectrum trails | `31-spectrum-trails.frag` | no |

Pulse ring and Spectrum trails leave a round space in the middle, where Cardify draws the album art. The ones marked dots draw in two passes: `particles.vert` draws a square of points with additive blending (400, 322 and 220 a side) into the texture the next pass reads as `P`, Cardify builds its mipmaps, and the `.frag` colours it by how many dots overlap and takes its glow from the smaller mipmaps. The dots have two inputs of their own: `W`, the bass on a spring, and `F`, a clock that runs faster with it.

## Running a shader

1. Compile the vertex shader below with the `.frag` file and draw 3 vertices (`glDrawArrays(GL_TRIANGLES, 0, 3)`). No vertex buffers are needed.

```glsl
#version 300 es
void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0.,1.);}
```

2. Set the inputs every frame:

| Input | Type | Meaning |
|-------|------|---------|
| `R` | vec2 | drawing size in pixels |
| `T` | float | seconds since start |
| `E` | float | "energy time": add `dt * (0.5 + L*1.6 + K*0.6)` each frame, so motion speeds up with the music |
| `B`, `M`, `H` | float | bass, mids, treble, 0 to 1, smoothed |
| `L` | float | overall loudness, `(B+M+H)/3` |
| `K` | float | kick pulse: set to 1 when bass jumps above its running average, then multiply by `exp(-dt*5)` |
| `S` | sampler2D | 128×2 single-channel texture with linear filtering. Row 0: 128 log-spaced bands from 30 Hz to 16 kHz, 0 to 1. Row 1: 128 waveform samples, 0.5 = silence |
| `P` | sampler2D | the previous frame (only the trails shaders use it) |

3. **Trails shaders** (Fluid smoke, Glow scope, Flow field): draw into one of two textures the size of the screen, show it, and next frame pass it as `P` while drawing into the other one. Clear both when switching visualizers. The other shaders work the same way if you send every visualizer through that path, which is what `player.html` does.

## In Cardify (Rust / egui)

- eframe can run on OpenGL, and egui supports custom GL paint callbacks. Draw the full-screen triangle there, in the area where videos normally play. This hasn't been built in Cardify yet.
- Audio: copy the samples rodio is playing into a ring buffer (about 4096 samples), run an FFT with `realfft`, group the bins into 128 log-spaced bands, and smooth them. `player.html` includes a Rust port of cava's smoothing (MIT) you can copy. To match `player.html` exactly: in each band take the loudest bin as a 0–1 value, raise it to the power 1.6 and multiply by 1.25. Then let it rise quickly (factor 0.7 per frame) and fall slowly (`dt*9`).
- Save the chosen visualizer's number next to the theme in the `.card-player-*` settings files.

## Notes

- I tested these in a software renderer. On a real graphics card they'll run more smoothly. The heaviest are Glow orb and Gyroid flight, which ray-trace a 3D shape; draw those at lower resolution on weak machines if needed.
- Every file has been compiled as a WebGL 2 shader. Desktop OpenGL 3.3 core uses `#version 330` with no precision line, so if your context isn't GLES, change the `#version` line and delete the `precision highp float;` line.
