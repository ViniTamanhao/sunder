# ADR 7 · Limit preparation independently of execution

Enforce fixed local reader ceilings before trusting either document. Use safe Linux OpenOptions flags from the already locked libc crate, inspect the open descriptor, then limit actual bytes to one beyond the accepted size. A path-only stat could race a FIFO replacement. Count repeated locators once per declared instance because each requires its own verification and compilation.

Follow symlinks for existing workflows. Assume ordinary local storage and trusted directory selection. No path jail, device-driver safety or native compilation quota follows. See [Linux open](https://man7.org/linux/man-pages/man2/open.2.html) and [input code](../../src/input.rs).
