use super::*;
use crate::compat::threads::Threads;
use std::fmt::Write;

/// The numbers a test takes its choices from.
struct Choices(u32);

impl Choices {
    fn below(&mut self, limit: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 12) % limit
    }
}

const HELPERS: u32 = 24;
const CALLERS: u32 = 900;

/// How the helpers and the functions that get one as a pointer are called.
const SIGNATURE: &str = "(%p : ptr, %n : i64, %kind : i64, %text : ptr) -> i64";

/// Functions of all sizes that call earlier and later ones, so that many
/// call each other, and helpers that are worth folding for some of the
/// constants they get and fail for others. Some calls go through a pointer,
/// so that only inlining and simplifying a caller finds out whom it calls.
/// Half of the helpers neither write nor throw without a `kind`.
fn program(seed: u32) -> String {
    let mut choices = Choices(seed);
    let mut text = String::new();
    for line in 0..40 {
        let _ = writeln!(
            text,
            "global @text{line} : obj<8x8> [binding=internal, storage=readonly] = {{\n  i64 {line}\n}}\n"
        );
    }
    let _ = writeln!(
        text,
        "declare function @other(%n : i64) -> i64\n\n\
         function @apply(%f : ptr, %p : ptr, %n : i64, %kind : i64, %text : ptr) -> i64 \
         [binding=internal] {{\n  block ^entry:\n    \
         %r = call i64 %f(%p, %n, %kind, %text) as {SIGNATURE}\n    return i64 %r\n}}\n\n\
         function @leaf(%text : ptr) -> i64 [binding=internal] {{\n  block ^entry:\n    \
         %a = load volatile i64 %text\n    %b = load volatile i64 %text\n    \
         %c = load volatile i64 %text\n    %d = load volatile i64 %text\n    \
         %e = binary xor i64 %a, %b\n    %f = binary xor i64 %c, %d\n    \
         %r = binary add i64 %e, %f\n    return i64 %r\n}}\n"
    );
    for helper in 0..HELPERS {
        let _ = writeln!(
            text,
            "global @slot{helper} : obj<8x8> [binding=internal, storage=readonly] = {{\n  \
             ptr addr @helper{helper}\n}}\n"
        );
        if helper % 2 == 0 {
            text.push_str(&define_helper(helper));
        }
    }
    for f in 0..CALLERS {
        // A late helper has its visit between those of its callers.
        let helper = f * HELPERS / CALLERS;
        if helper % 2 == 1 && f == (helper * CALLERS).div_ceil(HELPERS) {
            text.push_str(&define_helper(helper));
        }
        let binding = match choices.below(3) {
            0 => "binding=strong",
            _ => "binding=internal",
        };
        let _ = writeln!(
            text,
            "function @f{f}(%p : ptr, %n : i64) -> i64 [{binding}] {{\n  block ^entry:\n    \
             %more = cmp gt i64 %n, {}\n    branch %more, ^go, ^done\n  block ^go:\n    \
             %v0 = binary sub i64 %n, 1",
            choices.below(9)
        );
        let steps = 1 + choices.below(9);
        for step in 1..=steps {
            let before = step - 1;
            let _ = match choices.below(8) {
                0 => writeln!(text, "{}", call_helper(&mut choices, f, step)),
                1..=3 => {
                    // Mostly a callee, sometimes a later function.
                    let near = (f + 4).saturating_sub(choices.below(24)) % CALLERS;
                    writeln!(text, "    %v{step} = call i64 @f{near}(%p, %v{before})")
                }
                4 => writeln!(
                    text,
                    "    store volatile i64 %v{before}, %p\n    %v{step} = load volatile i64 %p"
                ),
                _ => writeln!(
                    text,
                    "    %v{step} = binary xor i64 %v{before}, {}",
                    choices.below(99)
                ),
            };
        }
        let _ = writeln!(
            text,
            "    return i64 %v{steps}\n  block ^done:\n    return i64 %n\n}}\n"
        );
    }
    text
}

/// A call of a helper in the function `f`: of an early one in half of the
/// cases, else through a pointer of the late one near `f`.
fn call_helper(choices: &mut Choices, f: u32, step: u32) -> String {
    let (helper, kind, lines, way) = if choices.below(2) == 0 {
        let kind = [0, 0, 1, 7, 8][choices.below(5) as usize];
        (2 * choices.below(HELPERS / 2), kind, 40, choices.below(4))
    } else {
        // Few different constants, so that callers share its copies.
        let kind = choices.below(2);
        ((f * HELPERS / CALLERS) | 1, kind, 2, choices.below(2))
    };
    let line = choices.below(lines);
    let given = format!("%p, %v{}, {kind}, @text{line}", step - 1);
    let call = match way {
        0 => format!("%c{step} = call i64 @apply(@helper{helper}, {given})"),
        1 => format!(
            "%f{step} = load ptr @slot{helper}\n    \
             %c{step} = call i64 %f{step}({given}) as {SIGNATURE}"
        ),
        _ => format!("%c{step} = call i64 @helper{helper}({given})"),
    };
    // What was read before the call is read again after it.
    format!(
        "    %b{step} = load i64 %p\n    {call}\n    %a{step} = load i64 %p\n    \
         %d{step} = binary sub i64 %a{step}, %b{step}\n    \
         %v{step} = binary add i64 %c{step}, %d{step}"
    )
}

fn define_helper(helper: u32) -> String {
    let mut text = format!("function @helper{helper}{SIGNATURE} [binding=internal] {{\n");
    // Half of them are as long for every kind, and some too long for a copy.
    let ends = helper % 4 < 2;
    if ends {
        text.push_str(
            "  block ^entry:\n    %plain = cmp eq i64 %kind, 0\n    \
             branch %plain, ^short, ^long\n  block ^short:\n    \
             %s = load i64 %text\n    %r = binary add i64 %s, %n\n    return i64 %r\n",
        );
    }
    text.push_str("  block ^long:\n");
    // The visit of these changes them, and with them every later copy.
    text.push_str(match helper % 3 {
        0 => "    %x0 = load volatile i64 %text\n",
        _ => "    %x0 = call i64 @leaf(%text)\n",
    });
    // The copies of the late ones fit or not depending on what the visit adds.
    let steps = match helper % 2 {
        0 => 20 + 5 * helper,
        _ => 26 + helper / 2,
    };
    for step in 1..=steps {
        let _ = writeln!(
            text,
            "    %y{step} = binary mul i64 %x{}, %kind\n    \
             %x{step} = binary add i64 %y{step}, %n",
            step - 1
        );
    }
    if ends {
        let _ = writeln!(
            text,
            "    %o = call i64 @other(%x{steps})\n    store i64 %o, %p"
        );
        text.push_str("    return i64 %o\n}\n\n");
    } else {
        let _ = writeln!(
            text,
            "    store i64 %x{steps}, %p\n    return i64 %x{steps}\n}}\n"
        );
    }
    text
}

fn optimize_on(program: &str, threads: Threads) -> String {
    let mut program = parse_program(program);
    let options = OptimizerOptions {
        level: 3,
        threads,
        ..Default::default()
    };
    optimize_program(&mut program, &options, None).unwrap();
    let mut text = ByteString::new();
    write_program(&program, &mut text).unwrap();
    String::from_utf8(text.as_bytes().to_vec()).unwrap()
}

#[test]
fn a_program_is_the_same_on_any_number_of_threads() {
    for seed in 1..=4 {
        let source = program(seed);
        let one = optimize_on(&source, Threads::ONE);
        for count in [2, 8, 32] {
            let several = optimize_on(&source, Threads::exactly(count));
            let differs = one.lines().zip(several.lines()).position(|(a, b)| a != b);
            assert_eq!(
                (differs, one.len()),
                (None, several.len()),
                "seed {seed}, {count} threads"
            );
        }
    }
}

#[test]
fn level_one_is_the_same_on_any_number_of_threads() {
    let source = program(1);
    let run_o1 = |threads| {
        let mut program = parse_program(&source);
        let options = OptimizerOptions {
            level: 1,
            threads,
            ..Default::default()
        };
        optimize_program(&mut program, &options, None).unwrap();
        let mut text = ByteString::new();
        write_program(&program, &mut text).unwrap();
        String::from_utf8(text.as_bytes().to_vec()).unwrap()
    };
    let one = run_o1(Threads::ONE);
    for count in [2, 8] {
        assert_eq!(run_o1(Threads::exactly(count)), one, "O1 {count} threads");
    }
}

#[test]
fn a_repeated_fold_obeys_the_failure_limit_on_every_thread() {
    // A zero mode leaves one call. Each other mode makes a different
    // oversized copy. The last zero is a cache hit only below the limit.
    let mut helper = String::from(
        "declare function @side(%v : i32) -> i32
function @fold(%s0 : i32, %mode : i32) -> i32 {
  block ^entry:
    %bits = binary and i32 %mode, 31
    %zero = cmp eq i32 %bits, 0
    branch %zero, ^short, ^long
  block ^short:
    %q = call i32 @side(%s0)
    return i32 %q
  block ^long:
",
    );
    for n in 1..=44 {
        writeln!(helper, "    %s{n} = call i32 @side(%s{})", n - 1).unwrap();
    }
    helper.push_str("    return i32 %s44\n}\n");
    for failures in [15, 16] {
        let mut source = helper.clone();
        source.push_str("function @user(%v0 : i32) -> i32 {\n  block ^entry:\n");
        for (i, mode) in (0..=failures).chain([0]).enumerate() {
            writeln!(source, "    %v{} = call i32 @fold(%v{i}, {mode})", i + 1).unwrap();
        }
        writeln!(source, "    return i32 %v{}\n}}", failures + 2).unwrap();
        let one = optimize_on(&source, Threads::ONE);
        let calls = body_of(&one, "user").matches("call i32 @fold(").count();
        assert_eq!(calls, if failures == 15 { 15 } else { 17 });
        for count in [2, 8, 32] {
            assert_eq!(optimize_on(&source, Threads::exactly(count)), one);
        }
    }
}

#[test]
fn high_fanout_and_unchanged_waves_match_single_thread() {
    // Exercises:
    // - A large callee (> 220 instructions) called from 40 callers (`counts_calls`
    //   omits ordering barriers for large multi-caller callees while preserving
    //   exact `take_over` verification).
    // - A tiny callee (<= 12 instructions) called from 40 callers (keeps barrier).
    // - Unchanged private/exported bodies across `Once`/`Absorb` (`peek_visit` +
    //   `finish_unchanged_visit` zero-copy path).
    // - Constant-argument specialization and `copy_for_callees` across threads.
    let mut source = String::from(
        "global @snap : obj<16x8> [binding=internal, storage=readonly] = {\n  i64 11\n  i64 29\n}\n\n\
         function @tiny_add(%a : i64, %b : i64) -> i64 [binding=internal] {\n  block ^entry:\n\
             %s = binary add i64 %a, %b\n    %t = binary xor i64 %s, 7\n    return i64 %t\n}\n\n\
         function @big_shared(%p : ptr, %n : i64, %flag : i64) -> i64 [binding=internal] {\n  block ^entry:\n\
             %v0 = load volatile i64 %p\n",
    );
    for i in 1..=120 {
        let _ = writeln!(
            source,
            "    %t{i} = binary mul i64 %v{}, %flag\n    %v{i} = binary add i64 %t{i}, %n",
            i - 1
        );
    }
    source.push_str("    return i64 %v120\n}\n\n");

    // Private single-caller medium body absorbed only in the closing wave.
    source.push_str(
        "function @solo_tail(%p : ptr, %x : i64) -> i64 [binding=internal] {\n  block ^entry:\n\
             %a0 = load volatile i64 %p\n",
    );
    for i in 1..=60 {
        let _ = writeln!(
            source,
            "    %b{i} = load volatile i64 %p\n    %a{i} = binary add i64 %a{}, %b{i}",
            i - 1
        );
    }
    source.push_str("    %r = binary add i64 %a60, %x\n    return i64 %r\n}\n\n");

    // 40 callers hitting both `@big_shared` and `@tiny_add`, plus untouched
    // leaf functions that hit the zero-copy `Once`/`Absorb` fast path.
    for i in 0..40 {
        let flag = if i % 5 == 0 { 1 } else { 3 };
        let extra = if i == 17 {
            "    %s = call i64 @solo_tail(%p, %b)\n    %out = binary add i64 %t, %s\n    return i64 %out\n"
        } else {
            "    %out = binary add i64 %t, %b\n    return i64 %out\n"
        };
        let _ = write!(
            source,
            "function @caller_{i}(%p : ptr, %x : i64) -> i64 [binding=strong] {{\n  block ^entry:\n\
                 %b = call i64 @big_shared(%p, %x, {flag})\n\
                 %t = call i64 @tiny_add(%b, {i})\n\
             {extra}}}\n\n\
             function @unchanged_{i}(%x : i64) -> i64 [binding=strong, no_inline=yes] {{\n  block ^entry:\n\
                 %k = load i64 @snap\n\
                 %r = binary add i64 %x, %k\n\
                 %z = binary xor i64 %r, {i}\n\
                 return i64 %z\n}}\n\n"
        );
    }

    let one = optimize_on(&source, Threads::ONE);
    for count in [4, 8] {
        let par = optimize_on(&source, Threads::exactly(count));
        assert_eq!(par, one, "high-fanout O3 mismatch with {count} threads");
    }
}

#[test]
fn optimizer_fast_paths_preserve_simplifications() {
    // 1. Pure non-memory function with TWO identical calls to a readonly callee
    //    must still run `MemoryForwarding` and deduplicate the second call.
    // 2. Single-block acyclic function with `select` + `cmp` must still simplify.
    // 3. Single-block pure function with one call must stay valid and deterministic.
    let source = "\
function @pure_calc(%x : i64) -> i64 [effects=readnone, repeatable=yes, no_inline=yes] {
  block ^entry:
    %a = binary mul i64 %x, 3
    %b = binary add i64 %a, 17
    return i64 %b
}

function @dedup_pure_calls(%x : i64) -> i64 [binding=strong] {
  block ^entry:
    %c1 = call i64 @pure_calc(%x)
    %c2 = call i64 @pure_calc(%x)
    %sum = binary add i64 %c1, %c2
    return i64 %sum
}

function @single_call_pure(%x : i64) -> i64 [binding=strong] {
  block ^entry:
    %c = call i64 @pure_calc(%x)
    %r = binary add i64 %c, 1
    return i64 %r
}

function @single_block_select(%a : i32, %b : i32) -> i32 [binding=strong] {
  block ^entry:
    %same = cmp eq i32 %a, %a
    %res = select i32 %same, %a, %b
    return i32 %res
}

function @cold_only_callee(%x : i64) -> i64 [binding=internal, no_inline=yes, cold=yes] {
  block ^entry:
    %r = binary add i64 %x, 1
    return i64 %r
}

function @branch_to_noinline_cold(%flag : i1, %x : i64) -> i64 [binding=strong, no_inline=yes] {
  block ^entry:
    branch %flag, ^slow, ^fast
  block ^slow:
    %c = call i64 @cold_only_callee(%x)
    return i64 %c
  block ^fast:
    return i64 %x
}
";
    let one = optimize_on(source, Threads::ONE);
    assert_eq!(
        body_of(&one, "dedup_pure_calls")
            .matches("call i64 @pure_calc(")
            .count(),
        1,
        "MemoryForwarding must still deduplicate repeated pure calls:\n{one}"
    );
    assert!(
        !body_of(&one, "single_block_select").contains("select "),
        "single-block acyclic select should still fold:\n{one}"
    );
    assert!(
        body_of(&one, "branch_to_noinline_cold").contains("branch unlikely"),
        "cold branch prediction must run even when the only callee is no_inline:\n{one}"
    );
    assert_eq!(optimize_on(source, Threads::exactly(4)), one);
}
