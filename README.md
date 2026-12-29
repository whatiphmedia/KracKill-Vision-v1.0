# KracKill$ Vision v1.11.0

A browser-based 3D audio visualizer in one HTML file. It shows the spectrum of an audio input as a volume of points, stacks three layers with filters (plus a top filter layer over the whole picture), splits stems, transcribes and times lyrics, cuts lyric-driven pages (encyclopedia, illuminated scripture or ransom-note cut-outs), draws reactive backgrounds, sings the lyrics with a 3D anatomical head, places video clips and camera moves on a timeline and exports video.

- **Hosted:** https://whatiphmedia.github.io/KracKill-Vision-v1.0/
- **Offline:** download `index.html` and open it in a browser.
- **Windows app (test version):** see [Windows app](#windows-app).
- **Version:** 1.11.0, shown in the header (see the [change log](#change-log)).

Audio, video and images are processed on your computer and are never uploaded.

---

## Contents

1. [Quick start](#quick-start)
   - [Windows app](#windows-app)
   - [Examples](#examples)
2. [Layout](#layout)
3. [Design rules](#design-rules)
   - [Why the recent additions](#why-the-recent-additions)
4. [How audio becomes the picture](#how-audio-becomes-the-picture)
5. [Modules](#modules)
   - [Session](#session)
   - [3D Volumetric Waveform Visualizer](#3d-volumetric-waveform-visualizer)
   - [Audio Input Calibration](#audio-input-calibration)
   - [Variable Matrix [DNA]](#variable-matrix-dna)
   - [Krack'd Vision](#krackd-vision)
   - [Krack'd FX](#krackd-fx)
   - [Backgrounds](#backgrounds)
   - [Color Palette Select](#color-palette-select)
   - [Krack'd Theme](#krackd-theme)
   - [Timeline & Waveform](#timeline--waveform)
   - [Lyrics](#lyrics)
   - [Lyrics layer](#lyrics-layer)
     - [Scripture look](#scripture-look)
     - [Magazine look](#magazine-look)
   - [Head layer](#head-layer)
   - [Export Module](#export-module)
   - [Canvas builder](#canvas-builder)
   - [Header](#header)
6. [Interface behaviour](#interface-behaviour)
7. [Mobile](#mobile)
8. [Security and privacy](#security-and-privacy)
9. [Hosting and model files](#hosting-and-model-files)
10. [Roadmap](#roadmap)
11. [Credits and licences](#credits-and-licences)
12. [Get involved](#get-involved)
13. [Change log](#change-log)

---

## Quick start

1. Open the app. The first visit offers a two minute tour with light sounds, over the drop of the start-up song: a drawn mouse works the real controls, shows the lyric editor, rolls Release the krack, opens the Canvas builder, and leaves you with a finished look. **Just start** skips it.
2. Press **Open your song** in **Timeline & Waveform** (or pick **Mic**, **Tab audio** or **Demo** as the input). The levels are set to the song.
3. Pick a look in **Variable Matrix › Quick start** (**+ 4 looks** shows the rest), then change Reaction, Wave height, Sphere size, Glow or Auto orbit.
4. For more, press **All settings**, open the side modules, or press **Find** (or the `/` key) and type what you want. Each change applies to the selected layer.
5. Set the format in **Export Module** and press **Export render**.

![The 12 starting looks](docs/pics/looks.jpg)

For words on screen, press **Get lyrics**. For a random starting point, press **Release the krack** in the visualizer (see [Release the krack](#release-the-krack)).

For lyric-driven pages: split stems, open **Lyrics** and press **Transcribe** (or paste the words), then set a layer's source to **Lyrics** (see [Lyrics](#lyrics) and [Lyrics layer](#lyrics-layer)).

### Windows app

A standalone version for 64-bit Windows 10 and 11, made from the same source as the web page. It is a test version.

1. Download `KracKill-Vision-1.11.0-portable.exe` from [Releases](https://github.com/whatiphmedia/KracKill-Vision-v1.0/releases) (307 MB) and open it. There is no installer: on first start it unpacks itself (about 580 MB) into your own app data folder.
2. The app isn't signed, so Windows may show "Windows protected your PC". Its SHA-256 checksum is on the release page, so you can compare it first. Then choose **More info** and **Run anyway**.
3. If it doesn't start, a window offers safe mode and the start log.

What it adds to the web version:

- **8K video** (HEVC) and **10-bit** export on NVIDIA cards. New, and still being tested on real cards.
- **Ultra:** the picture is drawn larger and scaled down for smoother edges.
- **NVIDIA boost (optional):** faster stem split and clip depth, and a larger lyrics model. It downloads only when you ask for it (**Alt › Engine**), and every file is checked.
- **Larger clips** and more dots in 3D scenes.
- **Frame report** and **Find what loads the graphics card** (**Alt › Engine**). They copy text to your clipboard and send nothing.

Tested on one PC with an RTX 3090 Ti. AMD and Intel cards are not tested yet.

### Examples

Viewport renders from **Release the krack**, captured while the startup mix plays: 50 picked from 180 presses, each an unedited result. All 50 are in [docs/examples.md](docs/examples.md).

<table>
<tr><td width="33%"><img src="docs/pics/examples/krack_01.png" width="100%" alt="Example 1"></td><td width="33%"><img src="docs/pics/examples/krack_02.png" width="100%" alt="Example 2"></td><td width="33%"><img src="docs/pics/examples/krack_03.png" width="100%" alt="Example 3"></td></tr>
<tr><td width="33%"><img src="docs/pics/examples/krack_05.png" width="100%" alt="Example 5"></td><td width="33%"><img src="docs/pics/examples/krack_06.png" width="100%" alt="Example 6"></td><td width="33%"><img src="docs/pics/examples/krack_18.png" width="100%" alt="Example 18"></td></tr>
</table>

---

## Layout

![Layout](docs/pics/overview.png)

| # | Module | Use |
|---|---|---|
| 1 | Variable Matrix [DNA] | Every numeric setting of the selected layer. Each one can follow the music. |
| 2 | Krack'd Vision | Kaleidoscope filter, applied before Krack'd FX. |
| 3 | Krack'd FX | Post filters, in a stacking order you choose, with masks. |
| 4 | Session | Session timer with a heads-up every 30 minutes. |
| 5 | 3D Volumetric Waveform Visualizer | The picture: layers and the top FX layer, source (waveform, video, Lyrics or Head), colour mode, camera, forms, viewport Lock, Release the krack. |
| 6 | Color Palette Select | Colours used when a layer is set to palette colour. |
| 7 | Krack'd Theme | Interface colours and the reactive interface elements. |
| 8 | Audio Input Calibration | How the input is measured and scaled before it drives the picture. |
| 9 | Timeline & Waveform | Transport, RGB waveform, stems, lyrics, zoom, video lanes, keyframes, camera path, mini game. |
| 10 | Export Module | Video export settings. |
| 11 | Log bar | Status and progress readout. Click it for the full log. |
| 12 | Header buttons | Preset manager, OSC, Re-launch, Fullscreen. |

The visualizer stays in the centre and the modules sit around it.

- **First visit and Re-launch:** Krack'd Vision, Krack'd FX, Color Palette Select, Krack'd Theme and Export open minimized; on phones Variable Matrix too. After that the browser remembers your own layout. Your saved theme and layout show from the first frame, with no jump from the default.
- **Start-up:** the logo plays over the visualizer, then fades out to the waveform. The splash is part of the page itself, so the very first frame already shows it and nothing behind it flashes up first. It fits inside the visualizer window at any size, phones included. Click or tap to skip it.
- **No visualizer header:** the visualizer module has no header, so the window gets that height. Its **Lock** button sits inside the window, top right.
- **First look:** the Tunnel form in the Front view. Glow, brightness and noise warp start at 0 and follow the music: brightness the Level, glow the Beat, noise warp Band 1. Their amounts are picked at random on each load, between 50% and 100%. Until the first click or key press the picture stays flat, and a slowly bouncing **Tap here to start** button sits in the middle of the visualizer. It stops bouncing when the system asks for reduced motion.
- **Visualizer controls at start-up:** until the first tap, only the grid and **Tap here to start** show in the visualizer. Then the axis gizmo fades in. About 4 seconds later, the log bar's rocket flies across the visualizer and uncovers the Release the krack module behind it. On this first flight the rocket is as tall as the button.
- **Startup mix:** an embedded track plays once, from the first click or key press (browsers allow sound only after one). When it ends, a prompt offers **Open audio file…** or **Play the mix again**. Your own tracks end without a prompt.

---

## Design rules

These rules were set for the project and explain most of the choices below.

- **Free and open.** Anyone who needs visuals can use it. There are no accounts and no paid services.
- **Self-contained.** Everything runs from the one file, including the startup mix. The only outside files are the model runtime and the stem and transcription models. They are fetched when you run the tool that needs them, checked against a published checksum, and kept in memory for that session only (see [Hosting and model files](#hosting-and-model-files)). Wikipedia lookups are off unless you turn them on.
- **No access to other user data.** Settings stay in this browser. Presets move between sessions as files you export and import yourself.
- **Volume never shapes the picture.** The picture reads the sound before any volume slider. Volume, mute and solo change what you hear; stem and clip levels also go into exports, Out does not.
- **Works across browsers and on phones** where the browser allows it.
- **Light.** Effects are drawn with plain 2D canvas or CSS, measured for frame cost, and batched (one draw per colour and brightness step, not per block). Heavy work (stems, transcription, lookups) runs in background workers, so the picture keeps its frame rate.
- **Frames go where they can be seen.** Anything you can't clearly see in the moment stops its processing: off screen, folded away, or covered (the start-up splash, the Re-launch glitch). During the busiest moment, the big rocket, the purely decorative parts draw every other frame. The small animations take turns, and slow down before the picture does.
- **Room for the picture.** The visualizer gets every pixel it can: it has no header, and nothing else (such as the mini game) takes height from it.
- **Rhythm.** How things open and close matters as much as how they look. Glows and fades ease in and out with a smooth falloff, never a hard step, and linked effects end together.

### Why the recent additions

- **Tempo and LFOs.** Movement on the beat should not depend on the audio being loud at that moment. A detected or tapped tempo drives two LFOs per layer that any setting can follow, and on a track they run on the timeline, so exports land on the same beats.
- **Undo with locks.** Experimenting is only safe when it can be taken back. A lock keeps a module you are happy with out of the undo, so you can step the rest back.
- **Same look at every size.** Effects are scaled to the picture, not to the pixels, so the preview, the viewport and a 1440p export match.
- **Lighter compression.** Blur and fast motion broke up under the old bitrate. Exports now aim for near-constant quality, at a higher rate.
- **Clips loop on their own.** A short clip can fill a whole track without touching the track's loop.
- **Two kinds of button.** Raised does something now (Export, Reset, Split stems). Flat with a highlight picks or switches something. Play is raised and stays lit while it runs.
- **Fewer controls.** Module headers fold and open on a click, so the arrow buttons went.

- **Lyrics and the Lyrics layer.** Words are part of a track's picture. The Lyrics layer turns each sung word into a hard cut to a page with that word marked (an encyclopedia page, or an illuminated manuscript with the word in gold leaf), so the visual follows the vocal, not only the spectrum. The page is its own full-frame layer, so it blends, filters and exports like any other.
- **Transcription on this computer.** Typing and timing lyrics by hand is the slow part. Whisper writes the words with their times from the vocal stem, without sending audio anywhere. When you already have the right words, it can keep them and take only the timing, because a transcription will mishear some words.
- **Wikipedia only when asked.** Real article text looks better than stand-in text, but it means going online. It is off by default; when on, only the word is sent, nothing else, and every export that shows it gets a credits file, since the text is CC BY-SA.
- **Models for the session only.** A stem split or a transcription is usually run once per session, so the models are fetched when needed and kept in memory instead of being stored in the browser. Nothing stays on the computer after the tab closes.
- **No header on the visualizer, and a game that never takes its room.** Screen space goes to the picture first. The layer stack sits outside it (a drawer on its edge, or a section under it on phones), and on desktop the mini game strip opens inside the Timeline module instead of shrinking the visualizer.
- **Blend modes for lines.** The Look tab's blend mode can apply to the spheres, the lines or both, and Release the krack picks it too, never Multiply or Subtract, which tend to turn a random look black.
- **Frames where they can be seen.** If you can't clearly see something in the moment, it shouldn't cost frames. Covered, folded or off-screen parts stop drawing, and the rocket's busiest moment halves the decorative ones, so the app holds 60 frames a second.
- **One home for the rocket.** The header rocket always leaves from and parks in the Re-launch button, so every flight reads as the same rocket going out and coming back.
- **Wiki shake.** A choppy, stepped shake is a common edit look; sampling it on twos and fours at the export frame rate makes it land on the frames that are actually exported.
- **A bigger picture in square windows.** The visualizer's controls fit in one row, so a 1:1 window gains about 16% picture height.
- **Re-launch keeps what you tuned.** A fresh start should clear the session's looks, not the setup of your room and your ears. The theme, the session time, the palette and the audio calibration carry over; everything else, the layout included, goes back to the original.
- **Rocket follows its path.** The plume and smoke bend along the launch path, and the ship drags gravity dust off the launch edge, like the planets pull the clock digits, so the blast-off reads as one motion with the flight.
- **Shorter phone start.** On phones Variable Matrix and Export start rolled up and Audio Input Calibration sits right under the Timeline, so the first scroll reaches what you use first. The Release the krack flight stays inside the visualizer, so scrolling never pulls it loose.
- **Game until you lose.** A game no longer ends with the track, so you can finish it and reach the later levels after the music stops.
- **Re-launch on the refresh.** A reload can't be animated across, so the blast-off now plays on the fresh page from its very first frame, in a background worker, and the app comes up underneath it. The motion lands when the reset really happens.
- **Phones get the same impact.** Release the krack and Re-launch rumble every module on phones too, and the ripple runs up from the bottom of the screen. When the mini game opens below the screen, the bottom edge glows until you scroll to it, then the module's rim pulses twice and both fade out together.
- **Session clock.** Long sessions lose track of time. A clock that is part of the picture keeps time in view without breaking focus, and the heads-up every 30 minutes is a nudge to rest your eyes and ears, not an alarm.
- **Planets, particles and glow.** Time is shown as motion, not only as numbers: each orbit is a clock hand, and a body passing the digits pulls their light. The passing of time becomes something to watch, for under a millisecond a frame.
- **Stars, comets and the alien flyby.** Small, rare events reward attention without asking for it. The flyby uses the mini game's own enemies, a first step toward a more playful app.
- **No mini game on phones and tablets.** Mobile power goes to the picture and the stem models, so the game is computer-only for now.
- **One volume, fewer forms.** Volume is now a true volume, with a value at every point inside it rather than one surface repeated, which opens the way to volumetric variables. Wall was the Plane stood up, so it was folded into Plane.
- **Terminal header and warp.** The log bar is where the app reports what it is doing, so it now reads like a terminal, in one colour. The warp ties the clock to each press: a new look is a jump, and time visibly jumps with it. The heads-up uses the same jump to say, briefly, take a break.
- **Release the krack.** It is the most-pressed control, so it is built to feel physical: it gives under the press and reacts like a struck screen. The warning sign is honest: a press replaces the look on the layer, and the last 20 looks are kept in Recall. Bend and end wiggle joined the randomizer so presses reach the newer shape settings.
- **Grid style button, fold tab and log readout.** Fewer controls, placed where they act. The log readout shows every change the app makes as it happens, so nothing it does is hidden from you.
- **Cleanup.** A pass over the whole file removed a duplicated image, unused code and dead styles, and moved per-frame lookups to a few times a second.

---

## How audio becomes the picture

This is the path from the input to the points on screen, and the reason for each step.

### 1. Analysis

- **FFT:** 2048-point, with a Blackman or Hann window (Blackman by default).
- **Level:** the magnitude is |X|/N in dB, on the same scale as the Web Audio analyser, with 0.5 smoothing between frames.

### 2. Calibration

Each layer has its own calibration, applied in this order:

1. **Input gain** (dB).
2. **Tilt** (dB per octave around 1 kHz). This is a fixed EQ slope, so the dynamics are left untouched.
3. **dB floor and dB ceiling**, which set the range that maps to zero and full height.
   - With the floor at its lowest stop (−∞), nothing is cut. Linear amplitude then starts at true silence. The dB displays need a finite bottom, so they show the 120 dB below the ceiling.
4. **Sensitivity** and **Compress**.
5. **Attack** and **Peak decay**, which control how fast values rise and fall (0.90 and 0.080 by default, for a lively reaction from the first load).
6. **Low cut** and **High cut**, which limit the frequency range used.

### 3. Spectrum display

Set per layer, from the visualizer bar or from Audio Input Calibration.

| Setting | Frequency axis | Amplitude |
|---|---|---|
| **Log F · dB** (default) | 1/12-octave (semitone) bands | dB |
| **Log F · linear amp** | 1/12-octave bands | Linear |
| **Linear F · dB** | Evenly spaced bins | dB |

On the log axis, each band shows its **loudest FFT bin**. Bands narrower than one FFT bin interpolate at their centre.

### 4. Mapping into the volume

- **X:** amplitude (vertical).
- **Y:** frequency (horizontal). It runs low to high and continues across all rows.
- **Z:** time (depth). Older values recede.
- **Volume form:** a true volume. Its layers are loudness levels stacked from quiet (bottom) to loud (top), each covering the full spectrum and time. A point lights only where the sound at its frequency and moment reaches its level, softly at the edge, so the volume fills up to the waveform's surface. Colour, glow and size are graded through the levels, so every point in the volume carries its own value: in RGB frequency colour the levels run through the band colours, in Palette colour through the palette. Wave height sets how far the sound fills up the levels. At the default settings the volume is a cube; Time length does not stretch it. Points the sound does not reach stay faintly lit, so the whole volume is always visible. It is drawn at half the Dots Y and Dots Z resolution, so its default 10 levels cost about as much as two and a half other forms.
- **Time length:** on Plane, Tunnel, Helix and the brightness Custom form the time axis grows back from a fixed front edge (now stays where it is), up to 200×, so a long Plane or Tunnel runs to a vanishing point. Volume, Sphere and Ring don't use it: Time span sets how long the wave takes to travel through them.
- **Clean edges:** Plane, Tunnel and Custom get no noise warp on their front and back edges (and Custom none on its sides), so a strip, a tunnel's openings and a picture keep their outline.

### 5. RGB frequency colour

Serato-style colouring, used for the points and for the timeline waveform:

| Colour | Band |
|---|---|
| Red | Bass, below 200 Hz |
| Green | Mids, 200 Hz – 4 kHz |
| Blue | Treble, above 4 kHz |

The timeline waveform is rendered offline through three filters at these crossovers, then measured per column.

---

## Modules

Each module with layer buttons **a b c** shows that layer's settings. Picking a layer in the [layer stack](#visualizer) selects it, and every module follows that selection.

### Session

![Session](docs/pics/session.png)

A session timer in the style of an old LCD alarm clock, with four bodies in orbit over a fine radial line burst and a soft glow. It has no header, to save space.

- **Start:** the counter starts with the session (the first tap, click or key press). Until then it blinks 00:00:00, like a clock after a power cut.
- **Orbits:** four bodies go round every **15 seconds, 30 seconds, 1 minute and 5 minutes** of session time, so their positions read like clock hands. The orbits are nearly level, and each is moved up or down by a random offset on every load. They are solid lines that run behind the digits. The innermost orbit is just wide enough to clear the digits on either side; the outermost fills the module, and the other two sit evenly between. Each body takes one of the four colours of the interface theme and is lit by the digits: its shadow falls on the side away from them, and fades out while it is over them. It passes in front of the digits on the near side of its orbit and behind them on the far side, easing between full and 60% opacity as it goes round. Every body stays fully inside the module.
- **Pull:** a body passing in front of the digits draws a stream of particles off the nearest digit: from the side facing the body, along the digit's full height. The stream falls onto a tilted plane around the body, goes once all the way round it, then tapers off and sinks in. Each body swirls in its own direction. On the far side of the plane the particles pass behind the body, smaller and dimmer; on the near side they pass in front of it, larger and brighter. Each particle leaves a short trail, and about one in eight is dark dust. Particles are dimmer than the bodies and digits, and fade over their life: they keep most of their brightness early and fall away toward the end. While a digit is being pulled it flickers by 27% and glows near the body, fading smoothly with distance, as if its light is pulled too. The glow eases in as the pull starts and out after it ends. The digits themselves do not move, and bodies behind the digits draw nothing.
- **Stars:** stars twinkle slowly and drift very slowly from left to right, wrapping around. They show around the edges and thin out smoothly toward the middle, so the digits stay clear.
- **Warp:** every press of Release the krack sends the clock to warp speed for 1.2 seconds: the stars stream past toward you while the planets, orbits and time zoom past, then everything wraps around and grows back from the centre to its place.
- **Comets:** now and then (the first time 8 to 23 seconds into the session, then every 25 to 70 seconds) a comet appears at a random point along the top edge of the module and streaks right to left, heading down at a diagonal, with a fading tail.
- **Flyby:** now and then (the first time 20 to 45 seconds into the session, then every 40 seconds to 2 minutes) one of the mini game's enemies, picked at random, crosses the module on a random curved path in 4 seconds.
- **Heads-up:** every 30 minutes the scene warps into three short break phrases (such as STAND UP, BREATHE or REST EYES, picked at random), shown one after another in the clock's own 7-segment font for about 4 seconds each, then warps back to the time. The log bar shows how long the session has run. Click the module to end it early. At the top of the module, a countdown shows the time to the next heads-up.
- **Reset** (top right corner): restarts the timer.
- **Digits:** DSEG7 Classic Light, a free 7-segment font (SIL Open Font License), spaced out, in the theme colour with the most contrast against the module, with unlit segments showing faintly behind.
- **Place:** above the visualizer. On phones it is the first module.
- **Light:** it draws only while the module is on screen. With reduced motion the bodies still move with the time, once every quarter second, and the digits don't blink.

### 3D Volumetric Waveform Visualizer

![Visualizer](docs/pics/visualizer.png)

![Layers](docs/pics/layers.png)

The module has no header, so the window takes that height.

| # | Control | Use |
|---|---|---|
| 1 | Layers | The layer stack, top to bottom: the **FX** layer, **A**, **B**, **C** and the background (**BG**). On computers it opens from the **Layers** tab on the viewer's right edge, above the Krack tab, in a small window beside the viewer. On phones it is a section under the picture that folds to one line. Press a slab to pick it, drag it up or down to reorder, press its box to switch it on or off. How full a slab is shows its opacity. Blend and opacity of the picked level sit below it. Keyboard: up and down pick, Alt with up or down moves, Enter switches on or off. |
| 2 | Lock | On computers the viewport keeps its place while a side module grows on hover (it never changes size). On phones it stays pinned at the top while the modules scroll (on by default). Each device remembers its own choice. |
| 3 | Axis gizmo | X amplitude (vertical), Y frequency (horizontal), Z time (depth). |
| 4 | Waveform / Video / Lyrics | What the selected layer shows. **Video** is greyed out until a clip is routed to that layer. **Lyrics** shows lyric-driven pages, encyclopedia or illuminated scripture (see [Lyrics layer](#lyrics-layer)). **Head** shows a 3D head singing the lyrics (see [Head layer](#head-layer)). |
| 5 | Grid | Shows or hides the workspace grid. |
| 6 | Grid style | Each press moves the selected layer to the next grid style: all dots (three dots), all lines (three stacked lines), then dots and lines (a small dot grid). The icon shows the current style. |
| 7 | Views | Preset camera views: centre, front, back, top, bottom, both sides. |
| 8 | Reset camera | The small camera inside a counter-clockwise arrow. Returns the camera to the Front view. |
|   | Lock camera to the shape | The target beside Reset camera. The camera of the selected layer follows its waveform, model or 3D video and always turns around it; zooming can't pass it. Each layer has its own. Camera paths still play as drawn. |
| 9 | Forms | Volume, Plane, Tunnel, Sphere, Ring, Helix, Custom (shaped by an image or a 3D model). Switching between forms morphs the points smoothly; switching to or from Volume or a 3D model, which have their own point layouts, changes at once. |
| 10 | Release the krack | One-press random look for the selected layer. See below. |

- **One row of controls:** source, grid, views and reset camera share one row under the window, and the forms sit centred under it, both with equal margins either side. Color mode lives in Variable Matrix › Look; Spectrum display in Audio Input Calibration. On phones the margins tighten so both rows fit without scrolling (checked at 360, 390 and 430 px wide).

- **Blend modes:** Normal, Add, Screen, Lighten, Darken, Multiply, Overlay, Soft light, Difference, Exclusion, Subtract, Color dodge.
- **Camera:** each layer has its own camera: view, Camera settings, shake and Cam lane path. Drag to orbit, Shift-drag to pan, scroll to change distance; this moves the selected layer's camera. Camera settings in Variable Matrix › Camera can follow the music.
- **Per-layer state:** each layer has its own geometry, spectrum history, calibration, Vision, FX, mask and video settings.
- **Frame rate:** the viewport aims for 60 fps and draws on whole screen refreshes, so motion stays even. A 144 Hz screen gets 72, a 120 Hz screen 60. Exports are not capped.

#### Release the krack

A one-press random look for the **selected layer**. Other layers are not changed. Each press sends the log bar's rocket across the visualizer: about 60% of the visualizer's size, along one of six paths picked at random (never the same twice in a row): an arc, a dip, an S-curve, a low swoop, and two corner-to-corner diagonals. The rocket launches the moment the button is pressed and crosses in a random 0.6–0.9 seconds, with a pixel blast-off on the left edge at its entry height: a black and white flash, shockwave ring and debris blasting to the right, and a fire plume (the classic PSX Doom fire technique) and smoke that bend along the chosen path. The smoke takes the theme's colours: its darkest colour for cool smoke, its title colour through the plume, its lightest for the hot core. It clears quickly.

**Gravity dust:** as it flies, the rocket pulls specks off the launch edge, from anywhere along its full height, the way the planets pull the clock digits. The pull eases in and grows stronger closer to the ship and swings the specks sideways, so they curl in behind it in streams and it drags a wake of them across the screen; the ones that reach it sink in. Half pass behind the ship, smaller and dimmer, and about one in eight is dark dust. Each speck holds its brightness early and fades out smoothly; the last ones clear about a second after the ship has gone. At most 170 at once.

At the same moment a shockwave ripples from the left edge across the whole visualizer module, interface included, taking 1.6 times as long as the rocket's flight. A faster flight hits harder: the ripple and the shake are stronger. Near the start of the wave the module turns into a black and white ordered dither. The dither fades faster than the ripple and is gone before the wave reaches the middle, so the low-res blast seems to dissolve into the full-res picture. The rocket flies above the wave, but passes under the Add a track prompt when that is open. Every module also shakes on its own, as if pushed by the blast: a big first jolt with a long tail, about 0.34 seconds, scaled with the flight. The shaking starts at the visualizer and travels outward, nearest module first, weaker further away. On phones every module shakes the same way, and instead of the shockwave one ripple with dither runs up the app from the bottom of the screen. On phones the flight is drawn inside the visualizer window, so it scrolls and shakes with the module and is clipped to it.

**The button:** it has no header. The label is stacked, RELEASE THE over **KRACK**, set as a justified block: KRACK is sized to the top line and stretched 10% wider, the top line is spaced out to the same width, and the whole label is stretched another 15%, with clear margins on every side. Underneath, a line grid warps around a soft lens, and a radial mask drops the grid to about 40% under the text. The label has a strong chromatic aberration (a wide magenta and cyan split) to draw the eye. With a mouse, the lens follows the pointer; while you hover the button, the colour split points away from the pointer, and otherwise it sways on its own.

**The press:** the session clock warps (see [Session](#session)), and for 1.2 seconds a warning sign replaces the label, bouncing in scale while its colour split twitches. In the same span the grid caves in around the press point and springs back, the button dips, VHS tracking bands, noise and tearing lines roll through it like a CRT that has just been hit, and the whole tile rumbles and settles. Every press replays it. It starts folded on a first visit, so it does not crowd the first look: only a tab at the right edge shows, with KRACK reading top to bottom and a slow pulsing glow. Press the tab to unfold it; the ▸ tab on its left folds it away again. The choice is remembered in this browser.

| What it sets | How |
|---|---|
| Krack'd FX | Clears the layer's filters, then turns on one to four random filters. Each gets one setting that reacts to band 1 or band 4. |
| Form and grid | A random form (never Custom) and a random grid style: dots, lines, or both. Helix gets random turns; Tunnel, Sphere and Ring get a random wrap seam. |
| Blend mode | The Look tab's blend mode: Additive, Screen, Normal or Lighten, applied to what the grid style draws (spheres, lines, or both). |
| Colour | RGB frequency colour or Palette colour. With Palette, a random palette from Color Palette Select (built-in or saved). |
| Workspace grid | On or off. The grid is shared by all layers. |
| Variables | A few Motion, Volume and Look settings, reacting to band 1 or band 4. Half the time, a slow, broad Noise. |
| Bend and end wiggle | Every press resets them. About half the presses on a form that bends (Volume, Plane, Tunnel, Helix) bend one or both of its axes 25–60° either way, with a random position and falloff; half of those bends react to band 1 or band 4. On Tunnel, about two presses in three add an end wiggle that reacts to band 1 or band 4. |
| Camera | A random preset view, with Auto orbit at 1 to 10 slider steps in either direction. Level views are tilted 15–30° up or down, so flat forms are never edge-on. |
| Krack'd Vision | Once every 12 to 50 presses, a random Krack'd Vision is released. The next ordinary press turns it off again. A Vision you turned on yourself is left alone. |

**Limits:**

- Every setting it changes lands between 20% and 75% of its slider. Time length is left alone, because even 20% of its range makes the forms very long.
- Every reactivity it sets is 20% to 75%, pointing toward the middle of the slider's range.
- Noise scale and speed don't react. Noise scale is a detail setting (higher is finer), so it stays near the low end of the allowed range.
- It never turns on what costs frame rate or looks like dropped frames: Krack'd Vision's Retro, Stutter, Step loop and Voronoi; Posterize time; the blob tracker; Shrinkwrap, Lens blur, Field, Star glow, Gaussian blur, Volumetric light, Stroke and Bloom.
- It leaves out Threshold, Levels and Invert, which at random settings often turn the whole frame black or white, and the Multiply and Subtract blend modes, which tend to darken a random look to black.

**Recall:** the last 20 presses are listed in the Preset manager under **Recent Release the krack**, with the time and a summary (form, grid style, colour mode, filters, Vision). **Load** brings a look back exactly as it was after that press: all layers, the palette, the grid and the camera. **Keep** saves it as a preset. The list lives only in the current tab.

### Audio Input Calibration

![Audio Input Calibration](docs/pics/audio.png)

| # | Control | Use |
|---|---|---|
| 1 | Auto-calibrate from file | Sets the input gain so the file peaks at −1 dBFS, sets Tilt so the track's noise floor is level across the spectrum, puts the dB floor just under that noise floor and the ceiling at the peaks, so the picture reacts to the hits rather than the bed. |
| 2 | Spectrum display | How the spectrum is scaled, for the selected layer (see [Spectrum display](#3-spectrum-display)). |
| 3 | FFT window | Blackman or Hann. |
| 4 | Spectrum graph | Each dot is a 1/12-octave band showing its loudest FFT bin. The coloured areas are the reactive bands. |
| 5 | Processing | Input gain, tilt, dB floor and ceiling, peak decay, sensitivity, attack, compress, low and high cut (see [Calibration](#2-calibration)). |
| 6 | Bands | Up to six reactive bands, plus **Level** and **Beat**. Each band has on/off, colour, low and high cutoff, sensitivity, reaction, and linking to its neighbour. |
| 7 | Tempo | BPM, how it was set, **Detect**, **Tap**, **×2**, **÷2**. Type a value to set it. |
| 8 | LFO 1 and 2 | Shape (sine, triangle, saw up/down, square, pulse, random steps, smooth random), rate (4 bars to 1/16, triplets, or free Hz) and phase. The bar next to the name shows the current value. |
| 9 | Lock | Keeps this module out of undo and redo (every module header has one). |

- **New songs:** gain, tilt, floor and ceiling are set when a song is opened. Levels you set yourself are left alone. **On each new song** turns this off.
- **Reaction (smooth to punchy)** in Quick start sets Attack, Peak decay and Sensitivity together.
- **Editing bands:** click a band (or its colour box) to edit it, and drag band edges on the graph. Linked edges move together.
- **Bands as sources:** the bands are the reactive sources offered in Variable Matrix.
- **Tempo:** detected once from a loaded track (60–200 BPM, first beat included). Mic and tab audio follow the live beat. Tap or type to override. The tempo is shared by all layers.
- **LFOs as sources:** pick **LFO 1** or **LFO 2** as the source of any variable or Krack'd FX setting, like a band. They belong to the layer. Synced rates follow the tempo, and on a loaded track they run on the timeline position, so loops, seeks and exports hit the same beats.

### Variable Matrix [DNA]

![Variable Matrix](docs/pics/variables.png)

| # | Control | Use |
|---|---|---|
| 1 | DNA view | The helix spins and focuses on a strand as you edit settings. |
| 2 | Category | Motion, Noise, Volume, Shape, Transform, Look, Camera, Vision, FX, Grid, Custom, Video, Lyrics, Head. |
| 3 | Overview | One bar per setting in the category. Colored bars differ from default. Click a bar to go to its setting. Hold the block on the left to reset the category. |
| 4 | Setting | A bar for the value and a jack for its source. |

**Using a setting**

- **Value:** drag the bar. Click the number to type it, or drag its digits. The notch marks the default.
- **Source:** click the jack and pick a sound or LFO, or drag the cord onto one. Double-click the jack to unplug.
- **Reach:** hatching shows how far the source can move the setting. The tick shows where it is now. **Amount** appears under the bar.
- **Pictures:** many settings share a picture you can drag, such as position, turn, camera, noise and time. Bars still at default are folded under it. Press **+ more** to show them.
- **You use these most:** settings you change more than once are repeated at the top. This list is kept in your browser only.

**Reactivity.** A setting with a source moves by *source × amount × its range* around its base value.

- **Sources:** Level, Beat, Red (bass), Green (mids), Blue (treble), the reactive bands, and the four stem lanes once they are split (each auto-scaled to its stem).

**Categories:**

- **Motion:** wave height, wave direction, wave limits, time span, time fall-off.
  - **Wave direction** (Tunnel, Sphere, Ring): Out, In or Auto. In mirrors the wave into the shape. A wave too tall for the space inside is scaled down evenly. Auto follows whether the camera is inside.
  - **Wave limits:** the floor fills valleys and the ceiling trims peaks. Drag either bar on the graph.
- **Noise:** noise warp, scale, speed.
- **Volume:** width (Y frequency), height (X amplitude), depth (Z time), spread, time length.
- **Shape:** bend, tunnel twist and end wiggle. See [Shape](#shape).
- **Transform:** move, turn and spin about each axis.
- **Look:** blend mode (Screen by default) and what it applies to, color mode (RGB frequency, Palette, or Image) and spectrum display (the same setting as in Audio Input Calibration), dot density, sphere size, size by volume, opacity, glow, glow time fall-off, brightness, saturation, band gradient mix, band crossover, line opacity.
  - **Blend mode:** Additive, Screen, Normal, Lighten, Multiply or Subtract. **Applies to:** Spheres (the default, as before), Lines, or Spheres and lines. What it doesn't apply to keeps its own blending: spheres Screen, lines additive. Normal hides what is behind; Multiply and Subtract darken, so they show over bright layers or effects. Lines draw when the grid style is lines, or dots and lines. Set per layer and saved in presets.
  - **Glow** is stored with the points and lines drawn at that moment. A glow burst lights only that slice, and the slice keeps its glow as it moves back along the time axis.
  - **Glow time fall-off** sets how fast that glow fades as it ages.
- **Camera:** zoom, field of view, auto orbit, elevation offset, roll, shake intensity, shake frequency (Hz) and shake randomness. Shake timing: Steps and Smoothing (as on the lyrics shake), Random timing (random fast, medium or slow, every beat, every bar, or on detected hits) and a seed. At each random event the shake is pushed up (to 2.5×) or pulled down by a random amount; the same seed gives the same pattern, so exports match the preview.
- **FX:** the parameters of the filters that are turned on.
- **Grid:** dot counts on Y (frequency) and Z (time), a Dots Y = semitone bands switch (one dot per note, on or off), Lines and dots (both directions, horizontal only or vertical only, keeping every Nth row or column), helix turns, Volume levels (4 to 24 loudness steps, 10 by default), and the wrap seam for tunnel, sphere and ring.
  - Mirror puts low frequencies at the seam and high frequencies opposite it.
  - Crossfade gives one full 20 Hz – 20 kHz sweep.
- **Custom:** the image or 3D model for the Custom form, per layer.
  - Model size, Sound reaction, Form height, Cut-out and Backdrop have sockets, so they can follow the music.
  - Float value uses brightness as elevation (Cut-out hides the dark background so the form keeps the picture's silhouette); RGB value uses R, G, B as Y, X, Z positions.
  - **3D model:** the dots sit on the model's outer surface, and the sound moves them straight out from it and back. Reads GLB, glTF (pick the .bin with it), OBJ, STL, PLY and FBX, up to 2 million triangles (400,000 on phones). PLY scans with only points work too. Nothing is uploaded.
    - **Fit:** Outline follows the shape at every height, with each arm and leg as its own loop. Surface spreads the dots evenly. Wrap is an even grid seen from the middle.
    - **Normals:** the file's own are used when it has them; otherwise they are worked out, keeping hard edges. Faces that point inward are turned round.
    - **Animation (computers, GLB and glTF):** the model's first clip goes into a video lane as a looping block. Trim, move and loop it like a video. With several clips, press one to put it in a free lane at the playhead; where two blocks meet, the later one fades in. **Animation** switches it off and on. Phones and FBX files show a still pose.
    - **Which way is up**, **Model size** and **Far side** (hides the dots facing away) are below it.
    - Presets carry the model unless it is very detailed. Presets saved with an OBJ before 1.8 keep their old look; pick a Fit to update them.
    - Not read: models compressed with Draco or meshopt, USDZ, and project files (Blender, Cinema 4D, Maya). Export those as GLB.
  - Backdrop shows the image behind the points.
  - Build spectrum drives the layer from the image instead of the audio.
- **Video:** see [Video lanes](#video-lanes).
- **Lyrics:** settings for the Lyrics layer (see [Lyrics layer](#lyrics-layer)).

Any value can be typed: click the number.

#### Shape

![Shape](docs/pics/shape.png)

The tab shows only the settings that apply to the selected layer's form, and every one can follow the music. Bend works on the forms with a length: Volume, Plane, Tunnel and Helix.

| # | Setting | Use |
|---|---|---|
| 1 | Category | **Shape** in the category list. |
|   | On 3D models | Bend, Twist and End wiggle work from the feet up: Bend X leans the model back or forward, Bend Y left or right. |
| 2 | Bend X / Bend Y | Volume, Plane, Tunnel and Helix run front to back along Z. **Bend X** curves them up or down, **Bend Y** left or right. |
| 3 | Bend position | Where the curve starts, from the front (newest) end. |
| 4 | Bend falloff | How much of the length the curve takes. A short falloff gives a tight corner. |
| 5 | Twist | Tunnel: turns the grid along the length, in degrees from front to back. Ring: turns the tube about its own centre line, more toward the back. |
| 6 | End wiggle, Wiggle speed | Tunnel and Helix: sway the far end, growing gently along the length so it never folds over itself. |
| 7 | Pole axis, Pole opening | Sphere only. Poles top and bottom or left and right; Pole opening 0 closes them. |

- **Walls:** there is no separate Wall form. Stand the Plane up with a camera view and it is a wall; Bend X with the position near the end gives a cyc wall. Presets saved with the old Wall form load as Plane.
- **Bends combine:** X and Y together bend along one diagonal arc.
- **Tunnel view:** look down the tunnel with the Front view and bend it to make it turn. A long Time length gives a vanishing point with no exit.
- **Sphere:** a true sphere (one size from the mean of Width, Height and Depth), its rows spaced by area so the dots spread evenly.
- **Ring:** time runs both ways round it from the front (now) to the back; frequency climbs the tube from the bottom to the top on the outer and inner halves alike, so there are no seams. The level pushes out from the tube.
- **Helix:** a twisted plane. **Twist** sets the turns along its length (0 is a flat plane); the level pushes the ribbon off its own surface.
- **Edges:** on every form except Sphere, Ring and Volume, noise moves points only along the surface normal, so the outline stays clean.

### Krack'd Vision

![Krack'd Vision](docs/pics/vision.png)

A kaleidoscope filter over the visualizer. It is applied **before** Krack'd FX, both live and in the export.

| # | Control | Use |
|---|---|---|
| 1 | On/off, Randomize, Reset | Turn Vision on or off, randomize it, or restore every setting. |
| 2 | Presets | Save, name, recall and delete Vision looks. |
| 3 | Styles | Geometry, mode, projection, loop, time, speed, retro. |
| 4 | Sliders | Segments, rotation, auto rotate, zoom, auto zoom, loop rate, centre, twist, pattern mix, effect mix, trails, tunnel speed. Each has a jack to plug in a sound or LFO. |

### Krack'd FX

![Krack'd FX](docs/pics/fx.png)

These are post filters, run on top of Krack'd Vision, both live and in the export. The catalogue is a grouped, sorted list of 78 filters in ten groups: Adjust, Distortion, Blur, Pixelate, Lighting, Color, Stylize, Screen, Generate and Utils.

**On every filter:** **Blend** (Normal, Add, Screen, Lighten, Darken, Multiply, Overlay, Soft light, Difference, Exclusion, Subtract, Color dodge) and **Effect mix** set how it lands on what is under it. Filters that react to beats have a **Trigger**: Beat, Level, any band, any stem or either LFO. The blurs have a **Blur area**: whole frame, tilt-shift band, center circle or vignette, with focus position, size, falloff and angle.

- **Z depth (video):** depth for the layer's video or photo. Views: depth map, fog, depth of field, keep near, keep far, parallax and relief light.
   - **Depth from the phone** is used first when the file has it: iPhone Portrait photos and Cinematic clips, Android depth photos and clips with a depth track. Nothing is downloaded or computed. iPhone depth needs a browser that reads that format; Safari is the best bet. When sending from an iPhone, keep all photo data, or the depth is removed.
   - **Otherwise a model works it out** on your computer or phone: Depth Anything V2 Small, downloaded once (about 50 MB for a graphics card, 27 MB for the processor) and checksum-verified. It runs only when the picture changes and blends in between. Depth fills in while the clip plays, and an export finishes what is missing first.
   - **Photos** use finer detail. Computers whose graphics card supports it can switch **Photo depth** to **Sharper** (Depth points settings): Depth Anything 3 Mono Large, 352 MB, downloaded once and checksum-verified, then used for every photo.
   - **Clips** can switch **Clip depth** to **Steady** on computers (Depth points settings): Video Depth Anything Small, 117 MB, downloaded once and checksum-verified. It reads 32 frames together so depth stops flickering. It works while the song is stopped, and exports finish what is missing.
   - **Depth from:** another video lane can be the depth map (white is near), for depth videos made by LiDAR apps.
- **Lens:** barrel, fish eye or dome. **Edge detect:** Sobel or Frei-Chen. Presets made with the older separate effects still load as they were.
- **Liquid chrome finishes:** Chrome, Gold, Deep gold, Rose gold, Copper, Black steel, Brushed steel, Heated titanium, Molten, Oil slick and Palette.
- **New in 1.6:** Oil paint, Liquid chrome, Voxel, Halation, Feedback tunnel, Motion smear, Slice glitch and Photocopy.
- **Version** (Dither, ASCII, Pixel sort, Datamosh): Original or New. Older presets stay on Original.
- **Vignette:** oval or circle, colour and centre. It replaces Lens circle; older presets load as a circle vignette.
- **Reeded glass:** straight, circular, tile, wavy or centered circle.
- **Pixel sort:** sorts by brightness, hue, saturation, red, green, blue, or the video of another layer.
- **Slit-scan:** Standard, High or Max resolution, with smooth steps between frames.
- **Tracking › DAO Style:** the tracker lifted into the viewer's 3D grid. Photo blobs (the magazine pack, or your own image files or a .zip, kept in the tab only) spawn at random inside the grid box and keep their own path (Forward on Z by default; also Drift, Float, Orbit, Swarm, Rise, Fall, Back on Z, Jitter, Toward camera), so orbiting the viewer walks round them and they turn edge-on from the side. Boxes, reticles and labels lie in each photo's plane, and connections run through the 3D space (straight, arcs that swing through depth, or steps along X, Y and Z) with a marker travelling on them. Each blob can have its own glitch (15, hit by kick, snare, hats or the beat), look and colour effect; Fragments shows whole photos, crops, or one photo shattered across the blobs so it reassembles from the front. Datamosh is worked out in the grid's front view and projected along Z onto the first two photos it meets; Z warp bends the space. The camera is the viewer's own, so orbit, pan, camera keys and camera paths all move round the photo space while the photos keep their own facing (Forward, or Random tilt). The settings live in Variable Matrix › Krack'd FX, grouped, showing only what applies to the mode and options picked, with FX presets and a Randomize that touches only DAO Style. After FLAW by be.of.dao.
- **Particles** (Generate): particles, trails and lyrics on the waveform. Its settings are in Variable Matrix › Krack'd FX, with presets and a Randomize for this effect only.
   - **Flow:** particles leave the loud spheres and drift. Each one lives out its whole path.
   - **Planets:** up to three bodies pull particles in. Position, motion, pull, swirl and reach can all be reactive.
   - **Line runners:** trails along the width, the length or both, with every nth line, offsets, direction and origin.
   - **Lyrics:** needs timed words in the Lyrics lane. Words run along the lines, form from particles, or stream as tiny repeated copies. A word keeps its text, color and orientation for its whole flight.
- **Bouncing text:** any installed font by name (or picked from the list where the browser allows it), weight, italic, letter spacing, outline, glow, spin, up to 8 copies, size pulse on the beat, trail and case.

| # | Control | Use |
|---|---|---|
| 1 | All off | Press: every filter off, settings kept. Hold: also puts every setting back to default. |
| 2 | Mask | Draw closed shapes on the visualizer, and the layer's FX apply only inside them. |
| 3 | Order | Drag to set the stacking. The top filter is applied last, over the rest, like the layer list. |
| 4 | Groups | Click a group to open it. |
| 5 | Settings window | (Computers) Shows the settings of the filters that are on over the viewer. Off, they are in Variable Matrix › Krack'd FX, which always has all of them. On phones they are only there. |

**Mask:**
- **Invert** flips the masked area.
- **Tracked regions** follow the Tracking effect's boxes.
- **Falloff and size** sliders sit in the visualizer's top-right corner. The falloff is smooth so that soft effects have no hard edge.
- **Video:** a video can also act as the mask (see [Video lanes](#video-lanes)).

**Top FX layer:** the module's **top** page (or **FX** in the layer stack) holds a separate chain applied to the whole composition, after layers A B C are blended. It is always on top and can't be reordered; Krack'd FX is its only setting, and Variable Matrix's **top** page (FX tab only) makes its filters follow the music. Each layer keeps its own chain. It costs nothing while it has no filters on.

**Resolution:** filter sizes are measured against a 720-line picture and scaled to the output, so an effect looks the same in the preview, the viewport and every export size and aspect ratio. The export preview and, on computers, the viewport render at 720 lines at least, so both match the export. The waveform's lines are drawn heavier in larger renders so they keep the same weight (on phones, the weight they have in the viewport).

### Backgrounds

An animated backdrop drawn on the graphics card, off by default. Switch it on in the **Backgrounds** module and pick one from the dropdown: Aurora, Plasma, Silk, Light rays, Galaxy, Dot grid, Ripple grid, Floating lines, Iridescence, Dither waves, Light tunnel, Topography, Orb, Grainy gradient, Pixel snow, Lightning, Beams, Radar or Paint swirl.

- Only the chosen background's own settings show, plus Speed, Brightness, Pulse with the music, Colors and Hue shift.
- Every setting has a music source and amount, like the Variable Matrix.
- It sits under the bottom layer. Drag **BG** in the layer stack to put it under or over another layer.
- The module folds and locks like the others.
- Its own filters are on the **bg** page of Krack'd FX.
- It is saved with presets.

### Color Palette Select

![Color Palette Select](docs/pics/palette.png)

These are the colours used by layers set to **Palette colour**. Pick one of 57 presets, edit the colours, and save named palettes. Drag a colour to reorder it, lock the ones you want to keep, and press **Shuffle** for new ones. The interface itself takes its colours from Krack'd Theme. The video lanes take their identifying colours from palette colours 2–4.

**Colour space** (global, remembered in this browser): **sRGB** (default), **Rec.709** (gamma 2.4, for broadcast and grading), or **Display P3**. It sets how MP4 and MOV exports are encoded. All three are tagged with the BT.709 transfer, which players show as rendered, so the file matches the viewport. The preview and viewport always draw in sRGB, on desktop and on phones.

### Krack'd Theme

![Krack'd Theme](docs/pics/theme.png)

| # | Section | Use |
|---|---|---|
| 1 | Theme | Interface theme and an accent colour. 25 themes: the originals (MONO, SIGNAL, ACID, CYAN, MAGENTA, AMBER, PAPER) and 18 after widely used editor and terminal themes (DRACULA, ONE DARK, NIGHT OWL, TOKYO NIGHT, CATPPUCCIN, NORD, GRUVBOX, MONOKAI, AYU, SOLARIZED, SYNTHWAVE, PURPLE, COBALT, PALENIGHT, ROSE PINE, EVERFOREST, KANAGAWA, GITHUB). Each has four theme colours used by the planets, log bar and cursor. |
| 2 | Font accent | Picks the title colour from the theme's own palette, or lets you choose your own. |
| 3 | Header animation | The animated strip at the right of every module header: **Twilight Lines**, **Holo mosaic** (two tiles tall), **Gradient blinds** (the same design from the same side in every header, swaying together) or **Liquid ether** (slower than in the log bar; **Side sway** Off, Slow or Original): the same choice runs in the log bar too (Twilight Lines gives it the faulty terminal), fitted to each strip, each with Effect colors, its own or the theme's. The strip of the module you're in runs brighter and faster; with Cursor follow it follows the pointer, and a click sends a wave, ripple or burst. |
| 4 | Target cursor | A dot and four corner brackets that frame the **module** under the pointer. Mouse and trackpad only. The system cursor stays visible by default. |
| 5 | Setting highlight | Frames the **setting** under the pointer inside a module. The game strip is excluded. |
| 6 | Log bar | Colours, motion and reactivity of the header log bar (its effect follows Header animation). |
| 7 | Motion | Module scaling, header strips and logo pulse. By default this follows the system's reduced-motion setting. |
| 8 | Logo | The header logo reacts to the selected layer's audio: hue steps on each beat, and the glow follows the level. Off by default: the logo stays still until the first tap, reacts while the startup mix is the track, and after that only when switched on here. |

The target cursor and the setting highlight give two levels of feedback: which module you are in, and which setting you are on. Both use the theme's colours.

- **Tooltips:** a one or two line hint on hover, on computers only. On by default.

### Timeline & Waveform

![Timeline](docs/pics/timeline.png)

| # | Control | Use |
|---|---|---|
| 1 | Input | Demo, Mic, Tab audio, or an audio file. The startup mix loads on the first click or key press, unless you pick another input first, and plays once. |
| 2 | Transport | Play/Pause and Loop. Press Loop to repeat the marked section, hold it to clear the section. |
|   | Open your song | Opens an audio file. |
|   | Stem tools | Shows the split model, Load stems, Model files and Save stems. Open by itself once there are stems. |
| 3 | Split stems / model / Load stems… / Model files… | First shows the memory it needs and, after the first split on this device, how long it takes. **Only the loop** splits just the marked part. Splits the track into 4 stems with the chosen model: **Spleeter**, **SCNet** (cleaner), or with WebGPU **RoFormer + Spleeter** and **RoFormer + SCNet** (best). **Load stems…** uses stems you made elsewhere. **Model files…** loads the Spleeter and Whisper model files from your computer for fully offline use, for this session. See [Stems](#stems). |
| 4 | Save stems / volume sliders | **Save stems** writes the stems to files. **Volume sliders** (Out, stems, clips) run in dB from silence to +6; Ctrl or Cmd+click, or a double tap, returns one to 0 dB. Touch a stem slider, mute or solo and you hear the stem mix. |
| 5 | Lyrics | Opens the lyrics editor (see [Lyrics](#lyrics)). |
| 6 | Game | (Computers only) Turns the mini game on or off. Off by default. |
| 7 | Ruler | Drag to scrub. It shows the whole track and marks the zoomed window. |
| 8 | Mix | RGB waveform of the track, with the output volume. The zoomed window is outlined. |
| 9 | Stem lanes | Drums, vocals, other, bass, each with volume, **M** (mute) and **S** (solo). They appear only after a split. |
| 10 | Zoom ruler | Zoom level, **−**, **+**, **Fit** and **Snap**. See [Zoom and snap](#zoom-and-snap). |
| 11 | Video lane | V1–V3 (shown here with keyframes open). |
| 12 | **+** | Opens the keyframe curves for this lane. |
| 13 | Keyframed setting | Chooses which setting the curve edits. |
| 14 | ♪ | Adds the clip's audio to the output. |
| 15 | Loop · A B C | **Loop** repeats the clip to the end of the track. **A B C** routes the clip to a layer, for preview and export. |
| 16 | Camera lane | The selected layer's camera path: **+ Key**, **Path**, **↻ / ⇄** (loop / ping-pong), **×** (clear) and **Path presets**. See [Camera path](#camera-path). |

**Basics:**
- Drag across any lane to set a loop.
- Drop an audio file anywhere in the module to load it.
- When the Export module is folded, the timeline uses the full width.

#### Zoom and snap

The zoom ruler, video lanes and camera lane zoom together. The mix lane, stem lanes and top ruler stay a full-length overview with the zoomed window marked; scrolling or pinching on them zooms the same window, around the point under the pointer.

| Action | Keys and gestures |
|---|---|
| Zoom in / out around the playhead | `=` / `−`, or the **+** / **−** buttons: 0.2 steps, faster while held |
| Zoom around the pointer | Scroll or Ctrl/⌘ + scroll over any lane (trackpad pinch on a Mac) |
| Fit the whole track | `\` or Shift + Z, or **Fit** |
| Pan | Shift + scroll, a sideways trackpad swipe, or Shift-drag on the zoom ruler |
| Phones and tablets | Pinch on any lane to zoom, two fingers to pan |
| Tempo grid | **♩** on the zoom lane steps through off, 1 beat, 1/2, 1/4 and 1/8 (Shift-click steps back). Lines mark bars, beats and the division from the tempo in Audio › Tempo; with Snap on, edits snap to the grid. |
| Scrub | Drag on the zoom ruler |
| Frame snap on / off | `S`, or **Snap** |
| Free edit while snap is on | Hold Alt |

- **Zoom ruler labels:** seconds plus frames at 30 fps, for example `0:06 +10f`. Frame ticks show when zoomed in far enough.
- **Snap:** keyframes, clip moves and trims, loop drags and camera keys land on whole frames at 30 fps. Snap is on by default, and the setting is remembered in this browser.
- **Playback:** while playing zoomed in, the view follows the playhead when it runs off the edge.
- **Waveforms zoom too:** the mix and stem lanes show the zoomed window, drawn from the samples themselves, down to single samples. Drag a loop's start or end on its own; Shift snaps it to the beat grid; the status line shows the loop to the millisecond. The top ruler stays the full-length overview.
- **Space** plays and pauses everywhere except in text fields. **Enter** (or a click) activates buttons and other controls.
- **Mini game:** the shortcuts are ignored while the game is being played, because it uses W A S D.

#### Camera path

The **Cam** lane under the video lanes keyframes the selected layer's camera, in palette colour 5. Each layer keeps its own path.

- **Path presets:** 22 built-in moves (orbit, push in, pull out, crane, spiral in, figure eight, pendulum, flyover, low sweep, drift, rise and turn, arc, truck, pedestal, whip pans, corkscrew, hand-held wander and more) start 15% further back, from the current view at the playhead, over the loop if one is set, else 8 bars. Every preset ends where it starts, so it loops without a cut. **Save this path…** keeps your own in this browser.
- **Key marks:** keys you set or move are solid; keys the app made (a preset) are hollow with a dot, and turn solid once you move them. The same marks are used on the keyframe lanes.

- **Adding keys:** frame a view in the visualizer, put the playhead where it belongs, and press **+ Key**. A key stores the orbit angle, elevation, distance and pan. Pressing **+ Key** at an existing key's frame updates that key.
- **Bracket:** keys sit inside a bracket and are timed relative to it.
  - Drag a key to retime it.
  - Drag an end of the bracket to stretch the whole move.
  - Drag the middle of the bracket to shift it.
  - Double-click or right-click a key to delete it. Click a key to jump to it.
- **Playback:** inside the bracket the camera follows a smooth path with no overshoot, and Auto orbit pauses. Outside the bracket the camera is free.
- **↻ / ⇄:** the button cycles through three modes:
  - **Off:** the path plays once, inside its bracket.
  - **Loop ↻:** the path repeats over the whole timeline.
  - **Ping-pong ⇄:** the path plays forward, then backward, over the whole timeline.
- **Moving the camera yourself pauses the path.** While playing, the camera eases back to the path when you let go. While stopped, it waits until you move the playhead, so you can frame the next key. The lane shows PAUSED while this is happening.
- **Path:** draws the route as dots in the viewport. It is never included in exports. The route runs at the camera's own distance, so scroll the view out to see all of it.
- **× Clear:** removes every key.
- **Saving:** the path is saved with each preset.

#### Stems

| Way | What it does |
|---|---|
| **Spleeter** (default, every device) | Spleeter 4-stem (Deezer, Apache-2.0): drums, vocals, other and bass, on this computer in background workers across your CPU cores. A song takes seconds. The models (about 79 MB) are fetched when you split and kept in memory for the session only. |
| **RoFormer + Spleeter** (computers with WebGPU) | The vocal comes from Mel-Band RoFormer (Kimberley Jensen's checkpoint, MIT; ONNX by audiojs), about 12 dB vocal SDR against Spleeter's 7. The rest of the mix (the track minus that vocal) then goes through Spleeter for drums, bass and other, which split far cleaner with the voice already out. The model (464 MB) is downloaded once into the working folder (`models/mel-roformer`) and runs on the GPU in 8 s pieces. A 3-minute song takes about 1–3 minutes on a recent GPU. |
| **SCNet** (computers and Android) | SCNet (Tong et al., MIT; int8 ONNX by audiojs, 13 MB): all four stems, about 9.4 dB drums SDR against Spleeter's 6.7. Runs on the GPU where WebGPU is available, otherwise on the CPU (it also switches to the CPU if the GPU fails, as some phones' GPUs do), in 11 s pieces. Saved once (working folder on computers, the browser's own storage on phones). |
| **RoFormer + SCNet** (WebGPU; computers and Android) | The RoFormer vocal, then SCNet on the rest for drums and bass; Other is what's left, so the stems still add up to the track. The cleanest option. On phones both models (about 480 MB) are kept in the browser's storage; where that storage can't be used (some in-app browsers, private tabs, a full phone) they're downloaded for the session instead. A phone needs a lot of memory for RoFormer, so start with a short track. |
| **Acapella only** (every way above) | A switch in the Split stems window. You get the vocal, and the rest of the track stays together as one Music lane. Spleeter then loads one model (20 MB) instead of four, and RoFormer skips its second pass. **Save stems** saves just the acapella. |
| **Load stems…** (every device) | Uses stems you made elsewhere (UVR, MVSEP, a DAW). Pick up to four audio files; they're matched by name (vocals, drums, bass, other or instrumental), and unnamed ones fill the rest in order. A missing stem is silent. Each is fitted to the track's length and sample rate, and a length mismatch is reported. |

- **What stems change:** what drives the visuals, the vocal used by Lyrics (Transcribe and Auto-time), and stem exports. Stems can also be sources in Variable Matrix: each stem lane's level (after its volume, mute and solo) is scaled to that stem's own loud parts, so it swings 0–1 with nothing to set.
- **Checks:** every model file is checked against its published SHA-256 before use.
- **HT-Demucs:** tried earlier on the CPU (about 8 minutes per song). It may come back on the GPU.

#### Video lanes

| Item | Behaviour |
|---|---|
| Model animations | An animated 3D model's clips sit here as blocks with small poses of the model. They have no sound. |
| Files | MP4, MOV or WebM, up to 1 GB, so the clip's audio can still be decoded in memory. |
| Loading | Click an empty lane or drop a file on it. Files open locally (blob URLs) and are never uploaded. |
| Trim and place | Drag the bars at the ends of a clip to trim it. Drag the middle to move it on the timeline. |
| Loop | Loops the trimmed clip on its own clock; the track's loop doesn't affect it. Turning it on fills the rest of the track. Dragging the right edge past the end of the source loops it automatically, and dragging back inside one pass trims again. Dashed lines mark each repeat. The clip's audio loops with it. |
| Routing | A / B / C at the lane's top right. Loading a clip switches its layer to Video and turns the layer on. |
| As a layer | A routed clip is a full layer. It blends with the layer blend modes and takes Krack'd Vision and Krack'd FX. |
| Sync | Clips play muted, locked to the timeline clock, with small drift corrected by playback rate. Larger jumps seek. |
| Clip audio | The ♪ toggle and level slider add the clip's own audio to the output, to the input that drives the visuals, and to exports. |
| No audio track | If a video is loaded with no audio track, a silent track as long as the clips keeps the timeline running. |
| Phones | The preview picture is drawn at a maximum of 480 px. |

**Variable Matrix › Video** (per layer):

- **File info:** name, resolution, frame rate, length, trim, place on the timeline, size, audio.
- **Layer shows:** Waveform or Video, and **Fit** (Contain, Cover, Stretch).
- **Move, Scale, Rotate, Opacity, Brightness.** Each can follow the music or be keyframed. Move and Scale are in picture heights.
- **3D space:** puts the clip in the 3D grid as a plane, so it turns with the camera. Set depth, position, size, turn, tilt and roll in Variable Matrix › Video. DAO Style photos pass in front of it and behind it when the video is on the same layer or a lower one.
- **FX mask:** the clip masks the layer's Krack'd FX.
  - **Luminance** mode applies the FX where the video is bright. **RGB** mode applies it per colour channel.
  - **Invert** flips the mask.
  - The mask works whether the layer shows the waveform or the video.

#### Keyframes

![Keyframes on a lane with no video](docs/pics/keyframes.png)

- **Open:** press **+** at the start of a video lane to open a curve editor on that lane. No video is needed: each lane is routed to layer A, B or C (V1, V2, V3 by default; change it with A / B / C at the lane's top right).
- **What can be keyframed:** any setting of the layer the lane is routed to. The dropdown under the lane's audio slider lists its Krack'd FX settings that are on and its Krack'd Vision settings (when Vision is on), then the settings for what the layer shows (waveform, Lyrics and Scripture, or Head), then the rest of Variable Matrix. Camera moves use the camera path instead.
- **Editing:**
  - Click to add a point.
  - Drag a point to move it.
  - Double-click or right-click a point to delete it.
- **Curves:** smooth, with no overshoot between points.
- **How a curve applies:** it sets the setting's base value over time. Reactivity still adds on top.
- **Colours:** each lane has a palette colour. Keyframed settings show a stripe in that colour in Variable Matrix and Krack'd FX, including on a closed FX group's header.
- **Snap:** points land on whole frames while snap is on. Hold Alt for a free edit.
- **Saving:** keyframes and lane routing are saved with each preset.

#### Mini game

Computers only: phones and tablets don't load it.

![Mini game](docs/pics/game.png)

- **When it appears:** the strip opens at the bottom of the module while stems split or the track plays. The **Game** button hides it independently of playback.
- **Room:** on desktop the strip opens inside the Timeline module and never takes height from the visualizer. While it is open it covers the lower lanes; the **Game** button closes it when you need them.
- **Phones:** the game gets its own **Mini game** module at the bottom of the module stack, so you find it by scrolling down through the modules. It appears while the strip would be open. As it appears, one faint ripple with dither runs up the whole app from the bottom of the screen, with the same timing and fall-off as the blast-off shockwave. There is no ripple when it first opens for the start-up track. **Hide** puts it away (the same as the **Game** button).
- **Heads-up on phones:** when the module opens below the screen, the bottom edge of the screen glows in the theme accent, fading in and slowly breathing, until you scroll to it. Then the module's rim pulses twice (about a second each) and the edge glow follows the same rhythm, fading out on the last pulse so both end together. Already on screen: only the rim pulses.
- **Start:** before a game starts, only the terrain, the background and **GAME START** show.
- **Until you lose:** a game runs until the ship's power runs out. Pausing, stopping or the end of the track doesn't end it, and the strip stays open until GAME OVER has shown. With no music the terrain stops pulsing and enemies come a little less often.
- **Levels:** a new level every 35 seconds. Level 1 has the four basic enemies, level 2 adds four tougher ones, level 3 the last four; spawns quicken with each level. The mothership first arrives at about 60 seconds, then every 80 seconds.
- **Controls:**
  - W A S D move, K fires, Esc ends the game.
  - On touch screens, drag to steer and the ship fires while your finger is down.
- **Scene:**
  - A side-scroller with an isometric tilt.
  - A 3D grid sits behind three terrain ridges driven by the bass, mids and highs of the playing audio.
  - Stars and planets drift behind at different speeds.
- **Ships:** one of six is picked at random, each with its own speed, fire rate and maximum power.
- **Enemies:** 12 types plus a boss, with randomised speed, fire rate, size and strength, and some tougher elites. They fire back.
- **Hazards:** comets and galaxies can't be shot down. Galaxies pull the ship in.
- **Power-ups:**
  - heart: power
  - lightning: rapid fire
  - ring: shield
  - coin: points
  - **?**: a random bonus
- **Power and radar:**
  - The power bar drains by the strength of whatever hits you.
  - The radar shows enemies, hazards and power-ups before they enter the strip.
- **Scoring:**
  - Points per kill, with a combo multiplier up to ×8, plus points for survival time and coins.
  - The high score is stored in this browser.

### Lyrics

![Lyrics](docs/pics/lyrics.png)

The words of the vocal, each with a start and end time. They drive [Lyrics layers](#lyrics-layer). **Lyrics** in Timeline & Waveform opens the editor inside the viewport: docked on its right on computers, filling it on phones. It stays open while you work anywhere else and closes with **Lyrics** or its **Done** button (or Esc).

| # | Control | Use |
|---|---|---|
| 0 | Get lyrics | One press does both steps: lifts the vocal (unless stems are already in), then writes the words with their times. Also beside **Lyrics** in Timeline & Waveform. The first time on a computer with WebGPU it asks for **Best** (Parakeet v3) or **Quick** (Whisper base). With words already in, it asks whether to keep them and only take the timing. Press again to cancel. |
| 1 | Paste | Paste the words, one sung line per line. If the lyrics are already timed, the new text keeps the times of the words it shares with the old one; **Clear the timing** starts over, and **Undo text** brings the old words and times back. |
| 2 | Import | `.txt` (words only), `.lrc` (line times, and word times in `<mm:ss.xx>` tags) or `.srt` (cue times). Words between two known times are spread by syllable count. |
| 3 | Export .lrc | Saves the lyrics with a time for every word. |
| 4 | Transcribe | Writes the words with their times from the vocal (see below). Press again to stop. |
| 5 | Model / Language | **Whisper base** or, on computers with WebGPU, **Parakeet v3** (more accurate). Whisper: **Auto language** or one of 32 languages. |
| 6 | Auto-time | Times the words you have from the audio: finds where the vocal is active and where syllables start, spreads the words by syllable count and snaps each to the nearest syllable start. |
| 7 | Tap | Play the track and tap (or press **T**) as each word starts. Taps start at the selected word. |
| 8 | Word list | Every word with its start time, by line. The word being sung is marked in the Wiki marker colour as the track plays. Click a word to jump the playhead to it and select it. |
| 9 | Selected word | Edit the text. Start and end: type a time (`1:02.37` or `62.37`), click − / + for 0.01 s, or hold them (the step grows from 0.01 s to 0.25 s over 2 s); ↑ / ↓ in the box nudge 0.01 s (Shift: 0.25 s); **At playhead**. Moving Start or End moves the other end by the same amount, so the word stays as long as it was. **Nudge** unlocks that: each end then moves on its own, to make the word shorter or longer. **Move the rest too**: every later word moves by the same amount. **Skip** (the previous word stays on screen), **Add after**, **Delete**. After you correct a word, **Change … more** corrects the same word everywhere. |

- **Source:** Transcribe and Auto-time use the vocal stem when stems are split, otherwise the mix. Whisper hears the stem with half the music left in, because a bare stem makes it invent words. With a loop range set, they work only inside it.
- **Saving:** the lyrics are kept in this browser with the track name.
- **Start-up track:** its words come with the app, so the lyric looks work right away. They leave when you open your own song.

#### Transcribe

- **Parakeet v3 (computers):** NVIDIA Parakeet TDT 0.6B v3 (CC-BY-4.0), 25 European languages, with punctuation. Much more accurate than Whisper base on sung vocals. About 1.3 GB, downloaded once into the working folder (`models/parakeet-tdt-0.6b-v3`), each file checked against its published SHA-256, and read from there afterwards. Runs on the GPU (WebGPU) in Chrome or Edge; the GPU needs 16-bit shader support. Each word piece is timed by the frame it lands on (80 ms frames). Quiet stems are brought up to a normal level first.
- **Model:** Whisper base (OpenAI, MIT), the timestamped ONNX export (onnx-community/whisper-base_timestamped, 8-bit): an encoder and a decoder (about 77 MB) and the vocabulary (1 MB). Handled like the Spleeter models: fetched when you transcribe, checked against published checksums, kept in memory for this session only (see [Hosting and model files](#hosting-and-model-files)).
- **Where it runs:** on this computer, in background workers on the same verified ONNX Runtime as the stem split (up to two workers on desktop, one on phones). The audio never leaves the computer.
- **Pieces:** the vocal is cut into pieces of up to 30 seconds at its quietest moments. Parts with no singing are skipped. Words appear in the list as each piece finishes.
- **Word times:** each piece is turned into Whisper's log-mel features and decoded word piece by word piece. The attention of the eight heads Whisper uses for alignment, matched to the audio with dynamic time warping, gives each word its start and end, as in OpenAI's own word timing. The first word of a piece starts no earlier than the singing.
- **Guards:**
  - Non-speech symbols such as ♪ are suppressed.
  - A phrase repeating in place (a known Whisper failure on held notes or after the singing ends) stops the piece. Lyrics that really repeat move on through the audio and are kept.
  - When Whisper ends a piece before the singing does, the rest is transcribed again on its own.
  - If no word times come back, the words are timed with Auto-time instead.
- **Your own words:** with lyrics already in, Transcribe asks: **Keep my words, take the timing** lines your words up with what Whisper heard (exact and close spellings match), gives matched words the heard times and spreads the rest between them; **Replace with the transcription** swaps them for what was heard.
- **Accuracy:** Whisper base is small and fast. Clear singing transcribes well; heavily processed or chopped vocals will have misheard or missed words. Check by playing and fix in the editor.

### Lyrics layer

![Lyrics layer](docs/pics/wikilayer.png)

A layer source that fills the frame with pages cutting on every sung word, with the word marked. Set a layer's source to **Lyrics** in the visualizer; the settings are in Variable Matrix › Lyrics, where **Page look** picks **Encyclopedia** (below), **Scripture** (see [Scripture look](#scripture-look)) or **Magazine** (see [Magazine look](#magazine-look): Ransom, Modern or Vintage).

**Shared by Encyclopedia and every Magazine style** (each can follow the music):

- **Color amount:** from black and white to full colour. It comes after the aging. The sung word keeps its colour unless **Sung word** is set to follow Color amount.
- **Paper aging:** old grunge paper over the page: mottled yellowing, darker scorched edges, soft water stains, foxing, small wrinkles and thumb marks (the same paper texture as Scripture pages). It changes with each cut. On Magazine styles it also sets the ink bleed; Modern pages age like old office prints instead (faded CMYK ink, photo colour smudged into the margins, inky fingerprints). On the Ransom desk it touches only paper; the wood and scissors get the colour and the darker frame edges only.
- **Subjects (chance of pictures):** how often pages carry photos. On Encyclopedia, some article, list and title pages carry a picture from the photo pack, floated right of the text as on the site: it grows with the text, the lines beside it stop short of it, and the frame always crops it; on Modern pages and the Ransom desk, photos give way to plain tinted panels; Vintage switches to its text pages.

![Lyrics tab, Encyclopedia look](docs/pics/wiki.png)

| # | Setting | Use |
|---|---|---|
| 1 | Marker color | Five highlighter colours (yellow, green, pink, blue, orange), the theme and palette colours, or any colour. Also marks the current word in the Lyrics editor. |
| 2 | Page styles | Which layouts a cut can pick: Article text, References, List, Title, Page source. At least one stays on. |
| 3 | Page text | **Stand-in** (default: made-up encyclopedia text around the word, never online) or **Wikipedia** (real article text, see below). **Copy credits** copies the list of articles shown. |
| 4 | Cut speed | 1 to 20 cuts a second (7 by default). Every new word cuts; between words it keeps cutting at this speed. Cuts are hard, with no blur. |
| 5 | Text size | Zooms the page. |
| 6 | Drift | A slow push in or out on each cut, centred on the word. With Smoothing on it moves smoothly through the cut; with it off it holds one zoom for the whole cut and changes only on the cuts. |
| 7 | Shake | An XY pad. The centre is no shake; the further the dot is from the centre, the more shake on X and Y (0 to 1 each, up to 5% of the frame each way). Double-click it, or press 0, to centre it; arrow keys nudge it. With shake on, the pad draws the viewport (a small frame) moving as it really shakes and drifts. **Steps** and **Smoothing** sit at the top of the lyric variables, under **Motion**: Steps samples the shake on every frame, 3 of every 4, every 2nd or every 4th frame (at the export frame rate) and holds it in between; Smoothing off jumps to a new random spot at each step instead of following the smooth wobble. Under the pad, Shake X and Shake Y each take an audio source and amount; a hollow ring shows the live shake when a source moves it. **Random timing**, **Seed** and **Shake randomness** work as on the camera. |
| 8 | Shake speed | How fast the smooth wobble moves (0.1 to 20, 6 by default). |

- **The word:** the lyric being sung (skipped words keep the previous one). Letters of any script and curly apostrophes count as part of a word, and a word that is only a symbol (&, an emoji) shows as typed. With no lyrics, stand-in words show so the layer can be previewed. On every layout the marked word sits dead centre in the frame, its highlight sized to its own font; only the shake moves it off centre.
- **Shake in exports:** it runs on the timeline's clock, so an export shakes exactly like the preview. The page is zoomed just enough to cover the furthest the controls can shake it, so its edge never shows; that zoom only changes when you move the controls.
- **A layer like any other:** it takes the layer's blend mode, Krack'd Vision and Krack'd FX, live and in exports. Cut speed, Text size, Drift, Shake and Shake speed can follow the music like any variable.
- **Light:** a page is drawn once per cut, only the lines on screen, into one small canvas per layer, capped at 1280 px (720 on phones, 1920 for exports). Between cuts only the zoom, drift and shake change (two shader numbers). Typesetting a page takes about 0.4 ms.

**Wikipedia page text** (off until you pick it):

- **What is sent:** only the lyric word, to Wikipedia's public API (en.wikipedia.org), with no cookies and no referrer. That one address is the only addition to the app's network allowlist.
- **What comes back:** a few article titles and the sentences that contain the word, from the top matching articles; if none of them contains it, short passages around it. Words with no match keep the stand-in text. The text is only ever drawn on the canvas, never added to the page as HTML.
- **Order:** lookups run in a background worker, two at a time with a short gap, in the order the words are sung from the playhead; the word on screen and the next three go first.
- **Kept:** up to 250 looked-up words in this browser. Re-launch clears them with the other settings.
- **Unreachable:** after three failed lookups in a row they pause and stand-in text is used; pick Wikipedia again to retry.
- **Credits:** Wikipedia text is licensed CC BY-SA 4.0. Every video export that showed it is saved with a `_wikipedia-credits.txt` file next to it, listing the licence and each article with its link; **Copy credits** gives the same list.

#### Scripture look

![Scripture look](docs/pics/scripture.png)

<table><tr><td width="50%"><img src="docs/pics/knight.png" width="100%" alt="Knight variant"></td><td width="50%"><img src="docs/pics/fantasy.png" width="100%" alt="Fantasy variant"></td></tr><tr><td align="center">Knight</td><td align="center">Fantasy</td></tr></table>

An illuminated manuscript page in blackletter (UnifrakturMaguntia), the sung word in gold leaf at the centre: a boxed initial on a diamond-patterned ground, bars, vines, acanthus, roundels and painted scenes of villagers, castles and churches, on aged paper.

![Scripture controls](docs/pics/scripture_tab.png)

| Setting | Use |
|---|---|
| Background | Parchment, White, Black or Clear (black that drops out in Normal blend, so only ink, paint and gold show over the layers below). |
| Colors | Traditional (lapis, rose, vermilion, green), the theme's or the palette's colours. |
| Scripture text | **Written**: lines in the King James manner composed around the word. **King James**: real passages that contain the sung word (or a close form, like *-eth* or *-s*), headed with the book and chapter; words the KJV doesn't have use written lines. *Israel* and its forms read *holy land* in both text sources. The text (1.3 MB) is fetched once per session when you pick it, checked against its checksum (see [`scripture/ABOUT.md`](scripture/ABOUT.md)). |
| Text size, Cut speed | As on the Encyclopedia look (Text size now goes to 3.75 on both looks). Text size sizes the lettering; the page and borders keep their size. |
| Word size, Word ground | The gold word is set larger than the text (1.7× by default, 1 to 3×) with room made on its line; **Color** sets it on a painted ground with a gold frame, so it holds up under heavy effects. |
| Variant | **Scripture**: foliage, painted roundels and scenes. **Knight**: a double-rule frame left open at one corner, royal acanthus scrolls in gold, navy and purple, and one of two layouts: a crowned crest (a tall panel with the sword through it, mirrored acanthus) between two text columns, or a crowned sword over a kite shield beside the text. Mostly heraldic arms, knights, tents and castles; crowns are royal (velvet, arches, orb) or a fantasy king's crown (gem-tipped spires, large jewels); **Rips** tears the page edges. **Fantasy**: an open frame, thorn vines and flowers, dragons, peacocks, hares and birds, a few crowned arms. Each variant now and then mixes in the others' pieces, weighted to its own. |
| Initial size, range | The initial's height in lines (6 ± 1 by default, so 5 to 7). |
| Color amount | From mostly ink and gold to fully painted. |
| Border density, Subjects | How packed the vines are; the chance of each roundel and scene. |
| Gold shimmer, Paper age, Ink bleed | A burnished sheen sweeping the gold; yellowing, stains, foxing, folds and burnt edges; ink feathering into the paper (never on the gold). |
| Drift, Shake, Smoothing | As on the Encyclopedia look. |

- **One tick:** every cut brings a new page: text, initial, border, colours and paper change together. Between cuts, shake, drift, shimmer and paper move on the same Steps as every other look: with Smoothing off they jump to a new spot each step; with it on they move smoothly.
- **Lettering:** the Fraktur capitals N, Y, K, X, Z, I and J and the small k and x, which read as other letters, come from UnifrakturCook and Grenze Gotisch (both SIL Open Font License).
- **Nothing over the text:** only vines and leaves may pass under other border pieces; nothing covers the main text.
- **Light:** border sets are drawn in a background worker from a small rotating pool, so a cut only redraws the text and the initial (about 2 ms). Shimmer, aging and ink bleed are one shader pass; each switches off fully at 0. Exports draw every page in full, in step.

#### Magazine look

Magazine has three styles (Style › Ransom, Modern, Vintage).

**Ransom**


The line so far, spelled out in letters cut from magazines. Each letter sits on its own scrap with its own typeface, paper, ink and tilt: printed halftones, photo fragments, outlined or shadowed letters, condensed or wide type, torn edges and creases. The newest word lands a little larger, and letters keep their look while their word is on screen.

- **Desk** (the default background): the note, on lined writing paper (notebook, legal pad, torn spiral page or stationery) with natural folds and creases, lies on a wooden table (Teak, Rustic, Oak, Walnut or Mixed) among open and torn-out magazine pages, loose letters and now and then a pair of scissors. The table, the note and the scissors (one pair at most) stay for the lyric line; the magazines, how they lie and the letters change on every cut. The sung letters always sit on top and shrink to stay on the note.
- **Desk amounts:** Magazines (from a bare desk to a desk covered in pages), Note size (down to no note: then each word sits on its own torn paper strip), Loose letters, Clippings and scissors, and Letter backing (from full paper scraps to bare letters). Each can follow the music.
- **The desk's magazine pages** are laid out like real ones: stacked and mixed-type headlines, justified columns with drop caps, pull quotes, highlight boxes, captions, contents pages and covers, on topics from science and motoring to fashion, food, health and music.
- **Photos** come from the magazine pack (see [Credits and licences](#credits-and-licences)), fetched only once the Desk, Modern or Vintage is used. **Add scans and photos** puts your own pictures on the pages: tall scans become whole pages, the rest go into the articles and ads. They stay in the tab: not saved in presets, never uploaded.
- Other backgrounds: Kraft, Black, Paper (full-frame writing paper) and Clear. Also: Letters (mixed or capitals), Text size, Cut speed, drift and shake.

**Modern and Vintage**

Every cut is a new magazine page with the line so far as its headline and the sung word marked.

- **Modern:** a cover, a newspaper front, a contents page, a fashion spread, an editorial, a split colour panel, stacked masthead letters or a photo grid. Each cut picks a topic, a layout and photos, writes the article in that topic's words, and marks the sung word in the marker colour.
- **Vintage:** pages set like a 1924 home magazine, taken from The Delineator: its paper, ink, type, running heads, wide-spaced titles, bylines, ruled columns, contents pages, coupon ads and fashion plates, with its own illustrations and article text. The sung word is printed in red ink. Wide frames show an open spread; tall frames show one page. The vintage set (about 1 MB) downloads the first time it is used; body text is set once and reused, so each cut stays light.
- **Center the sung word** moves and enlarges the page so the word sits mid-frame. Also: Marker colour (Modern), Text size, Cut speed, drift and shake.

### Head layer

A layer source showing CHIMERA's anatomical head ([chimera.audio](https://www.chimera.audio/)) mouthing the timed lyrics, with each word popping out at the mouth. Set a layer's source to **Head** in the visualizer; the settings are in Variable Matrix › Head.

- **Mouth:** the lyrics' words become phonemes (CMU dictionary, spelling rules for the rest), and the jaw, lips and tongue are planned to fill each word's own start and end. Edit the timing in Lyrics and the head follows. The vocal level can open the jaw further (**Jaw from level**). With no lyrics, the mouth follows the vocal level.
- **Made of:** **Waveform** builds the head from the layer's own volume, so Wave height, Noise, Size by volume, colour modes, Volume and Transform all apply, and **Time runs** sends the spectrum history down, up or out from the mouth. **CHIMERA** uses its own drawing and colours. **Eyes and teeth** shows only those, solid. **Low poly** is a solid head of flat facets with moving jaw and lips: palette, clay, chrome, gold or neon surface, **Facets** and **Edges**. **Light** (all solid parts): angle, height, strength, shadow fill, rim light and orbit, in white, a palette color or two tones; plug in the beat for a flash.
- **Teeth and eyes:** human, vampire, shark or gapped teeth, in bone, gold, rose gold, chrome, black steel, iced or glow. **Covers** puts the metal on every tooth, a top or bottom grill, both, or the fangs. Eyes are human, cat, black, spiral or glow. **Solid eyes and teeth** puts them inside the other two heads.
- **Effects:** Slices, Shatter, Melt, Time twist, Split open, Big eyes and mouth, Blocks, Shout rings and Stutter (held poses and short repeats), plus up to seven more heads in a ring, row, totem or tunnel. Each has a socket and costs nothing at 0.
- **Draw:** lines, spheres or both: the visualizer's grid style button.
- **Face:** **Face hold** and **Face area** keep the face (a little of the forehead down to the top of the neck) from distorting; **X-ray** fades the skin and brightens the insides, or the reverse below 0; **Eyes** wander or look at the camera.
- **Movement:** sway, nod on beats, spin, **Exaggerate** (jaw, lips and tongue past normal speech), **Mouth echoes** (fading copies of where they just were).
- **Voice:** male, female or child: the head's size, shape and mouth motion.
- **Words:** one at a time or the whole line building up; font (CHIMERA's Hershey stroke font among them), colour, size, position, fly-off and glow.
- **Light:** the mouth module (Rust compiled to WebAssembly, 0.5 MB, from CHIMERA's articulation code, no sound engine) and the dictionary (1 MB) load the first time a layer is set to Head, from this site, and must match their SHA-256. Everything runs on the timeline's clock, so an export mouths exactly like the preview.

- **Max wave displacement:** limits how far sound pushes the head out of shape.

### Export Module

![Export](docs/pics/export.png)

| # | Control | Use |
|---|---|---|
| 1 | Title / Session / Working folder | **Title**: the first part of file names (empty: the song name). **Session**: goes in every file name this session (empty: a number that counts up each time the app opens). **Working folder** (computers): where everything the app saves goes; **Choose** / **Change** sets it. |
| 2 | Format | MP4 (H.264 + audio), MOV (H.264 + PCM, for editors), animated WebP, GIF. |
| 3 | Aspect ratio / Resolution / Frame rate / Quality | 16:9, 9:16, 1:1, 4:3, 4:5, 21:9 · 480p to 1440p, and 2160p (4K) where the device can encode it · 24, 25, 30, 50, 60 fps · Small, Standard, High (see below). The viewport takes the chosen aspect ratio. |
|   | Rendering | **Frame by frame** (default): every frame is drawn, none are repeated, and it can finish sooner or later than the song. **Live**: records while the song plays. Phones, 4K and the release pack are always frame by frame. |
| 4 | Duration | **Loop** matches the loop, or the whole track when no loop is set. Otherwise type a length in seconds. |
| 5 | Include grid | Includes the workspace grid in the render. |
| 6 | Import to Resolve | Also writes a DaVinci Resolve timeline (.fcpxml) next to an MP4/MOV, with matching frame rate, resolution and length, the audio, beat markers, and split stems on their own tracks. In Resolve, use File › Import › Timeline. |
| 7 | Stems | Also saves the four split stems as WAV files covering exactly the exported section, named after the video (`name_drums.wav` …). Works with every format. Split the stems first. |
| 8 | Preview | Computers: opens the output in its own window (stays on top in Chrome and Edge). The viewport pauses while it is open, so only one view renders; **Bring back** or closing the window resumes it. Not shown on phones: the viewport is the preview. |
| 9 | Export render | Renders the export. |

- **What is exported:** only the visualizer, with no interface.
- **How it renders:** frame by frame, or live on computers up to 1440p if you choose it. Microphone, tab audio and WebM exports are always live.
- **Cancelled or failed renders:** the finished part of an MP4 or MOV is a complete video. After a cancel you are asked whether to keep it; after an error it is saved with `_part` in its name. Video lanes, keyframes and clip audio are included.
- **MP4 is one complete file** with the audio inside:
  - **AAC** at 96–192 kbps, the range every platform encoder accepts.
  - **Opus** where the browser has no AAC encoder. It plays in Chrome, Edge, Firefox, VLC and the Windows player. The finish message says when Opus was used.
  - A WAV copy is written next to the MP4 only when the audio is Opus and **Import to Resolve** is on, because Resolve can't read Opus. If a browser can encode neither, the audio is saved as a WAV.
- **MOV:** uses PCM audio for compatibility with editing software.
- **Phones and tablets:** a loaded track exports frame by frame: each frame is drawn on its own clock and reacts to the track's audio at that exact moment (stems and video lanes included), so the file never skips or repeats a frame. A slow phone takes longer than the clip; the track doesn't play while it renders. The preview shows every frame, thinning out only if the phone falls behind. Mic, tab audio and WebM export in real time. The export runs inside the viewport, framed to the output's aspect ratio, with progress and buttons along its bottom. No new tab opens (a background tab stops rendering), the covered live view stops drawing, and the screen stays awake. Phones cap the video at 40 Mbps, as they hold the whole video in memory until it is saved. Keep the app in front until it finishes.
- **Working folder (computers):** asked for the first time something is saved, then remembered in this browser (the browser asks for permission again in a new session). Everything is sorted into folders, each made the first time it's needed: `exports/<song>/` (videos, stills, their WAV and Resolve timeline, Wikipedia credits), `stems/<song>/`, `lyrics/`, `presets/`, `logs/`, `tools/` (OSC files) and `models/`. An existing file is never overwritten; the new one gets ` (2)`. Phones and browsers without folder access save to Downloads with the same names.
- **File names:** `<song>_<preset>_<session>_<YYYY-MM-DD>_<HHMM>` for exports (stems name their model instead of a preset, e.g. `Song_vocals_spleeter_2026-12-16_2337.wav`). The preset is the one last saved or loaded ("custom" otherwise); the time has no colon so names sort and work on every system; spaces and symbols become dashes.
- **Framing:** the viewport shows the export's aspect ratio, and effects, overlays and Krack'd Vision are sized against the frame's short side, so 9:16 matches the export and 16:9 is unchanged.
- **Quality:** average video bitrate (VBR), shown with an estimated file size:

  | Quality | 1080p30 | 1080p60 | 4K60 | Use |
  |---|---|---|---|---|
  | Small | 9.6 Mbps | 15 | 54 | sharing |
  | Standard | 19 | 29 | 109 | uploads (default) |
  | High | 48 | 73 | 272 | editing master |

  Based on YouTube's upload recommendations and Premiere's H.264 presets; platforms re-encode uploads, so High only helps if the file is edited or graded.
- **Colour:** encoded in the colour space set in Color Palette Select.
- **While exporting:** the decorative animations (header, clock, mini game, graphs, timeline) pause, on every device.
- **Highest resolution:** 2160p (4K). It always renders frame by frame, so it takes longer than the clip and never drops a frame. If the device can't encode 4K, the app says so.
- **Release pack:** one press makes four files from the same section: 16:9, 9:16, 1:1 and a silent 3 to 8 second 9:16 loop for Spotify Canvas. Rendered frame by frame.
- **Repeated frames:** if rendering can't keep up with the frame rate, frames are repeated. The finish message says how many, so you know when to lower the resolution or turn off some Krack'd FX.
- **Wikipedia credits:** a video that showed Wikipedia text is saved with a credits file next to it (see [Lyrics layer](#lyrics-layer)).
- **Folding:** click the header to fold the module to a slim tab on the right, so the timeline gets the full width. Click the tab to open it.

### Canvas builder

![Canvas builder](docs/pics/canvas_builder.png)

Text, logos and borders over your exports. Open it with **Canvas builder** in the Export Module. You place things once and they fit all four shapes: 9:16, 16:9, 1:1 and the Spotify loop.

| # | Control | Use |
|---|---|---|
| 1 | Items | Add text, a logo, a spinning record or a player. Drag to move, drag a corner to resize. Each item has its own entrance and motion. |
| 2 | Border | 18 frames, from a clean line to photo grids and before and after. |
| 3 | Layouts | 22 ready-made layouts, a short-video trends panel, filming tips and suggestions. Using a layout keeps your own words. |
| 4 | On exports | Puts the canvas on every export, or leaves it off. |
| 5 | Guides | Shows where TikTok, Reels, Shorts and Spotify cover the picture. The note at the top says if anything is covered. |
| 6 | Release pack | Renders all four files. |

- **Live words:** `{bpm}`, `{length}`, `{year}` and `{count}` (seconds to the drop) fill themselves in.
- **Trends panel:** figures come from published reports, listed with dates under **Where this comes from**. **Monthly updates** is off by default. On, it reads `trends.json` from this repository at most once a month.
- **Film your clips:** shot lengths match your song's tempo. Clips you load are checked for direction, size and length.
- **Safe areas** follow the apps' published ad guides as reported in December 2026. Apps change them, so check a post before a big release.

### Header

![Header](docs/pics/header.png)

| # | Item | Use |
|---|---|---|
| 1 | Logo | Reacts to the startup mix; after that, only when switched on in Krack'd Theme › Logo. |
| 2 | Log bar | Status readout. See below. |
| 3 | Undo / redo | Steps through every change (Ctrl/⌘+Z, Ctrl/⌘+Shift+Z or Ctrl+Y). Locked modules keep their settings. See below. |
|   | Find | Any setting, effect, look, shape, palette or button by name. Press `/` or Ctrl/⌘+K, type, and press Enter to go to it. Everyday words work too (subtitles, vertical, logo). |
| 4 | Preset manager | Save, name and recall presets, share them as codes, export or import the whole set. Also **Save project** and **Open project…**. |
|   | Files | The folder button, also beside **Export render**. Opens your working folder in the app: newest exports first, then stems, projects, lyrics and presets. Play a file, put a video in a lane, open a song or project, or press **System window** for the computer's own file window at that folder (a web page can't open Finder or Explorer). On phones, Firefox and Safari it lists what was saved since the app opened. |
| 5 | OSC | Map settings to an outside OSC controller. |
| 6 | Re-launch | The rocket button. Start over as on a first visit. See below. |

**Log bar**

- **New status line:** the game's rocket flies across the header and uncovers a faulty-terminal effect as it goes: a grid of flickering glyphs in the theme colour with scan lines, glitches, a light ghosting and slow trails. Glyphs near the rocket brighten, ripple and scramble faster. The text writes out 20 px behind the uncovered part. Clicking the bar degausses the effect.
- **Effect** (set by Theme › UI animation; Twilight Lines gives the faulty terminal): what the rocket uncovers. All run on the graphics card, only in the part of the bar that shows, and fall back to the terminal without WebGL2.
  - **Faulty terminal** (default): as above.
  - **Holo mosaic:** iridescent metal tiles, three to the bar's height, from the HoloMosaic shader at the auto malign plugin's settings. Tiles flip in behind the rocket; the light and tilt follow the rocket and the pointer; a click flips a wave of tiles.
  - **Gradient blinds:** slanted blinds in a mirrored pink, violet and cyan gradient, from GradientBlinds at its settings, seen as a strip of the panel it would draw at the bar's width. The blinds swing into place behind the rocket; the spotlight follows the rocket and the pointer; a click sends a ripple.
  - **Liquid ether:** a fluid in the LiquidEther colours, simulated across the bar in 1.5 px cells. The rocket pushes a wake through it; after a second without input the auto demo stirs it; the pointer stirs it and a click bursts.
  - **Effect colors:** Original keeps each effect's own colours; Theme colors uses the theme's four colours instead (the mosaic's iridescence, the blinds' gradient, the fluid's palette) and follows theme changes. The terminal takes its colour from Terminal color.
  - Reactivity raises each effect's brightness with the audio; Effect hold and Motion work the same for all.

  ![Log bar effects](docs/pics/logbar_effects.png)
- **The rocket lives in the Re-launch button.** Every flight, a new log line, Release the krack, the start-up fly-by or a Re-launch, starts with it leaving the button to the right and ends with it coming back through the log bar and parking in the button. On desktop it flies straight on from the bar's end into the button; on phones it goes out on the right and comes round from the left. On the way in it turns from the log bar's rocket colour to the button's.
- **Full readout:** click the log bar (it highlights on hover) to drop down the whole log, live: every status line, Release the krack change, error and start-up step as it happens, newest at the bottom. It follows new lines while you are at the bottom and stays put while you read further up. Show all lines, only changes, or only problems; **Copy** puts the shown lines on the clipboard; **Download** saves the debug log file. The readout is 70% opaque over a frosted blur with faint scan lines, and on phones it is as wide as the modules. Click the bar again, click outside, press Esc or × to close it.
- **Same line updating** (only numbers change, such as timers and percentages): the terminal lights up to the right of the text instead of relaunching the rocket. It lingers for 12 seconds after the last line (Theme › Log bar › Effect hold), then fades.
- **Progress:** a percentage in the line fills a progress rule under it.
- **Text colour:** the theme colour with the most contrast against black, with no shadow, so the small letters stay crisp.
- **Motion:** by default the rocket flies even when the system asks for reduced motion. Theme › Log bar › Motion can make it follow the Motion setting instead.

**Undo and locks**

- **What is captured:** any settled change in any module, on any layer, plus Release the krack, preset loads and visualizer drags. Up to 80 steps, in memory for this tab only.
- **Locks:** the lock in each module header keeps that module as it is when you undo or redo; only unlocked modules step back. Locks are remembered in this browser.
- **One module:** ↶ next to each lock undoes only that module's last change. The global undo can take it back.

**Preset manager**

![Preset manager](docs/pics/presets.png)

| # | Part | Use |
|---|---|---|
| 1 | Saved presets | Load, rename, copy the code of, or delete each preset. |
| 2 | Recent Release the krack | The last 20 presses, with **Load** and **Keep**. |
| 3 | Preset codes | Paste a code and **Load code**, or **Copy current** to share the current state. |
| 4 | Cache file | **Export cache**, **Import cache…**, **Clear**. |

- **Project file (.kkv):** one file with the look, your song, its stems, your videos and their places on the timeline, and the timed lyrics. Open it with **Open project…** or drop it on the app. Pictures added to DAO Style or the magazines are not included.
- **Contents:** a preset holds all three layers and the top FX layer, plus video-lane keyframes and routing, and the camera path.
- **Naming:** presets are numbered by default and can be named.
- **Codes:** a single preset can be shared as a text code.
- **Cache file:** the whole set can be exported to a file and imported in a later session. Presets otherwise live only in the current tab.
- **Recent Release the krack:** the last 20 presses, with **Load** and **Keep**. See [Release the krack](#release-the-krack).
- **Deleting:** a preset or the cache is deleted only after an "Are you sure" confirmation.
- **Loading codes:** codes and files are checked on load. Unknown or out-of-range values are dropped or clamped.

**OSC**

![OSC](docs/pics/osc.png)

- **Bridge:** a custom module for **Open Stage Control** (free, open source). Nothing else needs installing.
- **Coverage:** every variable, every Krack'd FX switch and parameter, the Krack'd Vision settings, and the colour settings, for each layer.
- **Address format:**
  - `/kk/a/var/waveH`
  - `/kk/b/fx/bloom/intensity`
  - `/kk/a/vision/geo`
  - `/kk/palette/1`
- **Values:** sent in real units or as 0–1.
- **Feedback:** when on, changes made in the app move the controller's faders.
- **Address list:** downloads every address with its type and range.
- **Bridge security:**
  - It listens only on your computer (127.0.0.1).
  - It accepts only this app, opened from a file, from your computer, or from the hosted site.
  - A pairing code is required within 30 seconds.
  - Only published addresses with numbers or colours are relayed, and the message rate is limited.
  - Nothing received can run code or touch files.
- **Setup:** in Open Stage Control, set **custom-module** to the bridge file and **load** to the layout, then press **Start**. Type the pairing code into the OSC panel and press **Connect**.
- **Phones and tablets:** the OSC button is hidden on phones. A phone or tablet can still be the controller through Open Stage Control's own web page.

**Re-launch**

The rocket button flips to the word RE-LAUNCH on hover. It asks first; then the visualizer glitches to the logo (slices jump with a colour split, then it settles) and stops rendering, the little rocket flies off to the right, and the app reloads as on a first visit, in the original layout.

- **Kept:** the theme, the session time (the clock carries on), Color Palette Select (palette and saved palettes) and Audio Input Calibration on every layer.
- **Cleared:** everything else saved in this browser: layers, module layout and folds, lyrics, looked-up Wikipedia words, Vision presets and the mini game high score. To keep your presets, export them from the Preset manager first.

**Timing:** a reload can't be animated across: the old page stops the moment it goes. So the old page hands the fresh one what it needs, and the fresh page plays the blast-off from its very first frame, while the app is still starting underneath:

- **Rocket:** the big Release the krack rocket, with its random path, size changes, pixel fire and explosion, crosses the whole app (from the bottom up on phones). It is drawn by the rocket's own code in a background worker, so the app loading can't stall it.
- **Rumble:** every module shakes from the first frame, the same press-by-press rumble as Release the krack.
- **Frames for the rocket:** the visualizer doesn't render while the rocket flies (the start-up splash covers it), and the rocket returns through the log bar to its button when the flight ends.
- **Ripple:** it needs the app itself, so it joins as soon as the app is up, already as far along as it would be, in step with the rocket.
- **No black wipe**, on any device.
- **Older browsers:** where a worker can't draw (Safari before 16.4), the same blast-off plays as soon as the app is up.

**Debug log**

- **Download:** from the log readout (click the log bar, then **Download**).
- **Storage:** kept in memory only.
- **Contents:** the download includes the environment, capabilities, current settings and every logged event.
- **Privacy:** nothing leaves the computer unless you download the log and share it.

---

## Interface behaviour

![Minimize](docs/pics/minimize.png)

| Behaviour | Detail |
|---|---|
| Hover scaling | The module under the pointer grows and the others in its column shrink, with no gap left. It starts immediately on hover and takes 0.2 s. It is off on touch screens and narrow windows. |
| Minimize (1, 2) | Click or tap a module's header to roll it up, and again to open it. The other modules in the column take the space. The header's own buttons (undo, lock, layer pages) keep their jobs, and Enter folds it from the keyboard. |
| Fold Export (3) | Clicking the Export header folds it to the right, so the timeline gets the full width. Click the tab to open it. |
| Remembering | Minimize and fold states are remembered in this browser. The first visit and Re-launch open with Krack'd Vision, Krack'd FX, Color Palette Select, Krack'd Theme and Export minimized, and on phones Variable Matrix too. |
| Typed values | Click any number to type a value. On hover the number turns the theme's contrast colour. While typing, a thin box frames it, and the box fades out when the pointer leaves. |
| Motion | Animations follow the system's reduced-motion setting unless Theme › Motion overrides it. |

The 3D visualizer, Export and Timeline modules can't be minimized by height. Export folds to the right instead; on phones it rolls up to its header like the side modules.

---

## Mobile

![Phone](docs/pics/phone.png)

| Item | Phone behaviour |
|---|---|
| Layout | Modules are stacked in one column. **Session** comes first and **Timeline & Waveform** sits directly under the visualizer, so the input and transport are reachable without scrolling. **Audio Input Calibration** comes next, then the other modules. Variable Matrix and Export start rolled up with the other minimized modules. **Pinned** (inside the visualizer window, top right) keeps the visualizer at the top while the modules scroll. With a portrait export framing (9:16, 4:5) the visualizer unpins, fills the width at that shape and scrolls with the app. The page never scrolls sideways. |
| Header strips | Each module's animated strip stays locked to its own module. |
| Stem tools | **Split stems**, **Save stems** and the stem lanes work on phones too, with Spleeter on every phone. On Android, also SCNet, and RoFormer + SCNet where Chrome has WebGPU, downloaded once into the browser's own storage and checked, as on desktop. iPhone and iPad use Spleeter only: SCNet needs more memory than Safari allows a tab. **Audio input preview** works on phones too. Model files stays desktop-only. Long tracks need a lot of memory (about 1.4 MB per second of audio for the four stems), so a phone may run out on very long tracks. |
| OSC | The OSC button is hidden on phones. |
| iPhone and iPad | **Open file** is its own button (iOS blocks file pickers opened from a menu). Audio starts on the first tap, plays with the silent switch on (Safari 17+), and resumes after a call or app switch. **Tab audio** is off: no iOS or Android browser can capture other tabs or apps; use **Mic**. |
| Video | The preview picture is drawn at a maximum of 480 px. |
| Release the krack | Same module in the visualizer's lower right corner, sized for a thumb. The rocket and blast play inside the visualizer window, so scrolling right after a press moves them with it, and every module shakes; instead of the shockwave (which the pinned visualizer can't take cleanly), one ripple runs up the app from the bottom of the screen. |
| Re-launch | The rocket, ripple and rumble run from the bottom of the screen up. |
| Lyrics | The editor fills the viewport. Transcribe uses Whisper, in one worker. |
| Timeline zoom | Pinch on any lane to zoom, two fingers to pan. |
| Hover effects | Hover scaling, the target cursor and the setting highlight are off on touch screens. |
| Game | Its own **Mini game** module at the bottom of the module stack, appearing with one faint ripple up the app, and a glow on the bottom edge of the screen until you scroll to it. Touch controls: drag to steer, auto-fire while touching. |

---

## Security and privacy

| Measure | Detail |
|---|---|
| Local processing | Audio, video and images are read from your computer and never uploaded. |
| Content Security Policy | Connections are allowed only to your own computer (OSC), this site, the pinned runtime path on jsDelivr, the repository's raw files, the Spleeter, Whisper, Parakeet, Mel-Band RoFormer, SCNet and Depth Anything model folders on Hugging Face, and Wikipedia's API address (used only when Lyrics › Page text is set to Wikipedia). |
| Runtime integrity | ONNX Runtime Web 1.31.1 files are checked with SHA-256 (SRI) before use. |
| Model integrity | Each Spleeter, Whisper, Parakeet, RoFormer, SCNet and Depth Anything model must match its published SHA-256, whatever its source (the Whisper vocabulary, its git object id; the Parakeet vocabulary, its contents). A changed file is refused. |
| Models | Spleeter and Whisper are kept in `models/spleeter` and `models/whisper-base` once the working folder is open (the browser's private storage on phones) and checked against their SHA-256 before use; otherwise they stay in memory for the session. Parakeet (1.3 GB), Mel-Band RoFormer (464 MB), SCNet (13 MB) and Depth Anything V2 Small (27 to 99 MB, depending on the device) are saved once in the working folder you chose (or the browser's private storage for this site); on Android phones RoFormer and SCNet are kept in the browser's private storage for this site, nowhere else. |
| Wikipedia | Off by default. When on, only the lyric word is sent, with no cookies or referrer. Replies are read in a worker and drawn only on the canvas, never inserted as HTML. |
| Head layer | The mouth module and dictionary load from this site (or the repository at a fixed commit) and must match their published SHA-256. Built on GitHub Actions from `tools/mouth`. |
| Embedded libraries | three.js r128 (unchanged) and the fonts are embedded in the file. |
| Settings | Stored only in this browser (localStorage): settings, lyrics, looked-up Wikipedia words. |
| Autosave | Stored only in this browser (IndexedDB): your settings and the loaded track. Turn it off in the Preset manager. |
| Trend updates | Off by default. On, or with **Check now**, the app reads one text file (`trends.json`) from this repository, with no cookies or referrer. It is size-limited, checked, and shown only as plain text. |
| Presets | Codes and files are checked on load, so unknown keys and out-of-range values are dropped or clamped. |
| OSC | See [OSC](#header). |

---

## Hosting and model files

| Item | Detail |
|---|---|
| `index.html` | The app. |
| `trends.json` | Short-video figures for the Canvas builder. Optional: a copy is built into the app. |
| `vocals / drums / bass / other.fp16.onnx` | Spleeter 4-stem models (about 19.7 MB each). |
| `whisper-base/encoder_model_quantized.onnx` | Whisper base encoder, 8-bit (23.2 MB). |
| `whisper-base/decoder_model_merged_quantized.onnx` | Whisper base decoder, 8-bit (53.7 MB). |
| `whisper-base/vocab.json` | Whisper vocabulary (1 MB). |

The app looks for each model in this order, and checks every copy against its checksum:

1. **The site the page is served from.** On GitHub Pages, `index.html` sits next to the Spleeter models and the `whisper-base` folder.
2. **This repository's raw files** (main branch), for copies opened from a file. The checksums, not a commit, guarantee the files.
3. **Hugging Face**, as a last fallback, pinned to a commit.

Models are fetched when a tool runs (Split stems, Transcribe) and kept in memory for that session only. The ONNX Runtime files (about 12 MB) are fetched from jsDelivr, pinned to version 1.31.1 and checked with SRI.

To host your own copy:

- Put the files above in the repository root, with the same names. Upload them as normal files, not with Git LFS: GitHub Pages serves LFS files as small pointer files, which fail the checksum.
- Enable GitHub Pages: **Settings › Pages › Deploy from a branch › main › / (root)**.

---

## Roadmap

- Updates as feature requests and bug reports come in.
- More theme and reactive element options.
- More waveform modes, with settings for each.
- Lyrics as keyframes on the timeline, and a Lyric reactivity source (a pulse on every sung word).
- An offline dictionary (Open English WordNet) as a Wiki page text option that never goes online.
- A desktop app (under consideration): the same app in a native wrapper, adding NDI out, second-screen output, stems on the GPU without browser limits (room for larger models such as Gabox's Mel-Band RoFormer FV4) and FFmpeg export (ProRes, 10-bit HEVC). The web version stays the main one.

---

## Credits and licences

| Component | Licence |
|---|---|
| KracKill$ Vision | See `LICENSE` (Apache-2.0) |
| Spleeter models (Deezer) | Apache-2.0 |
| Whisper base (OpenAI), ONNX export by onnx-community | MIT |
| Parakeet TDT 0.6B v3 (NVIDIA), ONNX export by istupakov, WebGPU package by striimit | CC-BY-4.0 |
| Mel-Band RoFormer vocals (Kimberley Jensen; architecture by ByteDance; code by Phil Wang and ZFTurbo), ONNX by audiojs | MIT |
| SCNet (Weinan Tong et al.; checkpoint via ZFTurbo's Music-Source-Separation-Training), int8 ONNX by audiojs | MIT |
| Wikipedia article text (only when Lyrics › Page text is set to Wikipedia) | CC BY-SA 4.0: credits saved with each export |
| CHIMERA (Jameson Hodge): head renderer and articulation, in the Head layer | MIT |
| CMU Pronouncing Dictionary | BSD-2-Clause |
| AV Hershey Simplex (Stewart C. Russell, from Allen V. Hershey's strokes) | CC0 1.0 |
| ONNX Runtime Web | MIT |
| three.js r128 | MIT |
| Anton (The Anton Project Authors) and Instrument Serif (The Instrument Serif Project Authors), Canvas builder | SIL Open Font License 1.1 |
| Permanent Marker (Font Diner), Canvas builder | Apache License 2.0 |
| UnifrakturMaguntia (j. 'mach' wust, after Peter Wiegel), Scripture look | SIL Open Font License 1.1 |
| UnifrakturCook (j. 'mach' wust, after Peter Wiegel) and Grenze Gotisch (Omnibus-Type), Scripture capitals and k, x | SIL Open Font License 1.1 |
| Depth Anything V2 Small (Lihe Yang et al.), ONNX files by onnx-community, Z depth effect | Apache-2.0 |
| Depth Anything 3 Mono Large (ByteDance Seed), 4-bit ONNX file by Jens Duttke, photo depth | Apache-2.0 |
| Video Depth Anything Small (ByteDance), ONNX file by looplj, steady clip depth | Apache-2.0 |
| Magazine photos in `mags/` (Smithsonian Open Access, The Met Open Access, Library of Congress, NASA; list in `mags/CREDITS.md`), Magazine look | Public domain / CC0 |
| Stock photos in `mags/` (Pexels, Kaboompics, Unsplash; marked in `mags/CREDITS.md`) | Each site's free licence (not public domain) |
| The Delineator, 1924 (Internet Archive scan): illustrations, article text and paper grain in `mags/`, Magazine › Vintage | Public domain |
| King James Version text (eBible.org, CrossWire Bible Society), Scripture look | Public domain |
| Rajdhani (Indian Type Foundry), Share Tech Mono (Carrois Type Design), via @fontsource | SIL Open Font License 1.1 |
| DSEG7 Classic Light (keshikan), session clock digits | SIL Open Font License 1.1 |

Game sprites were supplied by the project owner and traced to vector outlines.

The interface effects were written for this app after these references:

- React Bits Target Cursor, Tech Text and Faulty Terminal
- React Bits Pro Twilight Lines
- React Bits Backgrounds (reactbits.dev), for the Backgrounds module: original GLSL written after them, no code copied
- Holo Mosaic (from the auto malign plugin), Gradient Blinds and Liquid Ether

---

## Get involved

KracKill$ Vision is free and ongoing. If you build presets you are proud of, share them as preset codes or a cache file from the Preset manager: good ones may ship as built-ins in future updates. Bug reports (with a debug log from the log readout's Download, if you can), feature requests and general positivity are all welcome. Open an issue at [github.com/whatiphmedia/KracKill-Vision-v1.0](https://github.com/whatiphmedia/KracKill-Vision-v1.0/issues).

---

## Change log

### 1.11.0

- **Head:** a low poly head, an eyes and teeth mode, grills, fangs, new eyes, nine effects and copies of the head.
- **Depth points:** a photo or clip stands in the 3D space as dots, a surface or lines, and the sound moves through it. In Video › 3D space and Custom › Depth.
- **Photos:** depth is worked out at higher detail, with an optional sharper model on computers.
- **Clips:** an optional steady depth model on computers.
- **Liquid chrome:** seven more metals.
- **Volume:** sliders in dB, Ctrl+click for 0 dB, and volume no longer changes the picture.
- **Listens to:** a shape, or each of its bands, can follow the full song or one stem.
- **Tour:** slower, loops the drop, and has light sounds.
- **Lock:** the viewer is locked in place by default.
- **Faster interface:** about half the work per frame, on computers and phones. The log bar's glow and its slider are gone.
- **Windows app:** first test version, on the [Releases](https://github.com/whatiphmedia/KracKill-Vision-v1.0/releases) page.
- **Smoother:** Particles, Tracking and backgrounds no longer pause the picture when first switched on.
- **Fixed:** shapes driven by drums or bass stayed still in frame by frame exports.

### 1.10.0

- **First visit:** a 90 second tour, a Quick start page with 12 looks (lyrics, DAO Style, Head, 3D models), and the palette, timeline and Export open by default.
- **Get lyrics:** one press lifts the vocal and writes the timed words.
- **Lyrics:** moving a word's start or end keeps its length (**Nudge** unlocks it), new text keeps the old timing, and one press corrects a word everywhere.
- **Files:** the folder button, at the top and beside Export render, lists your exports, newest first.
- **Find:** press `/` and type any setting, effect or button.
- **Project files:** the look, song, stems, videos and lyrics in one file.
- **Exports:** frame by frame on computers too, and a cancelled or failed render keeps its finished part.
- **Stems:** Acapella only skips the other stems, a loop can be split on its own, and memory and time show first.
- **Reaction:** levels are set to each new song, plus one smooth to punchy control.
- **Animated 3D models (computers):** GLB and glTF animations play, as looping blocks in the video lanes.
- **3D models:** they react more clearly, and can bend, twist and stretch.
- **Camera:** a lock that follows the shape, and zooming out no longer drifts away.
- **Encyclopedia pages:** pictures sit beside the text, grow with it and run off the frame.
- **Graphics restart:** the picture comes back by itself.

### 1.8.0

- **3D models match the file:** true proportions, real outer normals, and dots that follow the shape, arms and legs included.
- **More file types:** GLB, glTF, STL, PLY and FBX as well as OBJ. Drop one on the visualizer or use **Import 3D model** in Variable Matrix › Custom.
- **New model settings:** Fit, which way is up, size, and hide the far side.
- Big models load in the background.

### 1.7.0

- **Layer stack:** each slab shows its layer's live picture.
- **Layers tab:** sits above the Krack tab, and its window is only as tall as its contents.
- **Effect previews:** rest the pointer on an effect, or press and hold it on a phone, and a picture of it pops out.
- **Faster effects:** color effects that sit next to each other are drawn in one pass.
- **Smoother switching:** effects are prepared in the background when you open their group, so switching one on doesn't stop the picture (in browsers that support it).
- **Stems:** SCNet downloads half as much on devices without a usable graphics card.
- **Backgrounds:** the layer buttons in the header are gone. Drag **BG** in the layer stack instead.

### 1.6.0
- **Layers moved out of the picture:** one layer stack for order, on and off, blend and opacity. A drawer on the viewer's edge on computers, a folding section under the picture on phones.
- **Z depth rebuilt:** far faster, starts while the clip plays, and uses the depth your phone recorded when the file has it.
- **Photos** load on video lanes as looping clips.
- **8 new effects** in their groups, and faster Bloom, Lens blur, Star glow, Volumetric light and Shrinkwrap.
- **Settings window** for the active effects, over the viewer. Variable Matrix now shows every setting of an effect, menus included.
- **Fewer duplicate controls:** Loop and All off do two jobs (press or hold), one reset for the theme extras, Lens and Edge detect each combine older effects, Krack'd Vision keeps its sliders in one place. Older presets keep their look.
- **Timeline** folds and no longer resizes on hover. The mini game is off by default.
- **Fixed:** sliders in Krack'd FX covered other effects.
- **OSC:** existing addresses still work. Export the layout again to get the new settings.

### 1.5.0
- **Autosave:** the session is kept in your browser and offered back next time. Turn it off in the Preset Manager. Videos and split stems have to be added again.
- **4K export:** 2160p, rendered frame by frame. Needs a device that can encode it.
- **Release pack:** one press makes 16:9, 9:16 and 1:1 videos plus a silent loop for Spotify Canvas.
- **Canvas builder:** text, logos, a record and a player over your exports, placed once for every shape. 18 borders, 22 layouts, entrances and loops for all of them, safe areas for TikTok, Reels, Shorts and Spotify, and suggestions made from your track.
- **Trends at a glance:** the Layouts tab shows what short video is doing this month, with sources. Monthly updates are off by default. When on, the app reads one small text file from this repository. Nothing is sent.
- **Film your clips:** shot lengths from your song's tempo, tips for the layout you picked, and checks on the clips you load.
- **Before and after** shows your raw clip next to the styled one. MOV clips can be loaded.
- **Lighter when still:** the viewport rests when nothing in it moves.
- Frame-by-frame exports render several frames per turn and keep going in a background tab.

### 1.4.1
- **Faster:** the interface takes about half the time per frame that it did, or less.
- **Steady frame rate:** if the viewport can't keep up, its resolution steps down, then back up when there is room. Exports are not affected.
- **Less graphics memory:** most effects buffers no longer carry a depth copy they never used.
- **Gaussian blur:** 14 samples per pixel instead of 49, same look.
- **Long exports:** finished seconds are handed to the browser as they are encoded, so memory use stays lower.
- Closing the tab during an export now asks first.
- Control pictures redraw after the window is resized.

### 1.4.0
- **Particles:** rebuilt. Particles flow off the waveform and live out their whole path. Up to three planets pull them in. Trails run along the waveform's lines, with every nth line, offset, direction and start point. Presets and a Randomize for this effect only.
- **Lyrics in the particles:** timed words run along the lines, form from particles, or stream as tiny repeated words. Each word keeps its text, color and orientation from launch to finish.
- **New controls:** every setting is one bar with a jack beside it. Plug in a sound or LFO and the bar shows how far it reaches. Tap a number to type it or roll its digits.
- **Pictures you can drag:** time, noise, position, turn, spin, camera, bend, dots, mirror wheel, gain, tempo and LFOs. Bars you haven't changed stay folded under them.
- **Hold to reset:** hold the button until it fills.
- **Krack reels:** after a release, tap the shape, effects or view to keep it through the next one.
- **Palettes:** 50 new presets, grouped by mood in Color Palette Select.
- **Wave limits:** a floor and a ceiling for the wave, set on a small live graph in Variable Matrix, Motion.
- **Wave direction** (Tunnel, Sphere, Ring): out, in, or auto, so the wave rises toward you when the camera is inside.
- **Word steadiness:** words glide on the wave instead of jittering.
- **3D video:** a video layer can sit in the 3D grid, with depth, turn, tilt and size. DAO Style photos pass in front of and behind it.
- **Every Nth line** works on both axes, for the waveform, trails and tiny words, with a choice of which axis it applies to.
- **Tooltips:** a short hint on hover for every control, on computers. Turn off in Krack'd Theme.
- **Head:** Max wave displacement limits how far sound bends the head.

### 1.3.15
- Reactive wake uses the interface theme's two accent colours.
- Base level line is 3 px wide, in a contrasting theme colour.

### 1.3.14
- DAO Style: each blob is one plane. Photo, box, reticle and label draw on it together, so nothing overlaps or drifts apart.
- Fixed the pixel dither where two photos mixed on one card.
- Connection lines run in true 3D and hide behind photos.
- Sharper depth sorting (32-bit depth).
- Datamosh lands on the front-most photo, pixel by pixel.
- Removed the Fragments "Shards" option. DAO preset starts with mosh off.
- Faster: labels redraw a few per frame; under 3 ms a frame at max settings.

### 1.3.13

- **DAO Style:** photos that cross each other now cut cleanly, each pixel showing whichever photo is in front (they used to draw over one another, which looked like noise), and blobs spawn in their own depth slots so fewer of them land inside each other.

### 1.3.12

- **Viewer camera in true 3D:** right-drag pans in the camera's own plane (through Z too), and scrolling in past the closest zoom flies on through the workspace; camera keys and paths keep the new depth.
- **DAO Style:** the photo space runs along the grid from just past the camera's home position back toward the grid's far end, so photos travel past the camera; photos spawn level; Waveform can be hidden; Mode, FX preset and Waveform sit at the top of the Tracking settings. Fixed: blobs glitched (looked like noise) when Glitch was None.
- **Reactive variables:** a variable that follows a source shows a thin wake strip under its slider: bars rise where the live value is and lean the way it moves; their colour blends between two of the layer's palette colours (the first and last usable ones) by intensity, leans further toward the second the faster the value moves, flashes brightest where it speeds up, slows or turns, and fades to white behind it.

### 1.3.11

- **DAO Style:** uses the viewer's own camera (its separate camera moves are gone), photos keep their facing, and boxes, labels and links sit exactly on their photos (same frame, roll, tilt and warp). Settings show only what applies; DAO Style alone skips the frame detection.

### 1.3.10

- **DAO Style in 3D:** photo blobs live in the viewer's grid and keep their own paths, so the camera can walk round them; boxes, labels and connections are drawn in 3D; datamosh projects from the front onto the first two photos; Fragments (crops, one photo shattered); per-blob looks and colours; Add blend.
- **Tracking settings** moved to Variable Matrix, in groups; Krack'd FX keeps a short pointer.

### 1.3.9

- **Tracking › DAO Style:** photo blobs in 3D with blob motion, camera moves, glitches, looks, colour effects, datamosh and z warp; FX presets and a Randomize button for just these variables. After FLAW by be.of.dao.
- **Your pictures:** image files or a .zip, for DAO Style and the magazine looks.
- **Variable Matrix › FX:** each effect's variables start under a numbered header block.

### 1.3.8

- **Modern:** the sung word reads what lies behind it. Over dark areas it gets a light fill with a dark outline; over bright photos, a dark fill with a white outline. Light photos no longer hide the white fill. The fill leans toward the marker or palette colours by a random amount, up to Color amount. The outline varies from 2 to 10 px.

### 1.3.7

- **Lyrics:** aging comes before colour, on every look, and changes with each cut. The sung word keeps its highlight; a **Sung word** toggle lets Color amount apply to it too.
- **Motion:** Steps and Smoothing now sit at the top of the lyric variables. With Smoothing off, drift holds through each cut.
- **Shake pad:** centred by default (no shake), and it draws the live viewport while shaking.
- **Magazine:** ink bleed follows Paper aging. Modern ages like old office prints: faded CMYK ink, photo colour smudging into the margins, inky fingerprints. On dark boxes or photos the sung word turns white with an outline. Center the sung word at full stays tight at any text size.
- **Ransom:** below a note size that fits the line, the words switch to torn strips.
- **Scripture:** border vines and leaves stay inside the margins; none are cut off at the page edge or the text block.
- **Edit lanes:** zoom moves in 0.2 steps and speeds up while held; fast Ctrl/⌘ scrolling zooms a little faster, then resets.
- **Speed:** the photo pack keeps only a small working set decoded (about 136 MB instead of 520 MB on desktop).

### 1.3.6

- **Lyrics:** Color amount, Paper aging (grunge paper) and Subjects for Encyclopedia and every Magazine style; Encyclopedia pages can show a photo thumbnail.
- **Magazine:** the look is now Magazine, with styles Ransom, Modern and Vintage.
- **Vintage:** pages change on every cut again (a cached photo list kept it on the contents page); much faster cuts.
- **Speed:** every look now draws a cut within one 60 fps frame at maximum settings (20 cuts per second, all amounts up, Center the sung word on), in preview and export; Center the sung word paints only what is on screen; Scripture's illuminated initials are cached.
- **Ransom:** Paper aging touches only paper (the note, pages, letters, strips); the desk and scissors get colour and the vignette only. One pair of scissors per lyric line.

### 1.3.5

- **Magazine pages:** Vintage is rebuilt as 1924 magazine pages (spreads on wide frames), with real illustrations, text and paper from The Delineator; Center the sung word; marker colour on this tab.
- **Photos:** about 130 more photos in the pack, with Health and Civic topics; article text kept neutral.
- **Ransom:** the desk stays modern.
- **Lyrics:** the Encyclopedia tab shows only its own sliders; a fixed layout where text could overlap on wide frames; Magazine pages load their photos on their own.

### 1.3.4

- **Working folder:** saves are sorted into exports/<song>, stems/<song>, lyrics, presets, logs, tools and models, with names that carry the song, preset, session and date.
- **Models:** Spleeter and Whisper are kept and checked like the other models instead of downloading every session.

### 1.3.3

- **Ransom:** the desk no longer bounces on each cut; amount controls for magazines, note size, loose letters, clippings and letter backing; with no note, words sit on torn paper strips; Magazine is now a Ransom style.

### 1.3.2

- **Magazine look:** a new lyric look; a full magazine page on every cut, set from the lyrics with the sung word highlighted.
- **Ransom:** the desk changes on every cut; real paper creases instead of drawn lines; torn-out pages, page edges and photo captions.

### 1.3.1

- **Backgrounds:** layer buttons in the header pick its place (bottom layer by default); the module folds and locks.
- **Ransom:** Desk background with lined writing paper, four real-looking wooden tables, laid-out magazine pages with public-domain photos, scissors and loose letters; printed, torn and creased letter scraps; Add scans and photos.
- **Scripture:** the gold sheen and paper no longer glitch on some graphics cards; in Choppy mode the sheen steps along its sweep instead of jumping.

### 1.3.0

- **Backgrounds:** new module with 19 reactive GLSL backgrounds, every setting mappable to audio, its own FX page and a movable BG layer.
- **Shapes:** Spiral merged into Helix, now a twisted plane with a wiggle that no longer overlaps; noise along the surface normal keeps edges on every form except Sphere, Ring and Volume; smaller default sphere size.
- **Krack'd FX:** Sphere particles (dust emitted from the spheres, with float, swirl, gate and flash) and Motion blur (blend frames or light trails).
- **Z depth:** every frame is processed up front, like stems.
- **Cameras:** 22 path presets, 15% further back, all looping without a cut.
- **Krack'd Vision:** sliders grouped and tidied.
- **Lyrics:** Ransom look.
- **Layers:** dragging a row no longer breaks the layer order.

### 1.2.0

- **Shapes:** Plane lifts like a terrain; Time length grows back from a fixed front (up to 200×) for vanishing-point planes and tunnels; no noise on Plane, Tunnel and Custom edges; true, evenly spread Sphere with pole axis and pole opening; seamless Ring with twist; Helix pushes off its surface; Spiral stretches down with Time length and wiggles; Custom cut-out and 3D model (OBJ) forms.
- **Cameras:** one per layer; realistic shake with frequency, randomness, steps, smoothing, random timing and seed (shared with the lyrics shake); camera path presets and saved paths; auto keys hollow, yours solid.
- **Krack'd FX:** blend and mix on every filter; trigger source on beat filters; blur areas; Z depth (Depth Anything V2 Small); Vignette replaces Lens circle; new types and controls on Reeded glass, Pixel sort, Slit-scan, Bouncing text, Shockwave and a dozen others; Datamosh blocks to a quarter of the frame.
- **Audio:** sources scale to their full range; adaptive beat and hit detection; drums read as hits and bass as sustained low end, and a near-empty stem no longer copies another; auto-calibrate sets tilt and floor from the noise floor; default bands cover 20 Hz to 20 kHz; exports follow Audio input preview.
- **Timeline:** tempo grid (1 to 1/8 beat) with snapping.
- **Visualizer:** horizontal-only or vertical-only lines and dots; Dots Y = semitone bands is an on/off switch; line opacity 100% by default.
- **Lyrics:** drift follows Steps and Smoothing; Scripture changes only on the steps like the other looks; legible Scripture capitals; words with accents, other scripts and symbols no longer drop out.
- **Header:** Liquid ether is more visible when idle.
- **Stability:** one bad frame no longer stops the render loop.

### 1.1.3

- **Stem split heads-up (phones and tablets):** a popup warns when splitting starts, with Got it and Cancel split.
- **Everything pauses while splitting (phones and tablets):** the visualizer loop, log bar and CSS animations now stop too, and resume when the split ends.

### 1.1.2

- **Faster stems on phones and tablets:** while stems split, the visualizer, header animations and clock pause so the GPU goes to the models; SCNet uses 2× overlap instead of 4× (about half the time).
- **Mini game:** removed on phones and tablets.

### 1.1.1

- **One header animation:** the UI animation choice now drives the log bar too (its own Effect menu is gone); the log bar's Holo mosaic is two tiles tall.
- **Liquid ether:** new Side sway setting (Off, Slow, Original) for the header strips; Slow is the default.
- **Visualizer:** the centre column is sized so the viewport is 16:9.

### 1.1.0

- **Header strips:** Holo mosaic is two tiles tall, Gradient blinds match in every header, Liquid ether runs slower.

### 1.0.12

- **Header animation:** Holo mosaic, Gradient blinds and Liquid ether join Twilight Lines in every module header strip, on computers and phones.
- **Stems on Android:** when the browser's storage can't be used, RoFormer + SCNet downloads its models for the session instead of asking for a working folder; the reason goes in the debug log.

### 1.0.11

- **Log bar effects:** Theme › Log bar › Effect adds Holo mosaic, Gradient blinds and Liquid ether next to the faulty terminal, each in its own colours or the theme's (Effect colors).
- **Keyframes:** any setting of a lane's layer can be keyframed, with no video loaded.

### 1.0.10

- **Lyrics layer:** the viewport's Wiki source and Variable Matrix category are now **Lyrics**; **Page look** adds **Scripture** (written lines or real King James passages, a larger gold word on a painted ground, Scripture, Knight and Fantasy variants, with crowns, crests and broad swords), an illuminated manuscript page with the sung word in gold leaf, diamond-patterned initials and bars, vines, painted scenes, gold shimmer, aged paper and ink bleed, all changing together on each cut.

### 1.0.9

- **Head layer:** CHIMERA's 3D head sings the timed lyrics, built from the layer's waveform or in CHIMERA's look, with words at the mouth (word or line), face hold, X-ray, look at camera, exaggerate, mouth echoes and male / female / child voices.
- **Top FX layer:** a separate Krack'd FX chain over the whole composition, fixed above all layers; its settings can follow the music (Variable Matrix › top).
- **Lock:** keeps the viewport in place on computers; on phones it replaces Pin.
- **Cleanup:** duplicate controls removed (the viewport's a b c chooser, Spectrum display in Variable Matrix); clearer mask labels.
- **Micrographics:** rulers follow the camera, with a Z depth axis and a camera readout.
- **CHIMERA palette** added.

### 1.0.8

- **SCNet stems:** cleaner drums and bass (13 MB, any device); **RoFormer + SCNet** for the best split.
- **Phones:** SCNet and RoFormer + SCNet on Android (models kept in the browser's storage); Audio input preview on all phones.
- **Stem lanes as drivers:** each stem's level auto-scaled, so stem sources in Variable Matrix swing fully.
- **Fix:** SCNet switches to the CPU if the GPU fails. iPhone and iPad keep Spleeter only (SCNet needs more memory than Safari allows a tab). The log shows the build time. The clock redraws its lines and rings if iOS clears them under memory pressure.

### 1.0.7

- **iOS:** Open file works (own button), audio unlock and silent-switch playback, resume after interruptions; tab audio disabled where browsers can't capture it.
- **Export quality:** Small / Standard / High bitrates with a size estimate, replacing unbounded constant quality (much smaller files).
- **9:16 framing:** the viewport takes the export aspect ratio; effects, overlays and Krack'd Vision fit portrait.
- **Preview:** its own always-on-top window on computers (the viewport pauses meanwhile); on phones the viewport is the preview and portrait framing scrolls with the app.

### 1.0.6

- **Cleaner stems:** RoFormer + Spleeter on computers (a Mel-Band RoFormer vocal, then Spleeter on the rest), downloaded once into the working folder.
- **Load stems…:** use stems made in UVR or anywhere else.
- **Fix:** Transcribe and Auto-time now read the vocal stem (they were reading drums after a split).

### 1.0.5

- **Parakeet lyrics transcription** on computers: much more accurate than Whisper on sung vocals; downloaded once into the working folder.
- **Working folder** for everything the app saves; the old folder settings are gone.
- **Lyrics editor** docked in the viewport; typed times and press-and-hold − / + (0.01 s, growing to 0.25 s).
- **Per-module undo**, beside each lock.
- **Waveforms zoom** with the timeline for exact loop points.
- **Space** plays and pauses only; Enter activates controls. **Hide** on the mini game.

### 1.0.4

- **Phone export is frame by frame:** no skipped or repeated frames; the preview drops frames only if the phone falls behind.
- **Export matches the viewport:** the desktop viewport renders on the export's pixel grid, waveform lines keep their weight at every size, and colours are tagged so players show them as rendered.
- Decorative animations pause during export.

### 1.0.3

- **Phone export fixed:** it froze because the export window opened as a new tab. It now runs in the viewport, framed to the output's aspect ratio, with one render pass, the screen kept awake and lighter encoding.
- The version shows in the header.

### 1.0.2

- **Audio:** tempo detection, tap and typed tempo; two beat-synced LFOs per layer as sources for any variable or Krack'd FX setting.
- **Undo / redo** for every change, with a lock per module.
- **Krack'd FX** look the same at every resolution, aspect ratio and in the preview.
- **Colour space** setting (sRGB, Rec.709, Display P3) for exports; colours tagged correctly.
- **Export:** higher quality H.264 for blur and fast motion; **Stems** saves the exported section's stems; side files go in one folder with the video.
- **Video lanes:** each clip can loop on its own clock, and loops by itself when dragged past its end.
- **Timeline:** scroll or pinch on any lane to zoom.
- **Modules:** click a header to fold or open it; the arrow buttons are gone.

### 1.0.1

- Re-launch keeps theme, session time, palette and audio calibration, and plays the blast-off from the fresh page's first frame.
- Rockets: bent plume, theme-coloured smoke, gravity dust, lighter drawing; the header rocket parks in the Re-launch button.
- Visualizer controls in one row; Wiki cuts up to 20 a second, centred word, choppy shake.
- Phones: shorter start layout and stem splitting.
- The mini game runs until you lose.
- Anything off screen, folded or covered stops drawing, holding 60 fps.

### 1.0

First release.
