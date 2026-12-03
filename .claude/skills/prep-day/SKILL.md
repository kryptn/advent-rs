---
name: prep-day
description: Prepare an Advent of Code day in this repo without solving it - wait for the puzzle to unlock with the advent CLI, generate the day crate, and copy the example input and expected answers from the puzzle page into rstest cases. Use whenever the user asks to prep, set up, scaffold, watch for or get ready for a day or puzzle, or to add the part 2 examples after solving part 1 ("prep day 3", "prep tonight's puzzle", "part 1 is done, prep part 2"). Optional arguments - YEAR DAY.
---

# Prep an Advent of Code day

Set up everything around a puzzle so the user can start solving the moment it
unlocks: the day crate, the puzzle input, and the examples from the puzzle page
as test data.

## The one rule: prepare, never solve

The user does Advent of Code to solve the puzzles themselves. Anything that
does part of the thinking for them spoils it, so this skill only moves data
from the puzzle page into the test module.

That means none of the following, in code, comments, or the final message:

- solution code of any kind, including parsing, helper functions, structs,
  enums, function stubs or type signatures for the solver
- restating, summarising or interpreting the puzzle
- naming algorithms, data structures, crates or approaches
- observations about the input (its size, shape, ranges, edge cases) or about
  what part 2 might be
- tests for intermediate steps, even when the page shows intermediate values -
  choosing what to test shapes the solution

If the user asks for a hint or a solution while this skill is running, that is
a separate request; this skill itself never volunteers one.

## 1. Pick the day

If arguments were given, use them as `YEAR DAY`.

Otherwise work it out from the date in US Eastern time, which is when puzzles
unlock (midnight Eastern):

```sh
TZ=America/New_York date "+%Y %-m %-d"
```

If it is not December, ask which year and day. Otherwise call the Eastern date
"today" and choose:

1. `YEAR/dayDD/` does not exist -> prep today.
2. It exists, and the puzzle page (step 3) shows a part two whose examples are
   not in the tests yet -> add part 2 for today.
3. Otherwise today is fully prepped -> prep tomorrow, which means waiting for
   it to unlock.

`DD` is the zero-padded day (`day03`).

## 2. Wait for the puzzle and create the crate

Fetch the input, waiting for the unlock if needed. Discard stdout: while
waiting, the CLI redraws a countdown many times a second.

```sh
advent get YEAR DAY --wait > /dev/null
```

If the unlock is more than a couple of minutes away, run this in the
background and continue when it finishes, rather than blocking on it. It
retries by itself right after the unlock. If it fails with `400 Bad Request`,
the session cookie has expired: tell the user to run `advent set-cookie` and
stop.

Then create the crate, only if `YEAR/dayDD/` does not exist yet:

```sh
just generate-day YEAR DAY true false > /dev/null
```

Check first, every time: `generate-day` overwrites `src/main.rs` with the
template, which would destroy the user's solution. The redirect is there
because the recipe prints the whole puzzle input, which nobody needs to read.

## 3. Read the puzzle page

```sh
advent page YEAR DAY > <scratch file>
```

The page is never cached, so fetch it fresh on every run. Read the file. Each
part is one `<article class="day-desc">`: one article means only part 1 is
available, two means part 1 is solved and part 2 is open.

From each article take only:

- the example inputs: the `<pre><code>` blocks that are puzzle input
- the final expected answer for each example: usually the last
  `<code><em>...</em></code>` in the article, in the sentence that states the
  example's result

Part 2 often reuses the part 1 example with a new answer, and sometimes gives a
new example. Some puzzles give several small examples, each with its own
answer; take them all.

## 4. Add the test data

Edit `YEAR/dayDD/src/main.rs`. Touch only the example constants and the
`#[case]` lines; leave everything else exactly as it is, especially anything
the user has written.

Put each example input in a constant below the `DAY` constant, as a raw string:

```rust
const TEST_INPUT: &str = r#"first line
second line
last line"#;
```

- Copy the text exactly, with HTML entities decoded (`&lt;` `&gt;` `&amp;`).
  Keep internal blank lines and leading spaces; they are often significant.
- No trailing newline: the real input is trimmed the same way.
- If the text contains `"#`, use more hashes (`r##"..."##`).
- A second, different example becomes `TEST_INPUT_2`, and so on. Short
  one-line examples can go straight into the `#[case]` instead of a constant.

Then put one `#[case]` per example on the matching test, replacing the
template's placeholder `#[case("ADVENT", "ADVENT")]`:

```rust
    #[rstest]
    #[case(TEST_INPUT, "142")]
    fn p1_tests(#[case] given: &str, #[case] expected: &str) {
        assert_eq!(given, expected);
    }
```

Part 1 examples go on `p1_tests`, part 2 examples on `p2_tests`. Keep the
function signature and body as they are, with the expected answer as a string.
The user connects the test to their own code; until then it fails, which is
intended. If they have already changed a test's signature or body, write the
new cases to fit what they have.

When the skill runs again for part 2, leave the part 1 constants and cases
alone and add only what is new. If the data for a part is already there, do
nothing for that part - running the skill twice must not duplicate anything.

If it is not clear which value is an example's final answer, add the input
constant, leave that test's placeholder case in place, and tell the user so.
A guessed expected value is worse than a missing one.

## 5. Check and report

Confirm the crate still compiles, without running anything:

```sh
just test YEAR DAY --no-run
```

Do not commit. Finish with a short report and nothing else:

- the crate path and whether it was created or already existed
- which constants and cases were added, for which part
- anything that could not be extracted

No puzzle summary and no remarks about the puzzle or the input.
