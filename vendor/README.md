# Changed copies of libraries

What is changed in them has "Ferrum volans" in a comment beside it, or is described here.

`bevy_render` is version 0.20.1 as published, with three changes in `src/render_resource/pipeline_cache.rs`, one in `src/combined_bind_group.rs`, one in `src/renderer/mod.rs`, and three that only a browser sees:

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

The one in `combined_bind_group.rs` is for DirectX 12, where the game drew nothing and quit. Materials of ours that extend
Bevy's own (`Battle`, `Scarred`, `Frost`) are "bindless" where the graphics card has room for all their samplers. As published
each half of such a material is asked by itself whether there is room. Bevy's half needs 6144 samplers and ours none, DirectX
12 has 2048, and so the one half was set up without tables and the other with them. Now both have to fit (`both_bindless`). To
see it on any card, lower `limits.max_binding_array_sampler_elements_per_shader_stage` to 2048 in `renderer/mod.rs`.

The one in `renderer/mod.rs` keeps the game from running ahead of the graphics card (`keep_up`). As published only the window
holds it back, by not giving out the next picture to draw on. On a Windows machine that nobody looks at it always did, and
that machine drew more slowly than the game asked it to: frames piled up at 80 MB a second, up to 20 GB, and closing the
game took minutes, because it waited for all of them. Now it waits once more than three frames are underway. A window that
does its part holds back at two, so there this changes nothing.

The three for a browser, in `src/mesh/allocator.rs`, `src/renderer/render_device.rs` and `src/render_resource/pipeline_cache.rs`:

- Each mesh has a vertex buffer of its own (`general_vertex_slabs_supported`). As published many share a large one, and a
  draw says where in it to begin (`baseVertex`). On Apple's chips Chrome 159 draws wrong vertices when that is far in: the
  colony's walls went all over the screen, or it stayed black. From how far in, and whether Chrome or macOS does it, isn't
  known. Chrome on Linux, drawing in software, and the desktop game never showed it.
- What the device can do is asked once and kept (`may`). In a browser each look is some forty calls out of the program, and
  every pass and every skinned mesh looks: 1.5 ms of a frame in a battle.
- Shaders may take a picture's color anywhere (`derivative_uniformity`). By the letter of WGSL that is wrong in a branch that only
  some of four neighboring pixels take, because the card compares them to see how blurred the picture has to be. Desktop graphics do
  it anyway. Chrome refuses the whole shader, and Freefall, Last Light and Flashover never began.

When Bevy is updated, copy its new `bevy_render` here and take the two mentions of `target_os = "macos"` above
`create_pipeline_task` out again, or drop the first change if Bevy does it by then. Put `NEW_IN_A_FRAME` and
`left_this_frame` back in, and `held` too. After 0.20.1 `pipelines_are_loaded` asks for all of them, but that only holds
back the drawing: `early_gpu_preprocess` still ran before the uniforms were allocated on Bevy's main branch in December
2026, and wrote past the end of what it had. `held` can go once that waits as well.
