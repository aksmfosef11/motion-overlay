[English](README.en.md) | [한국어](README.md)

# Motion Overlay

**A Windows overlay that aims to reduce motion sickness in FPS games.** It shows faint, stationary dots at the sides of the screen only while you turn the view, and leaves the centre clear. The method and default values follow motion sickness research.

| Still or aiming | Turning the view |
|:---:|:---:|
| ![A screen with nothing drawn on it](docs/still.png) | ![A screen with faint dots at both sides](docs/turning.png) |

<sub>Illustration: this program's dots composited onto a drawn background (27" monitor at 60 cm, at their strongest). The blur represents turning; the program does not add it.</sub>

- **It covers very little.** It is invisible at rest, and covers only about 5% of the screen at its strongest.
- **It stays out of your way.** Clicks go straight to the game, and short flicks are ignored so it does not flicker.
- **It leaves the game alone.** It only observes mouse movement and which window is active, and never reads game memory or the screen.
- **Everything is adjustable.** One button restores the values used in the studies.

> The effect of this program itself has not been tested. The studies behind it and their limits are listed under [Evidence](#evidence).

## Getting started

1. Download `motion-overlay.exe` from the [latest release](https://github.com/aksmfosef11/motion-overlay/releases/latest) and run it. There is nothing to install, and the settings window opens on the first run.
2. Set **Eyes to screen** to your viewing distance and save.
3. Run the game in **borderless windowed** mode and turn the view. The overlay is not visible in exclusive fullscreen.

<sub>If Windows says it "protected your PC", choose "More info" → "Run anyway". The warning appears because the program is not code-signed. To build it yourself, see [Development](#development).</sub>

| Hotkey | Function |
|--------|----------|
| `Ctrl + Alt + O` | Toggle the overlay |
| `Ctrl + Alt + S` | Open settings (or click the tray icon) |
| `Ctrl + Alt + Q` | Quit |

## Settings

The window is in Korean on Korean Windows and in English otherwise.

- **Style**: Dots (default), Horizon (covers the least), Vignette (darkens the edges). Choosing one applies its published values.
- **Clear centre / full strength at**: where the dots begin and where they are strongest. Lower them if it does not help, raise them if distracting.
- **Resting / turning opacity**: opacity when still and when turning fast.
- **Dot density / size / white dots**: if black dots are invisible in a dark game, make half of them white.
- **Eyes to screen**: converts visual angles to screen size. The monitor's size is read automatically.
- **Turn sensitivity**: raise it to react to slower turns. The default assumes 800 DPI and 40 cm/360°.
- **Centre cross**: off by default. Leave it off in games that forbid crosshair overlays.

### In the game's own settings

- **Turn off camera shake.** Visual oscillation makes sickness worse [2].
- **No field of view (FOV) has been shown to be best.** Keep yours if it feels fine, and lower it in steps of 5 if you feel dizzy. In a headset study, sickness increased when the game's FOV was far from the angle the display really covers, whether wider or narrower [13].

If severe dizziness persists, stop playing and rest.

## Troubleshooting

- **No reaction in the game**: if the game runs as administrator, run this program as administrator too. If the game does not fully hide the cursor, turn off the option that shows the overlay only in-game.
- **Anti-cheat**: the game process is never accessed, but acceptance by every game cannot be guaranteed.
- **Lower FPS**: this is a transparent full-screen window, so some games may lose a few FPS. Compare with `Ctrl + Alt + O`.

## Evidence

Motion sickness is likely when the view turns but your body does not. Studies have found that a reference that stays fixed to the real world (a rest frame) in peripheral vision can reduce the discomfort. That is why the dots stay in place instead of moving with the view.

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
| Resting → turning opacity | 0% → 100% | appears with motion (here 0% → 100%) | always visible |
| Dot size / density / colour | 1.5° / 50% / black | – | – |

### Limits

- **This program itself has not been clinically tested.** It applies tested principles, and most of these studies used VR headsets or rotating drums, not desktop monitors.
- Some studies found no benefit from rest frames [10][11]. People differ widely, so compare days with and without it.
- How fast a turn must be, how short a flick is ignored, and the fade speed are this program's choices, not values from the papers.
- The 80° in the papers is for VR headsets. A monitor is narrower, so the dots do not reach full strength even at its edges.
- It reacts to mouse turning only. Keyboard movement and gamepads are not detected.

## Development

Requires [Rust](https://rustup.rs).

```powershell
git clone https://github.com/aksmfosef11/motion-overlay
cd motion-overlay
cargo build --release   # target\release\motion-overlay.exe
cargo test
```

Written in Rust with the plain Win32 API (winapi crate). Settings are stored as JSON in `%APPDATA%\motion-overlay`.

## References

1. Cao, Jerald & Kopper (2018). Visually-Induced Motion Sickness Reduction via Static and Dynamic Rest Frames. *IEEE VR*. [doi](https://doi.org/10.1109/vr.2018.8446210)
2. Allison & Palmisano (2025). Visual Factors in Cybersickness: A Literature Survey and Meta-Analysis. *Multisensory Research*. [doi](https://doi.org/10.1163/22134808-bja10181)
3. Cao, Grandi & Kopper (2021). Granulated Rest Frames Outperform Field of View Restrictors on Visual Search Performance. *Frontiers in Virtual Reality*. [doi](https://doi.org/10.3389/frvir.2021.604889)
4. Hemmerich, Keshavarz & Hecht (2020). Visually Induced Motion Sickness on the Horizon. *Frontiers in Virtual Reality*. [doi](https://doi.org/10.3389/frvir.2020.582095)
5. Kelly, Doty, Gilbert & Dorneich (2025). Field of View Restriction and Snap Turning as Cybersickness Mitigation Tools. *IEEE TVCG*. [doi](https://doi.org/10.1109/tvcg.2024.3470214)
6. Fernandes & Feiner (2016). Combating VR sickness through subtle dynamic field-of-view modification. *IEEE 3DUI*. [doi](https://doi.org/10.1109/3DUI.2016.7460053)
7. Stern et al. (1990). The effects of fixation and restricted visual field on vection-induced motion sickness. *Aviation, Space, and Environmental Medicine*.
8. Webb & Griffin (2002). Optokinetic stimuli: motion sickness, visual acuity, and eye movements. *Aviation, Space, and Environmental Medicine*.
9. Seok, Kim, Son & Kim (2021). Using Visual Guides to Reduce Virtual Reality Sickness in First-Person Shooter Games. *JMIR Serious Games*. [doi](https://doi.org/10.2196/18020)
10. (2018) The effects of habituation and adding a rest-frame on experienced simulator sickness in an advanced mobility scooter driving simulator. *Ergonomics*. [doi](https://doi.org/10.1080/00140139.2018.1518543)
11. Yip, Ng, Lau & Saunders (2024). Preregistered test of whether a virtual nose reduces cybersickness. *Cognitive Research*. [doi](https://doi.org/10.1186/s41235-024-00593-3)
12. Cao & Kopper (2023). Real-Time Viewport-Aware Optical Flow Estimation in 360-degree Videos for Visually-Induced Motion Sickness Mitigation. *SVR '23*. [arXiv](https://arxiv.org/abs/2301.07669)
13. Draper, Viirre, Furness & Gawron (2001). Effects of image scale and system time delay on simulator sickness within head-coupled virtual environments. *Human Factors*. [doi](https://doi.org/10.1518/001872001775992552)

## License

[MIT License](LICENSE)
