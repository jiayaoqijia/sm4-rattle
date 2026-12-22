# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`Sm4` encrypts and decrypts as GB/T 32907-2016 defines it**, as [`sm4/specs/Gbt.antt`](sm4/specs/Gbt.antt) writes it
down. This holds for every key and every block:

- `new` gives the 32 round keys of the key expansion of section 7.3, and `new_from_slice` the same for a key of 16
  bytes, and an error for every other length.
- `encrypt_block` and `encrypt_block_b2b` give the 32 rounds of section 7.1 and the reverse R, with these round keys.
- `decrypt_block` and `decrypt_block_b2b` give the same rounds with the round keys in the other order, as section 7.2
  defines decryption.
- `encrypt_blocks` and `decrypt_blocks` do that to each block of a slice.

The code takes CK from a table, and a proof computes that the table is the standard's formula, byte j of CK_i being
(4i + j) × 7 mod 256. The S-box and FK are copied into the definition from the standard.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does decryption undo encryption? | Tested only, in every case of the vector test and in the standard's examples. The contracts say that each is the standard's, and no proof joins the two |
| Does the time depend on the key or the data? | Yes, it may. The S-box is a table, and which entry is read depends on both, as in the Rust crate. Nothing is proved about time |
| Do the round keys stay in memory? | Yes, they may. Nothing is overwritten when a cipher goes away |
| Does the definition give the standard's examples? | Tested only: the vector test checks the two examples of appendix A. No proof computes them |
| Is SM4 secure? | Nothing. The proofs are about the standard, not about attacks |
| What does `{:?}` print? | Tested to be the same as in the Rust crate. It shows nothing of the key |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 3,640 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of SM4.** It is about a hundred lines, with the section numbers of GB/T 32907-2016. If it copied the
  standard wrongly, the code would compute something else, and the proofs would hold. Against that, the vector test
  compares the code with the Rust crate and with the standard's examples, one of which encrypts a million times.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
