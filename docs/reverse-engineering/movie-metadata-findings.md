# Shipped movie metadata

Read-only metadata inspection of the 13 indexed movie files in the installed
Septerra Core directory, using FFprobe n9.0.2. The command selected only
container and stream metadata (`format_name`, duration, codec, dimensions,
pixel format, frame rate, sample rate, channels, and channel layout). It did
not write or extract any movie data.

All 13 files are recognized as QuickTime/MP4-family containers with one video
stream and one audio stream:

- Video: Sorenson Video 1 (`svq1` / `SVQ1`), 320 pixels wide, 15 fps,
  `yuv410p`; height is 192 or 240 as listed below.
- Audio: QuickTime IMA ADPCM (`adpcm_ima_qt` / `ima4`), stereo, 44,100 Hz.
- Durations range from 13.4 to 120.4 seconds.

| Indexed filename | Video height | Duration (seconds) |
|---|---:|---:|
| `M1.DB` | 240 | 120.400 |
| `M2.DB` | 192 | 85.533 |
| `M3.DB` | 192 | 21.733 |
| `M4.DB` | 192 | 34.600 |
| `M5.DB` | 192 | 40.000 |
| `M6.DB` | 192 | 16.600 |
| `M7.DB` | 192 | 20.267 |
| `M8.DB` | 192 | 46.267 |
| `M9A.DB` | 240 | 86.467 |
| `M9B.DB` | 240 | 88.733 |
| `MONOLITH.DB` | 240 | 19.267 |
| `topware.db` | 240 | 13.400 |
| `valkyrie.db` | 240 | 19.333 |

This is local container/stream metadata, not REA Evidence and not a runtime
playback test. It establishes codec requirements for later backend evaluation;
it does not select an FFmpeg binding or prove that an implementation can
decode or present these streams correctly. The original installation remains
the external source. No movie bytes, user saves, or runtime output were copied
into this workspace.

Re-derive from the external installation with FFmpeg/FFprobe and a metadata-
only `-show_entries format=...:stream=... -of json` query. Do not use stream
copy, frame extraction, or output-file options.
