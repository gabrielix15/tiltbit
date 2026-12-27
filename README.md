# Tiltbit

An original isometric rolling-block puzzle for Linux PCs, inspired by the broad spatial puzzle genre and EDGE by Mobigame. Tiltbit uses its own level layout, visual design, sound synthesis, and interface.

## First level

Explore a larger route through the Arrival Terrace, Broken Causeway, Lower Court, Narrow Passage, Wall Court, High Causeway, and Beacon Terrace. Collect all five amber shards and reach the teal exit.

## Controls

| Action | Key |
| --- | --- |
| Roll on the grid | WASD or arrow keys |
| Balance | Hold Shift while moving |
| Surge | Space, in the last movement direction |
| Fullscreen | F11 |
| Route overview | Tab |
| Restart level | R |
| Pause / resume | Esc |
| Toggle sound | M |
| Navigate menus | Up / down |
| Select | Enter / Space |

Direction keys follow the level's grid axes in the isometric view. Hold Shift and move toward a one-cell gap to cross it, or toward a two-unit wall to climb it. These moves consume balance charge. Release Shift to recharge. Holding Shift toward an exposed edge also leans the block. The overview shows the full route and remaining shards.

Surge rolls three consecutive flat tiles in the facing direction and costs charge. Teal recharge pads restore charge quickly while occupied. Surge cannot cross gaps or walls. Menu buttons also support the mouse.

## Presentation and sound

The renderer draws at 1920 × 1200 internally, with a resizable window and desktop fullscreen. Cube shadows are projected from the same animated geometry as the block. The title screen features a separate looping kinetic sculpture.

The original stereo score spans 128 bars at 108 BPM, about 4 minutes 44 seconds before repeating. It includes eight arrangements, synthesized pads, bass, arpeggios, percussion, wind, ambient bells, and stereo delay. The score adapts its intensity between the menu and gameplay.

## Build from source

Requirements are Rust with Cargo, a Linux C linker, and the SDL2 runtime library (libSDL2-2.0.so.0). No Cargo dependencies or external game assets are required.

```sh
cargo test
cargo run --release
```

## Linux AppImage

AppImage is the only supported release format. The packaging script requires `appimagetool` on PATH and the SDL2 runtime installed on the build machine.

```sh
./packaging/build-appimage.sh
```

The script writes `dist/Tiltbit-x86_64.AppImage`. Run it with `chmod +x Tiltbit-x86_64.AppImage` and `./Tiltbit-x86_64.AppImage`. Build on a suitably old Linux distribution for wider compatibility. The package targets x86_64 and requires a working graphical Linux desktop.

## Audio and artwork

The menu score and game cues are synthesized in Rust. All level geometry and interface artwork are drawn in code. The type glyphs derive from DejaVu Sans and are distributed under the terms in [licenses/DejaVu.txt](licenses/DejaVu.txt).

## Contributing

Issues, forks, and pull requests are welcome. Run `cargo test` before submitting changes. Please keep new levels, graphics, and audio original.

## License

Game code is available under the [MIT License](LICENSE). DejaVu-derived glyphs retain their accompanying license.
