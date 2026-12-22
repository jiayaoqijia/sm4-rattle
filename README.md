<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">sm4-rattle</h1>

<p align="center">
  <strong>The block cipher SM4, proved equal to GB/T 32907-2016</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/block-ciphers/tree/master/sm4"><code>sm4</code></a> of RustCrypto, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20sm4%200.6.0-3%2C640%20cases-blue" alt="tested against sm4 0.6.0: 3,640 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-no-red" alt="constant time: no" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/block-ciphers/tree/master/sm4"><img src="https://img.shields.io/badge/port%20of-sm4-dea584?logo=rust&amp;logoColor=white" alt="port of: sm4" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **The time of a call depends on the key and the data.** The S-box is a table, and which of its entries is read
> depends on both, as in the Rust crate. A program that shares a processor or its caches with an attacker may leak the
> key. Nothing here is proved about time.

> [!IMPORTANT]
> **What is only tested, and not proved:** that decryption undoes encryption, and that the definition of SM4 here gives
> the examples of the standard. The contracts say that each direction is the standard's, and the vector test checks the
> round trip and the examples.

SM4 is the block cipher of the Chinese standards, with a key and a block of 16 bytes. TLCP, the Chinese variant of TLS,
and TLS 1.3 by [RFC 8998](https://www.rfc-editor.org/rfc/rfc8998) use it in GCM and CCM, and many systems use it in
CBC or CTR. This library is the cipher alone, with the interface of the Rust crate: put it in a mode of operation.

```rust
use sm4::Sm4;

// The first example of GB/T 32907-2016, appendix A: the key, encrypted with itself
let key = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10];
let cipher = Sm4::new(&key);
let mut block = key;
cipher.encrypt_block(&mut block);
assert!(block[..4] == [0x68, 0x1e, 0xdf, 0x34]);

cipher.decrypt_block(&mut block);
assert!(block == key);
```

| Claim | Basis |
|:--|:--|
| Encryption and decryption are those of GB/T 32907-2016, for every key and block, with the key expansion of the standard | **Proved** |
| `new_from_slice` takes a key of 16 bytes, and refuses every other length | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| Decryption undoes encryption | **Tested**, not proved |
| It gives the same results as the Rust crate, in 3,640 cases, and the standard's two examples | **Tested** |
| It is as fast as the Rust crate | **Measured**, on one machine: 5 to 8 % less time per block |
| The time of a call doesn't depend on the key or the data | **No**, see above |

**Related work.** [GmSSL](https://github.com/guanzhi/GmSSL) and OpenSSL have SM4 in C, tested and not proved. This one
has the interface of the Rust crate, and proofs that its blocks are those of the standard. The pages and the tests
follow [sm3-rattle](https://github.com/jiayaoqijia/sm3-rattle), by the same author.

## Features

- **The interface of `sm4` 0.6.0**: `new`, `new_from_slice`, `encrypt_block`, `decrypt_block`, the `_b2b` forms and
  `encrypt_blocks` and `decrypt_blocks`, with the names of the traits of the crate `cipher`.
- **Proved from a short definition** that has the section numbers of the standard: the S-box, τ, L and L', the 32
  rounds, the reverse R and the key expansion with FK and CK.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/sm4-rattle.git
cd sm4-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/sm4.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/sm4.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "sm4_rattle")
local_path_override(module_name = "sm4_rattle", path = "../sm4-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@sm4_rattle//sm4",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of SM4 on numbers and lists of bytes, [`sm4/specs/Gbt.antt`](sm4/specs/Gbt.antt). It has about a hundred
lines, with the section of GB/T 32907-2016 next to each part. These are its main ones:

```
-- 6.2: T is L after τ
l b = bit_xor (bit_xor (bit_xor (bit_xor b (rotl 2 b)) (rotl 10 b)) (rotl 18 b)) (rotl 24 b)

-- 7.1: the round function F, on (X_i, X_(i+1), X_(i+2), X_(i+3)) and the round key k
round k (a ∷ b ∷ c ∷ d ∷ []) = [ b, c, d, bit_xor a (t (xor4 b c d k)) ]

-- 7.3: the round keys
round_keys key (suc i) = round_keys key i ++ [ get_or (key_words key (suc i)) 3 0 ]

-- 7.1 and 7.2: decryption takes the round keys in the other order
encrypt_with rk block = bytes_of (reversed (rounds (λ i. get_or rk i 0) 32 (words block)))
decrypt_with rk block = bytes_of (reversed (rounds (λ i. get_or rk (31 - i) 0) 32 (words block)))
```

```mermaid
flowchart LR
    src["<b>sm4/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>sm4/specs</b><br/>GB/T 32907 as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>sm4/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a cipher by its 32 round keys.

| Function | Promise |
|:--|:--|
| `new` | The round keys are `round_keys key 32` |
| `new_from_slice` | For 16 bytes, `Ok` with those round keys, and for every other length an error |
| `encrypt_block`, `encrypt_block_b2b` | The block becomes `encrypt_with rk block` |
| `decrypt_block`, `decrypt_block_b2b` | The block becomes `decrypt_with rk block` |
| `encrypt_blocks`, `decrypt_blocks` | The same for each block of the slice |
| `clone` | The same round keys |

So `Sm4::new(&key)` and then `encrypt_block` gives `encrypt key block`, the standard's encryption, as the
[example](example/src/main.rt) proves.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Gbt.antt`](sm4/specs/Gbt.antt) with the standard, and read the contracts of the functions that you
  use. No proof computes the standard's examples from the definition. The vector test checks them on the code.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time, and the time does depend on the secrets.** Each round reads four entries of the
S-box, at places that the key and the data decide. The round keys aren't overwritten when a cipher goes away either. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 166 | 118 | 357 |

The largest part is on the round function: that four lookups in a table of bytes, a word read with the highest byte
first and the turns of a `u32` give the standard's τ and L.

## Design

```mermaid
flowchart LR
    key["key<br/>16 bytes"] --> kx["<b>key expansion</b><br/>xor FK, 32 rounds with CK and T'"]
    kx --> rk["round keys<br/>32 words"]
    block["block<br/>16 bytes"] --> load["4 words"]
    load --> rounds["<b>32 rounds</b><br/>X_(i+4) = X_i xor T(...)"]
    rk --> rounds
    rounds --> rev["<b>R</b><br/>the last 4 words, reversed"]
    rev --> out["block<br/>16 bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class kx,rounds,rev step
    class out done
```

`new` makes the 32 round keys once, and each block then takes 32 rounds of four lookups in the S-box and the turns of
L. The code keeps the last four words in an array of four, and moves them each round. The compiler keeps them in
registers. As in the Rust crate, there are no larger tables, which would be faster and leak more.

## API

| Part | Available |
|:--|:--|
| `Sm4` | `new`, `new_from_slice`, `encrypt_block`, `decrypt_block`, `encrypt_block_b2b`, `decrypt_block_b2b`, `encrypt_blocks`, `decrypt_blocks`, `Clone`, `Debug` |
| `InvalidLength` | The error of `new_from_slice` |

### What is missing

- The traits of the crate `cipher` themselves, so that a mode of another crate could take this cipher. The methods have
  their names, but are methods of `Sm4`.
- The modes of operation. Put the cipher in one yourself.
- `AlgorithmName`, `encrypt_with_backend` and the parallel blocks of the backend traits.
- The feature `zeroize`, which overwrites the round keys when a cipher goes away.

### What differs

- Keys and blocks are `[u8; 16]`. In the crate they are `Array<u8, U16>` of the crate `hybrid-array`.
- `new_from_slice` gives `Result<Sm4, InvalidLength>`, where `InvalidLength` is this library's.

## Use it with an AI model

[`skills/sm4-rattle`](skills/sm4-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/sm4-rattle
/plugin install sm4-rattle@sm4-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/sm4-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write SM4 in counter mode on top of this library, and prove that each block of the output is the input xor the
> encrypted counter.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`sm4/src`](sm4/src) | The code, with its contracts |
| [`sm4/specs`](sm4/specs) | GB/T 32907-2016 as a definition, and the table of CK |
| [`sm4/proofs`](sm4/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 3,640 cases, and compares each with what the Rust crate 0.6.0 gives. Most take a random
key and up to 600 blocks, and encrypt and decrypt each block in place and from one buffer to another, all of them at
once, and with a copy of the cipher. Each also checks that decryption gives the block back. The others give
`new_from_slice` keys of every length from 0 to 40 bytes. The bytes are random, all 0, all 255, all high or counting
up.

The same program checks the two examples of GB/T 32907-2016, appendix A, each way: a block encrypted once, and the
same block encrypted a million times. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eighteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a proof that fails over a value, or a goal that stays open, not only a name that went missing:

- a byte of the S-box is wrong
- τ puts byte 3 through the wrong entry of the S-box
- L turns by 11 and not 10
- L' turns by 22 and not 23
- a word is read with one bit flipped
- a word of FK is wrong
- a word of CK is wrong
- the key expansion takes CK in the other order
- the key words move the wrong way
- encryption takes 31 rounds
- decryption takes the round keys in order
- the output isn't reversed
- `new_from_slice` takes 17 bytes
- `encrypt_block_b2b` decrypts
- `encrypt_blocks` skips the last block
- `decrypt_blocks` skips every other block
- `decrypt_blocks` starts at the second block
- `clone` loses the round keys

</details>

## Benchmarks

The lower the better. `Rust` is `sm4` 0.6.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `new`, the key expansion | 168.7 ns | 173.1 ns | 201.8 ns |
| `encrypt_block` | 190.0 ns | 205.8 ns | 223.2 ns |
| `decrypt_block` | 195.5 ns | 205.1 ns | 216.2 ns |
| `encrypt_blocks`, 1,024 blocks | 179.4 µs | 190.6 µs | 192.6 µs |
| `decrypt_blocks`, 1,024 blocks | 190.5 µs | 200.2 µs | 201.4 µs |

That is about 90 MB/s here and 85 MB/s in Rust. Both are slow for a cipher, because each round makes four lookups in a
table. Implementations that compute the S-box with the AES instructions
of the processor, many blocks at once, are much faster, and neither of these does that.

These are the best of 9 runs, three times, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is SM4 secure?

No attack on the full 32 rounds is known that is better than trying all keys, and its keys have 128 bits. But the
cipher alone isn't enough: use it in a mode with a nonce and a MAC, such as GCM.

### Can I use `encrypt_blocks` to encrypt a message?

Not by itself. It encrypts each block alone, as electronic codebook mode does, so equal blocks give equal results and
the pattern of the message shows.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet. Its time also depends
on the key.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `sm4` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //sm4:sm4.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/sm4-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

sm4-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`sm4`](https://github.com/RustCrypto/block-ciphers/tree/master/sm4) and
[`cipher`](https://github.com/RustCrypto/traits/tree/master/cipher) by the RustCrypto developers, which are under the
MIT or Apache-2.0 license, as you choose. None of them has a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
