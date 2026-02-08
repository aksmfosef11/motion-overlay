[English](README.en.md) | [한국어](README.md)

# Motion Overlay

A lightweight Windows overlay program designed to reduce motion sickness during 3D gaming or fast screen transitions. Written with pure Win32 API to minimize CPU usage and have zero impact on game performance.

## Key Features

- **🚀 Ultra-lightweight Design**: Built using pure Win32 API and GDI without heavy frameworks or emulation. Idle CPU usage is near 0%.
- **🎯 Focus Fixation Effect**: Displays a crosshair and a frame at the center of the screen to help the brain perceive the surroundings stably.
- **🎨 Real-time Customization**: Changes in sliders or values in the settings window are reflected in the overlay immediately.
- **🌈 High-Visibility Colors**: Offers Magenta, Neon Green, and Cyan color presets that are highly visible against most game backgrounds.
- **📥 System Tray Interface**: Conveniently access settings from the system tray without cluttering the taskbar.
- **⌨️ Global Hotkeys**: Toggle the overlay on/off at any time during gameplay.

## Hotkeys

| Hotkey | Function |
|--------|----------|
| `Ctrl + Alt + O` | Toggle Overlay On/Off |
| `Ctrl + Alt + S` | Open Settings Window |
| `Ctrl + Alt + Q` | Quit Program |

## Usage

### Running the App
1. Run `motion-overlay.exe` in the `Release` folder.
2. The icon will appear in the system tray (bottom right).
3. Press `Ctrl + Alt + S` or click the tray icon to change settings.

### Building from Source (Rust)
This project must be built on Windows and supports `x86_64-pc-windows-gnu` or `x86_64-pc-windows-msvc` targets.

```powershell
# Run build
cargo build --release
```

## Settings

- **Crosshair**: Adjust the size and thickness of the center dot to fix your gaze.
- **Frame**: Displays a thin frame at the edges of the screen to provide a sense of stability amidst motion.
- **Opacity**: Adjust the transparency of the frame to maintain game immersion while providing motion sickness prevention.

## Tech Stack

- **Language**: Rust
- **API**: Pure Win32 API (winapi crate)
- **Graphics**: Win32 GDI (Layered Windows)
- **Settings Storage**: JSON

## License

MIT License
