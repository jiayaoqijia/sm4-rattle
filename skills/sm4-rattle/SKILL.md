---
name: sm4-rattle
description: "Use sm4-rattle, the block cipher SM4 of GB/T 32907-2016 (the crate sm4 0.6.0) with proofs, for Rattle. Use when Rattle code (.rt files) uses `sm4::Sm4`, needs SM4 for TLCP, RFC 8998 or another Chinese standard, builds a mode such as CTR, CBC or GCM on SM4, when porting Rust code that uses the `sm4` crate, or when a proof has to say what such a block is."
license: GPL-3.0-only
---

# sm4-rattle

The block cipher SM4 with the interface of the Rust crate `sm4` 0.6.0. Its contracts are proved from GB/T 32907-2016,
so your proofs can build on them.

Before you use it, know what it doesn't give:

- **It isn't constant-time.** The S-box is a table, and which entries are read depends on the key and the data, as in
  the Rust crate. Tell the user if an attacker may share the processor, and nothing is proved about time.
- **It is a block cipher alone.** `encrypt_blocks` encrypts each block by itself, as ECB does. For a message, build or
  use a mode with a nonce and a MAC, such as GCM, and say so.
- **That decryption undoes encryption is tested, not proved.** The contracts say that each direction is the standard's.
- This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `sm4-rattle`. If there is none, clone `https://github.com/jiayaoqijia/sm4-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "sm4_rattle")
   local_path_override(module_name = "sm4_rattle", path = "../sm4-rattle")
   ```

3. Add `"@sm4_rattle//sm4"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use sm4::Sm4;

let cipher = Sm4::new(&key);              // key: [u8; 16]; Sm4::new_from_slice(&bytes) for a slice
let mut block = [0u8; 16];
cipher.encrypt_block(&mut block);         // in place
let mut out = [0u8; 16];
cipher.decrypt_block_b2b(&block, &mut out);
cipher.encrypt_blocks(&mut blocks[..]);   // blocks: [[u8; 16]], each alone
```

- Keys and blocks are `[u8; 16]`, and not `Array` as in the crate.
- The methods have the names of the traits of the crate `cipher`, but they are methods of `Sm4`, and no trait is needed.
- `new_from_slice` gives `Err(InvalidLength)` for every length but 16.

## Prove with it

A contract sees a cipher by its list of 32 round keys. `Rattle.sm4.specs` has the words:

| Word | Meaning |
|:--|:--|
| `round_keys key 32` | The round keys of the standard's key expansion |
| `encrypt_with rk block`, `decrypt_with rk block` | A block, encrypted or decrypted with these round keys |
| `encrypt key block`, `decrypt key block` | The same with the round keys of `key` |

| After | The fact is |
|:--|:--|
| `let c = Sm4::new(&key)` | `c ≡ round_keys key.now 32` |
| `c.encrypt_block(&mut b)` | `b.new ≡ encrypt_with c b.old` |
| `c.decrypt_block(&mut b)` | `b.new ≡ decrypt_with c b.old` |
| `c.encrypt_blocks(&mut bs)` | `bs.new ≡ map (encrypt_with c) bs.old` |

So a function has a contract such as this one:

```rattle
ghost { from Rattle.sm4.specs use encrypt };

#[total]
pub fn seal(key: &[u8; 16], block: &[u8; 16]) -> [u8; 16]
    ensures { result ≡ encrypt key.now block.now }
{
    let cipher = Sm4::new(key);
    let mut out = [0; 16];
    cipher.encrypt_block_b2b(block, &mut out);
    out
}
```

The standard library's own tactic proves it. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the lines
that name it:

```antt
from Rattle.core.specs.Lemmas.Auto use auto

pub ruleset default_tactic = (auto)
```

Nothing here gives `decrypt key (encrypt key b) ≡ b`. A contract that needs it has to prove it, or say what it does
instead.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
