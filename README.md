# Lightline

A light-show editor for **Govee** LED lights. Put effects on a timeline like a video editor, sync them to a song, and play the show on your lights over your home network. Or let the lights react live to whatever your PC is playing.

Native Windows app written in Rust: a single ~7 MB `.exe`, no browser engine, no account, no cloud.

![Timeline editor](docs/editor.png)

## Features

- **Timeline editor:** tracks per light, drag-and-drop effects, resize and move clips, zoom, snap to beat, undo/redo, copy/paste, split, lock and mute tracks.
- **Compound clips:** group clips into one block (Ctrl+G) and double-click it to edit what's inside, so a whole show stays readable.
- **Your own colour sets and presets:** save colour sets and finished clips in the library and drag them back in.
- **Music sync:** import an MP3/M4A. Lightline finds the tempo, every beat and bar, and the song's parts (intro, verse, chorus, stops, outro), shown above the timeline.
- **62 effects in two groups:**
  - **Reacts to the music (31):** Full band (kick, snare, voice and hi-hats each get their own part of the strip), Echo (every hit ripples out from the middle), Visualizer, Spectrum, EQ bars, Kick, Kick chase, Ripple, Fireworks, Lightning, Bouncing ball, Pitch trail, Tug of war, Voice, Lead (follows the melody), Drop countdown, Heat and more.
  - **Patterns on the beat (31):** Chase, Comet, Scanner, Converge, Stack, Riser, Plasma, Aurora, Meteor shower, Ping-pong, Colour wipe, Lava lamp, DNA, Strobe, Rainbow and more.
- **Per-clip controls:** two colours or a colour list, brightness, speed, reverse, fades, mirror, repeat, "reacts to" (kick/bass/vocals/highs) and crossfade/wipe transitions.
- **Layers:** several tracks can drive one light; the higher track wins, and its dark parts let the tracks below show through.
- **Build show:** generates a full layered show for a song. You pick the colour set (20 of them), the speed (Chill/Normal/Wild), what it focuses on (beat, vocals or melody) and whether it strobes. Every build is a new variation.
- **React to PC audio:** the lights follow whatever is playing on the PC (Spotify, YouTube, games) in real time, no song import needed. Shows the tempo and live kick, snare, voice and hi-hat levels; goes quiet when the PC does. Keeps going at full speed with Lightline minimised behind a game.
- **Follow your media player:** works with Spotify, browsers and other players that show in Windows' media controls, and with [Riff](https://github.com/rootscripts/riff) through a small plugin (React tab → Install Riff plugin, then turn it on in Riff's plugin settings). When a song plays that you made a scene for, Lightline plays that scene in sync with the player; any other song gets the live look.
- **Chain lights:** one track can run across all your lights as one long strip.
- **Lights go back to how they were** when a show stops, and Lightline tells you when a new version is out.
- **Live page:** play scenes full screen with a searchable playlist (play next, shuffle), hold **F** to flash every light white, **B** for blackout.
- **Per-light tuning:** timing offset (to line up slower lights), smoothing, and the number of segments each light accepts.

![Build a light show](docs/build-show.png)

![Playing a scene](docs/live.png)

## Supported lights

Any Govee light with **LAN Control** should work. Tested on:

| Model | Light | Notes |
|---|---|---|
| H619C | RGBIC LED Strip (coated) 10 m | 40 segments, keeps up with 120 frames/s |
| H61F6 | Strip Light 2 Pro 10 m | 84 segments, about 24 frames/s |
| H615A | RGB LED Strip 5 m | 1 segment |
| H60A1 | Ceiling light | no real-time mode: one colour at a time, up to 10 changes a second |

Lights without LAN Control (for example the TV Backlight 3 Lite) can't be controlled.

![Your lights](docs/lights.png)

## Getting started

1. In the **Govee Home** app, open each light → settings → turn on **LAN Control**.
2. Download `Lightline.exe` from [Releases](../../releases) and run it. It's a single file with no installer.
3. When Windows asks about network access, allow it, including on **public networks** if your network is set to Public. Otherwise Lightline can't find your lights.
4. Your lights show up on **Home**. Click **New scene**, import a song in the **Editor**, then either drag effects onto the tracks or press **Build show…**.

Requires Windows 10 or 11. Lightline talks to the lights directly on your network (Govee LAN API, UDP). The only internet request is a check for new versions on GitHub at start-up.

## Build from source

Needs [Rust](https://rustup.rs).

```
cd src-tauri
cargo build --release
```

The app is at `src-tauri/target/release/lightline.exe`. Run the tests with `cargo test`.

## Good to know

- **Segments:** each light model accepts a fixed maximum number of colours per frame. Send more and it goes dark. Lightline knows the tested models above; for others, set **Max segments** on the light's card on Home.
- **Some lights lag:** the H61F6 shows frames later than the H619C. Use its **Timing** on Home (negative = earlier) to line them up.
- **Settings and scenes** are stored in `%APPDATA%\com.lightline.app`.
- **If something goes wrong:** the same folder has `crash.log` (why it crashed) and `diag.log` (memory use once a minute). Attach them to an issue.

![Scenes](docs/scenes.png)

## Licence

[GPL-3.0-or-later](LICENSE). Not affiliated with Govee.
