# Metaprogramming in Lean 4: study companion

Original notes for the [community web book](https://leanprover-community.github.io/lean4-metaprogramming-book/), matched to its 17 rendered pages and 142 headings. Source baseline: [efd4d4e](https://github.com/leanprover-community/lean4-metaprogramming-book/tree/efd4d4eb572b1892b4e924a581a38daf60151a27). The upstream book credits Arthur Paulino, Damiano Testa, Edward Ayers, Evgenia Karunus, Henrik Böving, Jannis Limperg, Siddhartha Gadgil, and Siddharth Bhat.

The guide supplies fresh illustrations and review questions. The last five pages provide independent practice in the same broad areas rather than reproducing the upstream exercises or solutions. The heading IDs are editorial: the book does not number its sections this way. The source text and original exercises are not vendored.

## Read

Run `python3 -m http.server 8000 --bind 127.0.0.1` from this repository and open [localhost:8000](http://127.0.0.1:8000/). The reader loads Markdown over HTTP and uses pinned CDN scripts. The Markdown [start page](chapters/start.md) also works on GitHub.

## Run the lab

Lean 4.36.0 matches the source toolchain. The original macro and its examples use Lean's standard distribution, no Mathlib. With [Elan](https://lean-lang.org/install/) installed, `lean-toolchain` selects the version. The ports require Python 3.10+ and stable Rust.

```sh
lean labs/Twice.lean
python3 -m unittest discover -s labs -p twice_once.py
python3 labs/twice_once.py
rustc --edition=2021 --test labs/twice_once.rs -o /tmp/twice-tests
/tmp/twice-tests
rustc --edition=2021 labs/twice_once.rs -o /tmp/twice-once
/tmp/twice-once
```

Lean checks five definitional equalities, including a caller binding with the same spelling as the macro's temporary. Each port checks 257 signed inputs and counts calls in a nested fixture. All three demos print 20. The Python and Rust closures model the single binding; neither tests Lean's compiler nor its macro scope rules. The Rust fixture avoids fixed-width overflow.
