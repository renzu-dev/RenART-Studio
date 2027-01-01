# RenART Audio 0.11.0

**Linux x64** — See [Linux setup](LINUX.md) for dependencies and compatibility. Start `./renart-audio` from the extracted folder. Install the distribution’s FFmpeg package for media processing. The .exe paths below apply to Windows.

Open **Audio** in RenART Launcher or run **Apps/Audio/RenART-Audio.exe**. Audio starts on Home with recent sessions, an import button and a built-in example. No account or downloads are required for the example, recording, playback, WAV editing or project files.

## Try a mix in one minute

1. Choose **Open example**. **After Hours** contains five tracks at 120 BPM. Press **Space** to play.
2. Click **S** on Electric keys to hear the keys alone. Switch **FX on** to **Bypassed** and listen for the echo. Click the same buttons again to restore the mix.
3. Drag from 00:04 to 00:08 on the ruler and press **L** to loop those four seconds. Choose **Export range** and **Stereo WAV** to make a short soundtrack. Click the ruler once to clear the range.
4. Save a copy with **Ctrl+S**. The original example is always available on Home.

## Record a voiceover

Select an empty track or click **+ Add track**. Click the ruler to position the playhead. Press **R** or the red circle and confirm the microphone and track. Playback pauses. The timer turns red and the input meters show your level. **Space**, **Esc** or Stop keeps the take. To discard it, use **Ctrl+Z**. Save before closing.

Audio uses the Windows default mono microphone at 48 kHz and the default stereo output. If a device will not open, check Windows Sound settings, desktop microphone access and other programs using the device. There is no live monitoring, simultaneous backing track or latency compensation in this preview.

## Edit and mix

- **Open** starts a new session from a file. **Import** adds media at the playhead, using the selected track if empty and new tracks otherwise. You can drop several files to stack them. Opening a RAUDIO project replaces the session after a save prompt.
- Drag a clip horizontally or to a different track. Drag either edge to trim. Zoom in for short clips. Click the ruler, then press **S** to split the selected clip. Double-click a clip to split at the pointer.
- Use **Ctrl+C**, **Ctrl+X**, **Ctrl+V**, **Ctrl+D** and **Delete** to copy, cut, paste, duplicate or remove a clip. Duplicate adds a copy after the original. Edits preserve the source. **Ctrl+Z** undoes an edit and **Ctrl+Y** restores it.
- Overlap the ends of two clips on one track, select the later clip and click **Crossfade**. The overlap becomes a linear fade out and fade in. Set the overlap again after moving clips. **Reverse** flips the selected audio. **Normalize** sets gain from the unfaded source peak, targeting −1 dBFS before effects.
- Select a track by name. **M** mutes it and **S** on the track solos it. **F2** renames it. The three-dot menu also resets or deletes a channel. The inspector has track gain, stereo balance, low and high shelves, compression and two echo taps at 250 and 500 ms. The FX button bypasses processing while preserving settings.
- Shift-drag a slider for precision. Click a value to type, Ctrl+wheel to nudge or double-click the slider to reset. **Esc** cancels a drag. Clip gain and fades are independent of track processing. Reduce the master level if peaks reach the end of the meter. Samples over full scale clip on output.
- Wheel over the timeline to zoom at the pointer. Shift+wheel pans. Use the bar below the tracks to navigate. Scroll the track headers or Ctrl+wheel over the timeline for more tracks. **F** fits the session. **Home** jumps to the beginning. Left and right move 10 ms or one second with Shift.
- **G** toggles sixteenth-note snapping. Click the BPM field to change grid spacing. Tempo does not stretch audio. **L** loops the range or whole mix. A selected range starts with fresh effects and ends at its boundary. A full export includes the echo tail.

## Save and deliver

**Ctrl+S** writes an editable RAUDIO session with source audio embedded. **Ctrl+Shift+S** writes a new copy. Undo history, playback position and temporary ranges stay out of the file. A trimmed clip retains its original audio, including material outside the audible section. Share a rendered mix when someone should only hear the edit. Save often, especially after recording. There is no automatic crash recovery.

**Ctrl+E** opens the export menu. Stereo WAV works directly in RenART Video with **+ Audio**. For FLAC or 256 kbps MP3 output and compressed media input, install FFmpeg on PATH or put ffmpeg.exe beside RenART-Audio.exe. Only the first audio stream is imported. A mix uses the current mute, solo, effects, master and range settings. Export runs in the background from the settings at the time you start it.

Choose **Full track stems** and enter a new folder name. Each nonempty track becomes a separate stereo WAV starting at zero with edits, gain, pan and effects printed. Stems ignore mute, solo, the selected range and the master. Shorter tracks end at their own tails. Check levels on individual tracks. Keep the WAV files with **Mix.rpp** for REAPER or **Mix.lof** for Audacity. These are basic export-only arrangements of rendered tracks. The original cuts and adjustable effects remain in RAUDIO. Inspect the stem positions in the receiving editor.

The preview holds 24 tracks, 512 clips, 30 minutes of unique decoded source audio and up to one hour on the timeline. The working format is 48 kHz stereo with 16-bit source samples and floating-point mixing. High-resolution inputs convert on import. See [file compatibility](INTERCHANGE.md#audio) for limits.
