# Movie backend evaluation — 2026-11-19

## Result

The installed FFmpeg 9.0.2 build advertises decoders for both codecs identified
in the indexed movie metadata: `svq1` (Sorenson Video 1) and `adpcm_ima_qt`
(QuickTime IMA ADPCM). This makes FFmpeg a viable backend candidate for these
video and audio codecs. It does not establish successful playback, container
compatibility for every movie, or a choice of Rust binding/platform backend.

The prior read-only metadata inspection is summarized in
`movie-metadata-findings.md`: 13 QuickTime-family movies, SVQ1 video at 15 fps,
and stereo IMA4 audio at 44,100 Hz. No movie was copied or extracted in this
evaluation, and no playback test was run.

## Recheck

From the repository root, run:

```sh
ffmpeg -version
ffmpeg -hide_banner -decoders | rg -i 'svq1|ima4|adpcm_ima_qt'
```

The recorded environment reported FFmpeg n9.0.2 and decoder rows for `svq1`
and `adpcm_ima_qt`. This checks decoder registration only.
