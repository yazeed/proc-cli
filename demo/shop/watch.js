// Stand-in for a file watcher stuck in a loop: it keeps one core busy.
for (;;) {
  const until = Date.now() + 90;
  while (Date.now() < until) {}
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10);
}
