// A worker that works out either all sounds that play once, or all the music of one theme.
onmessage = async ({ data: { module, what } }) => {
  const { exports: run } = await WebAssembly.instantiate(module);
  if (what < 0) run.make_bank();
  else if (!run.make_suite(what)) return postMessage({});
  const part = (which) => new Uint32Array(run.memory.buffer, run.part_at(which), run.part_long(which)).slice();
  const [head, body] = [part(0), part(1)];
  postMessage({ head, body }, [head.buffer, body.buffer]);
};
