# FreeLevel

FreeLevel is a real-time vocal leveler for Windows x64 VST3 hosts. It lifts quiet words, turns down loud phrases and reduces room noise between lines. It supports mono and linked stereo, with no lookahead or added buffer latency.

**[Download FreeLevel for Windows x64](https://github.com/sfonch/FreeLevel/releases/latest/download/FreeLevel-Windows-x64.zip)** · [All releases](https://github.com/sfonch/FreeLevel/releases)

![FreeLevel raising a quiet signal from −42 to −19 dB RMS](docs/freelevel.png)

## Install

1. Extract the release ZIP and close your DAW.
2. Copy the entire **FreeLevel.vst3** folder into `C:\Program Files\Common Files\VST3`.
3. Rescan effects and insert FreeLevel on a vocal track. In FL Studio, use **Options → Manage plugins → Find installed plugins**.

## Set up a vocal

Loop a verse that includes quiet words, a loud phrase and a pause. Watch the blue **IN** bar and the green **OUT** bar. The number at the top shows the gain being applied.

1. During a pause, drag the **blue marker** just above the room noise. Keep it below the quietest words so they stay audible.
2. Move the **amber marker** to the level you want the voice to approach. Start at −19 dB RMS.
3. Listen to the quiet words. Lower **Max lift** if breaths are too loud. Increase **Response** for slower gain changes.

Click a number to type a value, or drag its slider. **Reset settings** restores the defaults.

| Control | Default | What it does |
| --- | ---: | --- |
| Reduce below | −45 dB | Attenuates signals below the blue marker by 3 dB per dB below it, up to 18 dB. |
| Cut above | −19 dB | Sets the amber target for quiet speech and the threshold for reducing loud phrases. |
| Max lift | 24 dB | Caps the boost applied to quiet words. |
| Max cut | 12 dB | Caps the reduction applied to loud phrases. |
| Response | 180 ms | Controls how quickly gain rises. Sudden peaks trigger a faster response. |

For example, a steady −42 dB RMS tone needs 23 dB of gain to reach −19 dB. With **Max lift** set to 9 dB, it can only reach −33 dB. Older projects may retain that setting.

FreeLevel applies the same gain to both stereo channels. It reduces noise in pauses but cannot separate noise from simultaneous speech. Leave headroom for peaks, since the amber marker is an RMS target rather than a hard peak ceiling.

## Build

Install Rust nightly and the Visual Studio C++ build tools for Windows x64. Run `./build.ps1` in PowerShell from the repository root. The script runs the tests and builds the VST3 bundle and release ZIP under `dist/`.
