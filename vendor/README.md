# Changed copies of libraries

What is changed in them has "Ferrum volans" in a comment beside it, or is described here.

`bevy_render` is version 0.20.1 as published, with two changes in `src/render_resource/pipeline_cache.rs`:

- On macOS too it prepares what the graphics card draws with on several threads, as it does everywhere else. As
  published it does so one thing after another there, and stops the game meanwhile. On GitHub's M1 the first start after
  an update took 43 seconds that way, and 27 with this. And anything new in the middle of a fight was a freeze.
- On macOS no more than two new things to draw with come into use in a frame. All at once they make for a picture that
  takes seconds, and macOS stops a program from drawing for that.

When Bevy is updated, copy its new `bevy_render` here and take the two mentions of `target_os = "macos"` above
`create_pipeline_task` out again, or drop the first change if Bevy does it by then. Put `NEW_IN_A_FRAME` and
`left_this_frame` back in.

`wgpu-hal` is version 30.0.2 as published, without its examples, with one change in `src/metal/mod.rs`: `watch` and
`SHUT_OUT`. As published it says nothing when a Mac's graphics chip gives up on a piece of work, or takes no more from the
program. The window then keeps its last picture, and the game runs on behind it. With this the log says so, as it does
of any work that takes longer than half a second, and the game quits. It has to have the version that Bevy asks for.
