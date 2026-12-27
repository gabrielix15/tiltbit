# Tiltbit

An original isometric rolling-block puzzle for Linux PCs, inspired by the broad spatial puzzle genre and EDGE by Mobigame. Tiltbit uses its own level layout, visual design, sound synthesis, and interface.

## First level

Roll the block across the floating platforms, collect all three amber shards, and reach the teal exit. The first level introduces elevation and route planning.

## Controls

| Action | Key |
| --- | --- |
| Roll on the grid | WASD or arrow keys |
| Restart level | R |
| Pause / resume | Esc |
| Toggle sound | M |
| Navigate menus | Up / down |
| Select | Enter / Space |

Menu buttons also support the mouse. Direction keys follow the level's grid axes in the isometric view.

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
