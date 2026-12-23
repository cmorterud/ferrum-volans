# Changed copies of libraries

`bevy_render` is version 0.20.1 as published, with one change in `src/render_resource/pipeline_cache.rs`: on macOS too it
prepares what the graphics card draws with on several threads, as it does everywhere else. As published it does so
one thing after another there, and stops the game meanwhile. On GitHub's M1 the first start after an update took 43
seconds that way, and 27 with this. And anything new in the middle of a fight was a freeze.

When Bevy is updated, copy its new `bevy_render` here and take the two mentions of `target_os = "macos"` above
`create_pipeline_task` out again, or drop the folder and `[patch.crates-io]` in `Cargo.toml` if Bevy does it by then.
