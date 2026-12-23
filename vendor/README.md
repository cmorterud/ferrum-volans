# Changed copies of libraries

What is changed in them has "Ferrum volans" in a comment beside it, or is described here.

`bevy_render` is version 0.20.1 as published, with three changes in `src/render_resource/pipeline_cache.rs`:

- On macOS too it prepares what the graphics card draws with on several threads, as it does everywhere else. As
  published it does so one thing after another there, and stops the game meanwhile. On GitHub's M1 the first start after
  an update took 43 seconds that way, and 27 with this. And anything new in the middle of a fight was a freeze.
- Compute pipelines come into use all together (`held`). `bevy_pbr` begins to draw meshes once the pipelines that count
  what is to be drawn have come (`pipelines_are_loaded` in its `gpu_preprocess.rs`), but it forgets those for "bin
  unpacking" and "uniform allocation". If these come later than the rest, the counts are never set back to zero, only
  added to, and what is then drawn can hang the graphics chip: the window stayed on the loading screen while the game
  ran on. Prepared one after the other that can't happen, side by side it did in 2 of 78 starts on GitHub's M1.
- On macOS no more than two new things to draw with come into use in a frame (`NEW_IN_A_FRAME`). All at once they make
  for a picture that takes seconds, and macOS stops a program from drawing for that.

When Bevy is updated, copy its new `bevy_render` here and take the two mentions of `target_os = "macos"` above
`create_pipeline_task` out again, or drop the first change if Bevy does it by then. Put `NEW_IN_A_FRAME` and
`left_this_frame` back in, and `held` too. After 0.20.1 `pipelines_are_loaded` asks for all of them, but that only holds
back the drawing: `early_gpu_preprocess` still ran before the uniforms were allocated on Bevy's main branch in December
2026, and wrote past the end of what it had. `held` can go once that waits as well.
