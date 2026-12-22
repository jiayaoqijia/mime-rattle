# What the proof says

The [model](mime/specs/Lib.antt) treats bytes as natural numbers and components as lists.
A parsed value is a triple. Empty third components indicate an absent suffix. The parser produces no
empty type, subtype or explicit suffix. The model accepts exactly the following grammar by construction.

- A component is one or more HTTP token characters other than plus.
- A type comes first. A slash and a subtype follow.
- A plus and a suffix may follow the subtype. The input ends immediately after the last component.

The character ranges are a hand translation of
[RFC 9110 section 5.6.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.6.2).
The plus restriction is local. Wildcards are characters in this grammar. No interpretation of a media
range or registration rule is assumed.

## Proof chain

1. The token predicate and case fold have exact functional contracts. The scanner uses a shrinking byte
   slice. Its [loop invariant](mime/proofs/Invariants.antt) states that scanning the original input is
   equivalent to prepending the saved output to the model's scan of the remaining slice. Both scans leave
   exactly the same remainder.
2. [The parser](mime/src/lib.rt) equals the model on every input, including failure. There is no public
   precondition. Its three accessors project the saved components. The suffix contract characterizes
   absence and gives the exact bytes on success. Rendering has a functional contract over all three fields.
3. [The laws](mime/specs/Laws.antt) show that case folding preserves membership in a component and
   applying it twice has the same effect as applying it once. A normalized component followed by a
   delimiter scans back to itself with the delimiter and all following bytes untouched. The proof uses
   this property first for a final component, then across the plus and slash boundaries.
4. For each successful parse the model parses the rendered bytes back to the same triple. The
   [checked example](example/src/main.rt) composes the executable parser and renderer. An initial
   rejection propagates through the caller. No claim is made about preserving the original letter case.

## Trust and limits

The verdict requires a successful ordinary Bazel build. Review includes the translation to the model,
Rattle's generation of proof obligations, AnTT and its kernel, standard library contracts and the
compiler and runtime. Sufficient memory and other execution resources are assumed. No timing, allocation
or denial-of-service bound has been proved.

The output agrees with a selected Rust corpus in the overlapping domain. Tests, timing programs and
the printing entry point are outside the proofs. No mechanized equivalence to Rust, full HTTP parser,
registration validation or claim about a payload follows from these results. This is unaudited research.
