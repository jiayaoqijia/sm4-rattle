# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**The time of a call depends on the key and the data.** The S-box is a table, and which of its entries is read depends
on both, as in the Rust crate. A program that shares a processor or its caches with an attacker can leak the key this
way. Nothing here is proved about time.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/sm4-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the key, the block or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or a block that GB/T 32907-2016 doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The time of a call, and the entries of the table that it reads, depend on the key and the data.
- The round keys stay in memory after a cipher goes away. Nothing overwrites them.
- A block cipher alone is no way to encrypt a message: the blocks of `encrypt_blocks` are each encrypted alone, as in
  ECB, so equal blocks give equal results. Use it in a mode such as GCM, with a nonce, or CTR with a MAC.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `sm4` (looked up on 2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
