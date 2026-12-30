[English](README.en.md) | [한국어](README.md)

# Motion Overlay

A lightweight Windows overlay that aims to reduce motion sickness in FPS games. It leaves the centre of the screen alone and shows faint, stationary dots at the sides **only while you turn the view**. The defaults are values actually used in published studies.

## How it works

Motion sickness is likely when the view turns but your body does not. Studies have found that a reference that stays fixed to the real world (a rest frame) in peripheral vision can reduce the discomfort.

- **The centre stays clear.** Nothing is drawn within 36° of visual angle. On a 27" monitor at 60 cm, dots appear only at the sides and corners.
- **It appears only while you turn.** At rest and while aiming it is invisible. Flicks shorter than 0.15 s are ignored, so it does not flicker.
- **The game shows between the dots.** In the same setup, even at full strength only about 5% of the screen is covered.
- **It disappears in menus and on the desktop.** It is shown only while the game hides the mouse cursor.
- **It does not intercept input.** Clicks pass through, and the mouse is only observed via Raw Input. Game memory and screen contents are never read.

## Evidence

| Design | Basis |
|--------|-------|
| Peripheral rest frame whose opacity follows motion | With a rest frame, people travelled further before stopping due to discomfort, with both fixed and motion-driven opacity (n=44) [1] |
| Less peripheral stimulation | In a meta-analysis of 97 studies, peripheral field-of-view restriction and independent visual backgrounds were consistently associated with less sickness [2] |
| Dots instead of a solid mask | Objects were found faster than with a fully blocked periphery (n=20, sickness not measured) [3] |
| Default values for dots (table below) | Used by the same group to mitigate sickness. Only 3 of the 9 people shown the dots noticed them. **As a 2-minute pilot (n=18), it found no statistically significant reduction in sickness** [12] |
| Horizon style | Only a fixed horizon significantly reduced sickness; a fixed cross did not (n=22, modest effect) [4] |
| Vignette style | Narrows the view during motion. Reduced sickness in a VR game (n=201) [5][6] |
| One style at a time | Combining two mitigation techniques added no benefit, and in some cases removed it [5] |
| Centre cross (optional) | Fixating a point reduced sickness [7][8], as did a crosshair in a VR FPS [9]. No effect in [4] |

### Where the defaults come from

| Setting | Dots [12] | Vignette [3][6] | Horizon [4] |
|---------|------|------|------|
| Clear centre → full strength | 36° → 80° | 36° → 80° | outside 36° (unbroken line in the study) |
| Resting → turning opacity | 0% → 100% | 0% → 100% | always visible |
| Dot size / density / colour | 1.5° / 50% / black | – | – |

Choosing a style applies its values. After changing them freely, "Reset to the values used in the studies" restores them.

### Limits

- **This program itself has not been clinically tested.** It applies tested principles, and most of these studies used VR headsets or rotating drums, not desktop monitors.
- Some studies found no benefit from rest frames [10][11]. People differ widely, so compare days with and without it.
- How fast a turn must be, how short a flick is ignored, and the fade speed are this program's choices, not values from the papers.
- The 80° in the papers is for VR headsets. A monitor is narrower, so the dots do not reach full strength even at its edges.
- It reacts to mouse turning only. Keyboard movement and gamepads are not detected.

If severe dizziness persists, stop playing and rest. It is also worth turning off camera shake in the game: visual oscillation makes sickness worse [2].

No single in-game field of view (FOV) has been shown to be best. In a headset study, sickness increased when the game's FOV was far from the angle the display really covers, whether wider or narrower [13]. Start at 90 and lower it in steps of 5 if you feel dizzy.

## Usage

1. Run `motion-overlay.exe`. The settings window opens on the first run.
2. Run the game in **borderless windowed** mode. The overlay is not visible in exclusive fullscreen.
3. Turn the view in the game and adjust the opacity to taste.

| Hotkey | Function |
|--------|----------|
| `Ctrl + Alt + O` | Toggle the overlay |
| `Ctrl + Alt + S` | Open settings (or click the tray icon) |
| `Ctrl + Alt + Q` | Quit |

### Settings

- **Eyes to screen**: set this first. It converts angles to screen size; the monitor's size is read automatically
- **Style**: Dots (default), Horizon (covers the least), Vignette (darkens the edges)
- **Clear centre / full strength at**: lower if it does not help, raise if distracting
- **Resting / turning opacity**: opacity when still and when turning fast
- **Turn sensitivity**: raise to react to slower turns. The default assumes 800 DPI and 40 cm/360°
- **Dot density / size / white dots**: if black dots are invisible in a dark game, make half of them white

### Troubleshooting

- **No reaction in the game**: if the game runs as administrator, run this program as administrator too. If the game does not fully hide the cursor, turn off "Show only in-game".
- **Anti-cheat**: the game process is never accessed, but acceptance by every game cannot be guaranteed. Some games forbid crosshair overlays, so the centre cross is off by default.
- **Performance**: this is a transparent full-screen window, so some games may lose a few FPS.

## Building

```powershell
cargo build --release   # target\release\motion-overlay.exe
cargo test
```

Written in Rust with the plain Win32 API (winapi crate). Settings are stored as JSON in `%APPDATA%\motion-overlay`.

## References

See the [Korean README](README.md#참고-문헌) for the numbered list; titles and links are in English.

## License

MIT License
