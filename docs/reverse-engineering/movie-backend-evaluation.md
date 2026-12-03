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
