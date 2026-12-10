# Start here

This companion follows the [community book](https://leanprover-community.github.io/lean4-metaprogramming-book/) through its main sequence, extras, and practice topics. The companion's examples and practice are original; go to the upstream book for its exercises and solutions.

## Where to begin

- **New to Lean internals?** Start with the expressions and syntax chapters. A parsed syntax tree isn't a typed expression.
- **Writing a notation?** Start with macros if the work is only syntax rewriting. Move to elaboration when you need expected-type information or access to a typed local context.
- **Writing a tactic?** Think of it as a function on proof goals that constructs proof terms. A tactic succeeding is not the same as adding a new rule to the kernel.

## Lab: bind once without capturing a name

The term macro `twiceOnce[t]` inserts a local `let` binding and uses that value twice. If the caller already has a local named `held`, the caller's argument must keep referring to it; the macro's two generated references must instead use the freshly scoped binder. Test it with `held = 4` and nest the call around `held + 1`: one doubling gives 10, and the next gives 20.

![Caller references and the generated binder keep separate scopes.](../assets/hygiene.svg)

The Python and Rust versions use a callback as familiar-language pseudocode you can execute. The callback closes over the caller's scope; the helper gives its own temporary a separate binding. An instrumented callback confirms it is called once, even in the nested example. In Lean this is a syntax rewrite with one `let`, not a promise about the compiler's evaluation strategy for arbitrary effects.

- [Lean term macro and checked examples](../labs/Twice.lean)
- [Python callback model](../labs/twice_once.py)
- [Rust closure model](../labs/twice_once.rs)
