# Movie backend evaluation — 2026-12-02

## Result

The installed FFmpeg 9.0.2 build advertises decoders for both codecs identified
in the indexed movie metadata: `svq1` (Sorenson Video 1) and `adpcm_ima_qt`
(QuickTime IMA ADPCM). This makes FFmpeg a viable backend candidate for these
video and audio codecs. It does not establish successful playback, container
compatibility for every movie, or a choice of Rust binding/platform backend.

The read-only metadata inspection is summarized in
`movie-metadata-findings.md`: 13 QuickTime-family movies, SVQ1 video at 15 fps,
and stereo IMA4 audio at 44,100 Hz. No movie was copied or extracted in this
evaluation, and no playback test was run.

## Recheck

From the repository root, run:

```sh
ffmpeg -version
ffmpeg -hide_banner -decoders | rg -i 'svq1|ima4|adpcm_ima_qt'
```

On 2026-12-02, FFprobe n9.0.2 re-read stream metadata for all 13 indexed
movie files directly from the external installation. Every file reported one
`svq1` video stream (`SVQ1`, 320 pixels wide, 15 fps) and one stereo
`adpcm_ima_qt` stream (`ima4`, 44,100 Hz); heights remain 192 or 240 as listed
in `movie-metadata-findings.md`. FFmpeg's decoder listing contained both
`svq1` and `adpcm_ima_qt`. This confirms the formats and decoder registration
in the current environment, but it does not test decoding frames, playback,
container compatibility under every file condition, or a Rust binding choice.
The inspection was metadata-only and read-only: no movie was copied, extracted,
or played.

## Decode smoke test — 2026-12-03

FFmpeg n9.0.2 decoded both streams in all 13 listed movies to the null muxer
with exit status 0. This exercises container demuxing and video/audio decoding
without producing frames, audio, or files. It confirms the installed FFmpeg
can decode these streams; it does not test presentation, synchronization,
seeking, end-of-stream behavior in a game loop, or any Rust binding. No movie
was copied or extracted, and no output was written to the installation.

Re-derive from the repository root with the following read-only command (the
movie paths are direct reads from the external install):

```sh
for f in M1.DB M2.DB M3.DB M4.DB M5.DB M6.DB M7.DB M8.DB M9A.DB M9B.DB MONOLITH.DB topware.db valkyrie.db; do
  ffmpeg -v error -i "/data/SteamLibrary/steamapps/common/Septerra Core/$f" -f null - || exit $?
done
```

Expected: exit status 0 for the loop, with no decode errors. This is an
FFmpeg CLI smoke test, not a game runtime or Rust integration test.

Re-derive the metadata from the external installation with FFprobe and a
metadata-only `-show_entries format=...:stream=... -of json` query. Do not use
stream-copy, frame-extraction, or output-file options. Recheck decoder
registration with:

```sh
ffmpeg -version
ffmpeg -hide_banner -decoders | rg -i 'svq1|ima4|adpcm_ima_qt'
```

## FFplay presentation and seek smoke check — 2026-12-03

FFplay n9.0.2 opened `M1.DB` directly from the external installation with
`-ss 5 -t 3 -autoexit`. It completed with exit status 0 through FFplay's SDL
video/audio playback path. The runtime status showed both audio and video
queues active; after initial buffering, FFplay's reported A/V clock difference
settled within approximately 70 ms of zero. This checks a time-offset open
(seek-to-start behavior), real-time presentation, and FFplay's runtime A/V
clock handling for one representative movie. It does not test interactive
keyboard seeking, every title's presentation, the original game's movie
handoff, or any Rust binding/backend. Decoder and FFplay output were inspected
in-session; the compact structural result and re-derivation command are
preserved here. No movie was copied or extracted, nothing was written to the
install, and no saves were accessed.

Re-derive from the repository root (read-only external movie input; opens a
video window and plays audio for about three seconds):

```sh
ffplay -autoexit -ss 5 -t 3 -stats "/data/SteamLibrary/steamapps/common/Septerra Core/M1.DB"
```

Expected: exit status 0 after the selected segment; stream information reports
SVQ1 video at 320x240/15 fps and stereo QuickTime IMA ADPCM at 44,100 Hz;
runtime stats show both queues active and A/V difference settling near zero.

## Current environment recheck — 2026-12-17

The current installed FFmpeg is n9.1 (the prior evaluation used n9.0.2). Its
decoder list still includes `svq1` and `adpcm_ima_qt`. A read-only seek/decode
pass using `-ss 5 -t 2` and the null muxer completed with exit status 0 for
all 13 indexed movies. This confirms seeking and decoding at the FFmpeg CLI
level across the title set; it does not test presentation or interactive
keyboard seeking.

An interactive FFplay key-seek attempt could not be verified: the sandbox
could not connect to its X11 display, and the escalated attempt returned no
captured status or playback log. Do not treat interactive seeking as passed.
Re-run the FFplay presentation check above on a host with working GUI access,
focus the playback window, press Right to seek, and confirm the displayed
playback position advances by the configured seek interval before quitting.

Re-derive the current all-title FFmpeg check from the repository root with
these read-only commands:

```sh
ffmpeg -version
ffmpeg -hide_banner -decoders | rg -i 'svq1|adpcm_ima_qt'
for f in M1.DB M2.DB M3.DB M4.DB M5.DB M6.DB M7.DB M8.DB M9A.DB M9B.DB MONOLITH.DB topware.db valkyrie.db; do
  ffmpeg -v error -ss 5 -t 2 -i "/data/SteamLibrary/steamapps/common/Septerra Core/$f" -f null - || exit $?
done
```

Expected: FFmpeg reports n9.1 and both decoder names; the loop exits 0 without
decode errors. Inputs are read directly from the external installation. No
movie files are copied or extracted, nothing is written to the installation,
and no saves are accessed.
