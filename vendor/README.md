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
`left_this_frame` back in, and `held` too unless `pipelines_are_loaded` asks for all of them.

`wgpu-hal` is version 30.0.2 as published, without its examples, with one change in `src/metal/mod.rs`: `watch` and
`SHUT_OUT`. As published it says nothing when a Mac's graphics chip gives up on a piece of work, or takes no more from the
program. The window then keeps its last picture, and the game runs on behind it. With this the log says so, as it does
of any work that takes longer than half a second, and the game quits. It has to have the version that Bevy asks for.
