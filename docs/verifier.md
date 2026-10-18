# A verifier for high-assurance builds

**Status:** backlog, 2026-09-30. Nothing here is built. It is written now so that, when it is built,
the evidence a qualification asks for is produced as the work goes rather than reconstructed after
it. Roadmap: E11, P3 #24.

## 1. Why

Where a program controls an aircraft, a medical device or a plant, a miscompilation is a hazard
rather than a defect report. The standards for those domains do not accept a compiler's output on
trust. Either the compiler is qualified, which ties every change to it to a new qualification, or
each compilation's output is checked by a separate tool and that tool is qualified instead. This
plan takes the second route: the verifier is small, changes rarely, and does not share code with the
compiler it checks, so ironwork can keep moving while a project's qualification rests on the
verifier.

## 2. What it checks

Translation validation, one compilation at a time. The verifier reads the source as the front end
resolved it, the compiler options, and the output: the LIR today, the `.iwm` load module once it
exists ([load-module.md](load-module.md)), and native code if P3 #19 is ever built. It decides
whether the output means what the source means under ironwork's semantics.

| Check | What must match |
|---|---|
| Storage | Every place the output reads or writes resolves to the offset, length and usage a layout computed independently of the compiler gives the source |
| Arithmetic | Each arithmetic plan carries the intermediate places the semantics library's rules give (assumption C1), and stores under the options in force (TRUNC, NUMPROC, ARITH) |
| Control flow | Every PERFORM range, exit (V1, V2), GO TO, fall-through and condition is preserved block for block |
| Calls and services | Each CALL, EXEC CICS, EXEC SQL, SORT and Language Environment service is called with the same arguments in the same order |
| Data | Every VALUE, literal and constant appears with the bytes the source gives it under the program's code page |

Each compilation gets one verdict: **accepted**, **rejected** with the first divergence located in
both source and output, or **not decided** where the output uses a construct the verifier does not
cover. A construct it does not check is never reported as accepted.

Each run writes a verification record: the hashes of the source, the COPY members, the options, the
output and the verifier binary; the verdict; and the constructs checked, so a reviewer can see what
the verdict covers.

## 3. Independence

- **Its own crate, `verify`,** with a boundary test in the style of `crates/cli/tests/boundary.rs`.
  The test refuses any dependency on the lowering, the VM or code generation.
- **What it may share with the compiler** is the specification: the AST the front end produces and
  the semantics library as the definition of what a statement means. It may not share the code that
  turns one into the other.
- **A second layout computation,** written separately and checked against the same goldens as the
  compiler's. Storage layout is where a shared bug would hide in both.
- **Deterministic:** no network, no clock and no unordered iteration. The same inputs give the same
  record, byte for byte.

## 4. What it checks against

The verifier is only as right as the semantics it checks against, and ironwork records the basis of
each semantic choice in its assumption register (`numeric::assumptions`).

- A qualification can rest only on entries whose basis is **Documented** or **Observed**.
- Any **Chosen** or **Recalled** entry an accepted verdict relies on is listed in that verdict's
  record as an open assumption.
- The Enterprise COBOL goldens (P0 #5) are what move entries to Observed. Until they exist, every
  record will carry open assumptions, and the kit in §5 says so.

## 5. Built for qualification

A tool is qualified for a use within a project, never in general. ironwork can therefore ship a
qualification kit, not a qualification: the data each project's assessor needs, produced as the
verifier is built. The work builds up the following:

| Item | What it is |
|---|---|
| Tool operational requirements | What the verifier must detect, one requirement per check in §2, each with an id (`VR-n`) |
| Requirements-based tests | Each test names the `VR-n` it covers. A test holds the trace both ways, as cobolwork's build-gate suite holds its spec's scenario ids to its tests |
| Fault seeding | Each `VR-n` carries seeded miscompilations the verifier must reject: a wrong offset, a dropped exit, a lost digit, a swapped argument |
| Structural coverage | Coverage of the verifier's own code, to the level the target standard and level require |
| Configuration record | Reproducible builds of the verifier, and its binary's hash in every verification record |
| Known limitations and problem reports | Append-only, with ids that are never reused, like the assumption register |
| Plan and summary | The tool qualification plan and accomplishment summary, or the equivalents the target standard names |

## 6. Standards to read before building

The project quotes a standard only from its own text, and none of these is held. Each row names what
to read, not a claim about what it says.

| Domain | Standard | What to read for |
|---|---|---|
| Airborne software | RTCA DO-178C / EUROCAE ED-12C, with DO-330 / ED-215 | How a tool that replaces review of compiler output is classified, and what its qualification level asks for |
| Airborne, formal methods | RTCA DO-333 / EUROCAE ED-216 | What is needed if a check in §2 is argued formally rather than by test |
| Medical devices | IEC 62304; ISO 13485 | The software life cycle, and validation of software used in producing the device |
| Automotive | ISO 26262-8 | Confidence in the use of software tools |
| Industrial | IEC 61508-3 | Tool classes, and what a tool whose output becomes executable code needs |
| Railway | EN 50716 (successor to EN 50128) | Tool classes |

## 7. What it needs first

1. **VM step 1** ([roadmap.md](roadmap.md) §6): the semantics library, the specification the
   verifier checks against.
2. **VM step 2:** the LIR. The interpreter translates nothing, so it gives the verifier no output to
   check.
3. **VM step 5:** a reproducible load module, so a record's hash names one artefact.
4. **P0 #5:** the goldens, without which every verdict carries open assumptions.

## 8. Size and what it leaves out

L to XL after VM step 2. The qualification data a project then assembles is that project's own
effort, for each standard and level.

Out of scope:

- qualifying the compiler itself;
- proving the compiler correct once for all inputs, the verified-compiler route (CompCert is the
  known example), which is a larger undertaking than this.

## 9. Which artefact first

The verifier is three artefacts under one name, and they pull against each other.

| Artefact | What it is | Changes |
|---|---|---|
| Proof artefact | The LIR semantics stated once, in a form a proof kernel checks, so "the output means what the source means" is a proposition rather than a reading of [lir.md](lir.md) | When the semantics change |
| Qualification artefact | The §5 data, read by one project's assessor | Rarely, by design |
| Shipped tool | The `verify` crate, reading whatever the LIR is today | With the compiler |

The tension: qualification wants the verifier still, because every change to it reopens the §5
data for every project that rested on it. The LIR moves with the compiler, and lir.md is a draft
with open questions. A verifier that tracks the LIR at HEAD changes whenever the LIR does, and
each change reopens its qualification.

**Recommendation, for the operator to ratify:**

1. **Proof artefact first.** The LIR semantics must exist in checkable form before either of the
   other two can be built on it: the tool checks against it, and each `VR-n` cites it as the
   definition of what the requirement means. Without it the tool checks against a reading of
   lir.md and the qualification data documents that reading.
2. **Freeze the verifier's LIR surface by version.** The verifier reads one named LIR version, the
   types in lir.md and the semantics library signatures it depends on, recorded in every
   verification record beside the binary hash. Qualification binds to that frozen version, never
   to HEAD. The compiler may emit a newer LIR; a project under qualification pins the version its
   verifier reads, and moving it is a deliberate re-qualification.

The other orderings, and what each costs:

- **Tool first:** something runs, but its checks are a reading of a moving draft, and nothing says
  which LIR changes were semantic.
- **Qualification data first:** the requirements describe a tool with no definition to measure
  against, so the requirements-based tests test prose.
- **All three together:** triples the surface that moves when the LIR moves, and nothing is ever
  still long enough to qualify.

## 10. Trusted base

A verdict means something only if three things are trusted, and nothing else is:

1. **The semantics definition:** what a source statement and an LIR op mean. Written once, read by
   people, and tied to the assumption register as §4 describes.
2. **The proof checker's kernel:** the small program that accepts or rejects a certificate.
3. **The path from the compiler's output to the checker's input:** the reader that turns the LIR
   or `.iwm` into the terms the checker sees. A defect here lets a wrong output be checked as a
   right one, and no proof above it notices.

**Ruled out: run it and trust the result.** In Lean, `native_decide` compiles the proposition with
Lean's own compiler and trusts what the native code returns. That puts the whole compiler of the
proof language, its code generator and its runtime into the trusted base, a larger and less
examined body of code than the verifier it was meant to support. The same applies to any
arrangement where the verdict is the exit status of a natively compiled checker that nothing
re-checks. The verdict must be a certificate checked by a small kernel: Lean's `decide`, where the
kernel evaluates the decision procedure itself, or an extracted checker, where the extraction is the
one trusted step and everything before it is checked.

| Option | What is trusted |
|---|---|
| Certificate checked by the kernel (`decide`) | The semantics definition; the kernel; the reader from output to checker input |
| Extracted checker | The semantics definition; the kernel that checked the checker; the extraction step; the reader |
| `native_decide`, or a natively run checker nothing re-checks | All of the above, plus the proof language's compiler, code generator and runtime. Not acceptable |

The first row is the target. The second is acceptable where the kernel is too slow for a
compilation-sized certificate, with the extraction step named in the verification record.

## 11. What DO-330 takes

Stated from what the standard asks for, not quoted from it; §6 records that none of the standards
is held.

DO-330 qualifies a tool by qualification data, at a Tool Qualification Level that DO-178C's criteria
derive from what the tool does and the software level of the project using it. A tool that replaces
review of compiler output gets the level a project's assessor sets, not one ironwork chooses. The
data it asks for: Tool Operational Requirements, verification that the tool meets them
(requirements-based tests, with structural coverage where the level asks for it), configuration
management records, and quality assurance records. That is what §5 builds up.

It does not accept a machine-checked proof in place of that data. A proof can serve as verification
evidence for specific requirements: where a `VR-n` says every PERFORM range is preserved, a checked
proof that the verifier's check is sound against the semantics is evidence the requirement is met,
and DO-333 is the supplement that says how such evidence is argued. The proof does not supply the
requirements, the configuration records, the quality assurance records or the operational
evidence, and it says nothing about the reader in §10 beyond what the kernel checks.

**The CompCert precedent.** CompCert's Coq proof did not by itself qualify it. Qualification
evidence was produced separately, in work published by AbsInt with Airbus, as tool qualification
data of the ordinary kind, with the proof serving as evidence for the correctness of the passes it
covers. See the published CompCert qualification material for the particulars; this page cites no
dates or document numbers it has not read.

What a proof contributes: a definition of the LIR semantics that is checked rather than read,
verification evidence for the `VR-n` it covers, and a trusted base that is named and small. What it
does not: the qualification level, the operational requirements, the configuration and quality
assurance records, qualification of the reader, and a verdict for any construct §2 reports as not
decided.

## 12. Toolchain on record

The bounded proofs in `crates/zarch/src/kani.rs` run under Kani, which is not the verifier and is
not in its trusted base (§10). It is a bounded model checker over ironwork's own Rust: it shows that
the decimal and hexadecimal-floating-point model does not panic, does not overflow and round-trips
its byte images within the widths each harness names. Every harness has a `_twin_must_fail` sibling
asserting something false under the same assumptions; the run is read as a pass only when every
twin fails on its planted assertion and nothing else.

Pinned on 2026-10-13, host `aarch64-apple-darwin`:

| Component | Version or sha256 |
|---|---|
| `kani-verifier` (`cargo install --locked kani-verifier@0.68.0`) | 0.68.0 |
| CBMC | 6.11.0 |
| Rust toolchain Kani installs | `nightly-2026-08-21` |
| `~/.kani/kani-0.68.0/bin/cbmc` | `db1a99dc5187df6f67be351555aa7951d10f37700eccc7ea726d441594675e77` |
| `~/.kani/kani-0.68.0/bin/kissat` | `21ac32c68f7e8b4037e57b2f5a525a2a111b2316f1ae42b58d780e5be4a9fa0c` |
| `~/.kani/kani-0.68.0/bin/kani-compiler` | `88c115b843454b7b16b53955b31c6bc81c0168e7bfc6fbf97d9b688e53c67154` |
| `~/.kani/kani-0.68.0/bin/kani-driver` | `14192396d9e4b5c0d7f9197130692a44bbcb3d2509283ee2bb8e0befad9e12d2` |
| `~/.kani/kani-0.68.0/bin/goto-cc` | `d9c3dc78ebde6dbaf69e1955b472d73853c6e96fe7a9719a5a57c2a64d3657b8` |
| `~/.kani/kani-0.68.0/bin/goto-instrument` | `c8695f345b942275cdbc292e559f474f954141a6d335fe2c3471c700f41af09b` |

Run it with `cargo kani -p ironwork-zarch`. The expected summary is
`Complete - 10 successfully verified harnesses, 10 failures, 20 total.`, and the ten failures must
each be a `_twin_must_fail` harness failing on its own `assertion.1`. Any other count, or a failure
on an overflow, unwinding or unreachable check, is a defect in the model or the harness. Because the
twins fail, `cargo kani` exits non-zero on a correct run; a gate must read the summary line and the
per-harness verdicts, not the exit code.
