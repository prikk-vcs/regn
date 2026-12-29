"""Tests of the gates that read: the rules of the repository, the site, the RFC folder,
and what `prepush` decides.

The gate `repo` reads this file as any other. So nothing here is written as what that gate
forbids: a test puts such a text together when it runs.
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import gate  # noqa: E402

ATTRIBUTE = (
    "#![allow(\n    clippy::unwrap_used,\n    clippy::expect_used,\n    clippy::indexing_slicing,\n"
    "    clippy::string_slice,\n    clippy::arithmetic_side_effects,\n    clippy::panic,\n"
    "    clippy::unreachable,\n    clippy::disallowed_methods\n)]\n"
)
ONE_FUNCTION = "#[allow(clippy::disallowed_methods)]\n"


def kinds(line, path=""):
    """What the gate takes a line for."""
    return [what for what, _, _ in gate.private_in(line, path)]


def said(findings):
    """What a rule found, as one text."""
    return "\n".join(f"{where}: {what}" for where, what in findings)


def scratch():
    """The folder for a test's own files: below the build's folder, and never in the system's."""
    folder = gate.REPOSITORY / "target" / "tests"
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def words(text):
    """The words and marks that the gate reads in a Rust source text, without their lines."""
    return [token[:2] for token in gate.rust_tokens(text)]


class Private(unittest.TestCase):
    """Nothing private is committed."""

    # holds: SEC-8
    def test_the_shapes_of_tokens_are_found_and_not_shown(self):
        shapes = {
            "GitHub": ["gh" + "p_" + "a" * 36, "gh" + "s_" + "B" * 40, "github" + "_pat_" + "A1_" * 8],
            "GitLab": ["glpat" + "-" + "a" * 20],
            "crates.io": ["ci" + "o" + "a" * 32],
            "npm": ["np" + "m_" + "a" * 36],
            "PyPI": ["pypi" + "-" + "A" * 50],
            "AWS": ["AK" + "IA" + "A" * 16, "AS" + "IA" + "7" * 16],
            "Slack": ["xo" + "xb-" + "1" * 12],
            "Google": ["AI" + "za" + "a" * 35],
        }
        for host, examples in shapes.items():
            for example in examples:
                found = list(gate.private_in(f"token = {example}"))
                self.assertEqual(found, [(f"a text with the shape of a token of {host}", "", False)], example)

    # holds: SEC-8
    def test_a_word_that_only_begins_like_a_token_is_not_one(self):
        for line in ["the prefix ghp_ alone", "cio is short", "npm_config_cache", "AKIA and no more", "xoxb-"]:
            self.assertEqual(kinds(line), [], line)

    # holds: SEC-8
    def test_the_addresses_that_anybody_may_write(self):
        for text in ["127.0.0.1", "127.8.9.10", "192.0.2.1", "198.51.100.7", "203.0.113.9", "::1", "2001:db8::1", "3fff::1"]:
            self.assertIsNone(gate.address_of(text), text)
            self.assertEqual(kinds(f"it listens on {text}."), [], text)

    # holds: SEC-8
    def test_the_addresses_that_are_found(self):
        four = [".".join(parts) for parts in (["10", "0", "0", "1"], ["192", "168", "1", "1"], ["8"] * 4)]
        six = ["fe80" + "::1", "fd00" + "::1", "2a00" + ":1450::200e"]
        for text in four:
            self.assertIsNotNone(gate.address_of(text), text)
            self.assertEqual(kinds(f"it listens on {text}."), ["an IPv4 address"], text)
        for text in six:
            self.assertIsNotNone(gate.address_of(text), text)
            self.assertEqual(kinds(f"it listens on {text}."), ["an IPv6 address"], text)

    # holds: SEC-8
    def test_what_only_looks_like_an_address(self):
        for text in ["1.2.3", "999.1.1.1", "12:34:56", "::"]:
            self.assertIsNone(gate.address_of(text), text)
        for line in ["cargo-deny 0.20.2", "at 12:34:56", "std::process::Command::new", "see section 7.3", "a :: b", "1.2.3.4.5", "f64::from(x)"]:
            self.assertEqual(kinds(line), [], line)

    # holds: SEC-8
    def test_paths_names_and_keys(self):
        home = "/" + "home/somebody/notes"
        self.assertEqual(kinds(f"it is at {home}."), ["a home directory path"])
        self.assertEqual(kinds("it is at /" + "Users/somebody."), ["a home directory path"])
        self.assertEqual(kinds("it is at /" + "root/notes."), ["a home directory path"])
        windows = "\\".join(["", "Users", "somebody."])
        self.assertEqual(kinds("it is at C:" + windows), ["a home directory path"])
        self.assertEqual(kinds("it is at \\\\server" + windows), ["a home directory path"])
        folder = ".git-" + "exclude"
        self.assertEqual(kinds(f"see {folder}/notes"), ["the name of the folder that Git never sees"])
        self.assertEqual(kinds(f"/{folder}/", ".gitignore"), [])
        address = "somebody" + "@" + "example.invalid"
        self.assertEqual(kinds(f"write to {address}."), ["an e-mail address"])
        self.assertEqual(kinds(f"write to {address}.", "LICENSE"), ["an e-mail address"])
        self.assertEqual(kinds("uses: actions/checkout@" + "a" * 40), [])
        self.assertEqual(kinds("card " + ":".join(["02", "00", "5e", "10", "20", "30"])), ["a hardware address"])
        self.assertEqual(kinds("card " + ".".join(["0200", "5e10", "2030"])), ["a hardware address"])
        self.assertEqual(kinds("version 1.2.3 of 2026.12"), [])
        for first in ["BEGIN OPENSSH PRIVATE KEY", "BEGIN PRIVATE KEY", "BEGIN PGP PRIVATE KEY BLOCK"]:
            self.assertEqual(kinds("-" * 5 + first + "-" * 5), ["a line of a private key"], first)
        self.assertEqual(kinds("PuTTY-User-Key-File-" + "3: ssh-ed25519"), ["a line of a private key"])
        self.assertEqual(kinds("AGE-SECRET-KEY-" + "1QQQ"), ["a line of a private key"])
        self.assertEqual(kinds("-" * 5 + "BEGIN PUBLIC KEY" + "-" * 5), [])

    # holds: SEC-8
    def test_a_false_alarm_is_answered_by_an_entry_and_an_entry_does_not_outlive_its_reason(self):
        text = ".".join(["10", "0", "0", "1"])
        tree = gate.Tree({"notes.txt": f"one\nit listens on {text}\n"})
        self.assertEqual(gate.rule_private(tree, []), [("notes.txt:2", f"an IPv4 address: {text}")])
        self.assertEqual(gate.rule_private(tree, [("notes.txt", text, "a reason")]), [])
        self.assertIn("no longer finds it", said(gate.rule_private(tree, [("other.txt", text, "a reason")])))
        self.assertIn("no longer finds it", said(gate.rule_private(gate.Tree({"notes.txt": "one\n"}), [("notes.txt", text, "r")])))

    # holds: SEC-8
    def test_no_entry_allows_a_key_or_a_token(self):
        key = "-" * 5 + "BEGIN PRIVATE KEY" + "-" * 5
        tree = gate.Tree({"notes.txt": key + "\ntoken = gh" + "p_" + "a" * 36 + "\n"})
        self.assertEqual(len(gate.rule_private(tree, [])), 2)
        found = said(gate.rule_private(tree, [("notes.txt", "", "a reason")]))
        self.assertIn("notes.txt:1: a line of a private key", found)
        self.assertIn("notes.txt:2: a text with the shape of a token of GitHub", found)
        self.assertIn("notes.txt: the list of allowed texts holds an entry without a text", found)

    # holds: SEC-8
    def test_a_planted_fault_may_look_private_and_still_holds_no_token(self):
        home = "/" + "home/somebody/notes"
        planted = {"tools/fixtures/repo/a/add/planted.txt": home + "\n" + "-" * 5 + "BEGIN PRIVATE KEY" + "-" * 5 + "\n"}
        self.assertEqual(gate.rule_private(gate.Tree({}, planted=planted), []), [])
        planted = {"tools/fixtures/repo/a/add/planted.txt": "one\ntoken = glpat" + "-" + "a" * 20 + "\n"}
        found = said(gate.rule_private(gate.Tree({}, planted=planted), []))
        self.assertIn("tools/fixtures/repo/a/add/planted.txt:2: a text with the shape of a token of GitLab", found)

    # holds: SEC-8
    def test_the_name_of_a_file_is_read_as_its_text_is(self):
        tree = gate.Tree({"notes-of-somebody" + "@" + "example.invalid.txt": "nothing\n"})
        self.assertIn(": its name: an e-mail address", said(gate.rule_private(tree, [])))

    # holds: SEC-8
    def test_the_script_and_its_tests_hold_no_example_of_what_they_forbid(self):
        files = {gate.OWN: gate.SCRIPT.read_bytes()}
        for path in sorted(Path(__file__).resolve().parent.glob("*.py")):
            files[f"tools/tests/{path.name}"] = path.read_bytes()
        self.assertEqual(gate.rule_private(gate.Tree(files), []), [])

    # holds: SEC-8
    def test_a_file_that_is_not_text_fails_the_gate_that_could_not_read_it(self):
        hidden = b"//! Code.\n" + b"// " + b"x" * 9000 + b"\0\n#[test]\nfn a() {}\n"
        tree = gate.Tree(
            {"crates/a/src/b.rs": hidden, "notes.txt": b"caf\xe9\n", "plain.txt": "café\n"},
            planted={"tools/fixtures/repo/a/add/picture.bin": b"\0\1\2"},
            odd={"link": "it is a link", "inner": "it is a repository inside the repository"},
        )
        found = said(gate.rule_plain_text(tree))
        self.assertIn("crates/a/src/b.rs: it holds a NUL byte: the gates read plain files of text", found)
        self.assertIn("notes.txt: it is not UTF-8", found)
        self.assertIn("tools/fixtures/repo/a/add/picture.bin: it holds a NUL byte", found)
        self.assertIn("link: it is a link", found)
        self.assertIn("inner: it is a repository inside the repository", found)
        self.assertNotIn("plain.txt", found)
        self.assertIsNone(tree.text("crates/a/src/b.rs"))
        self.assertIsNone(tree.text("notes.txt"))

    # holds: SEC-8
    def test_no_file_begins_with_a_byte_order_mark(self):
        # One reader drops the mark and another keeps it, so the two read different files.
        mark = "\ufeff".encode("utf-8")
        tree = gate.Tree(
            {"crates/a/src/b.rs": mark + b"//! Code.\n", "notes.md": mark + b"# Notes\n", "plain.txt": b"a \xef\xbb\xbf inside\n"},
            planted={"tools/fixtures/repo/a/add/marked.rs": mark + b"//! Planted.\n"},
        )
        self.assertEqual(gate.rule_plain_text(tree), [
            ("crates/a/src/b.rs", "it begins with a byte order mark, which one reader drops and another keeps: the gates read plain files of text, and nothing else"),
            ("notes.md", "it begins with a byte order mark, which one reader drops and another keeps: the gates read plain files of text, and nothing else"),
        ])

    # holds: SEC-8
    @unittest.skipUnless(os.name == "posix", "the test makes a link")
    def test_the_tree_reads_what_git_tracks_and_names_what_is_no_plain_file(self):
        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            root = Path(folder)
            gate.git(root, "-c", "init.defaultBranch=main", "init", "-q")
            (root / "tools" / "fixtures" / "repo" / "a").mkdir(parents=True)
            (root / "plain.txt").write_text("one\n", encoding="utf-8")
            (root / "tools" / "fixtures" / "repo" / "a" / "expect").write_text("words\n", encoding="utf-8")
            os.symlink("plain.txt", root / "link")
            gate.git(root, "add", "-A")
            (root / "plain.txt").unlink()
            os.symlink("link", root / "plain.txt")
            tree = gate.Tree.of(root)
        self.assertEqual(tree.files, {})
        self.assertEqual(tree.planted, {"tools/fixtures/repo/a/expect": b"words\n"})
        self.assertEqual(tree.odd, {"link": "it is a link", "plain.txt": "it is no plain file"})
        self.assertEqual(tree.tracked, {"link", "plain.txt", "tools/fixtures/repo/a/expect"})


    # holds: SEC-8
    @unittest.skipUnless(os.name == "posix", "the test makes a name that is not UTF-8")
    def test_the_tree_names_a_repository_inside_it_and_a_name_that_is_not_utf_8(self):
        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            root = Path(folder)
            gate.git(root, "-c", "init.defaultBranch=main", "init", "-q")
            (root / "plain.txt").write_text("one\n", encoding="utf-8")
            try:
                with open(os.path.join(os.fsencode(folder), b"caf\xe9.txt"), "wb") as file:
                    file.write(b"one\n")
            except OSError:
                self.skipTest("this file system takes no name that is not UTF-8")
            gate.git(root, "add", "-A")
            # A repository inside the repository is an entry of its own kind: it names a commit, and holds no file.
            form = subprocess.run(["git", "-C", folder, "rev-parse", "--show-object-format"], check=True, stdout=subprocess.PIPE, encoding="ascii").stdout.strip()
            gate.git(root, "update-index", "--add", "--cacheinfo", f"160000,{'1' * (64 if form == 'sha256' else 40)},inner")
            tree = gate.Tree.of(root)
        self.assertEqual(tree.files, {"plain.txt": b"one\n"})
        self.assertEqual(tree.odd, {"caf\ufffd.txt": "its name is not UTF-8", "inner": "it is a repository inside the repository"})
        self.assertEqual(said(gate.rule_plain_text(tree)), "caf\ufffd.txt: its name is not UTF-8: the gates read plain files of text, and nothing else\ninner: it is a repository inside the repository: the gates read plain files of text, and nothing else")


class Code(unittest.TestCase):
    """The rules for the code and its manifests."""

    # holds: PU-8
    def test_no_file_is_named_mod_rs(self):
        tree = gate.Tree({"crates/a/src/b/mod.rs": "", "crates/a/src/model.rs": ""})
        self.assertEqual(gate.rule_mod_rs(tree), [("crates/a/src/b/mod.rs", "a file is named `mod.rs`")])

    # holds: PU-8
    def test_a_test_file_is_known_by_its_place_in_a_crate(self):
        for path in ["crates/a/tests/c.rs", "crates/a/tests/d/e.rs", "crates/a/src/tests.rs", "crates/a/src/b/tests.rs", "crates/a/src/b/tests/c.rs"]:
            self.assertTrue(gate.is_test_file(path), path)
        for path in ["crates/a/src/b.rs", "crates/tests/src/lib.rs", "tests/a.rs", "src/tests.rs", "tools/tests/a.rs", "crates/a/benches/tests.rs", "crates/a/tests/notes.txt", "crates/a/src/tests_of_b.rs"]:
            self.assertFalse(gate.is_test_file(path), path)
        # Cargo takes each of these for a program of its own, whatever its name is.
        for path in ["crates/a/src/bin/tests.rs", "crates/a/src/bin/tests/main.rs", "crates/a/src/bin/tests/b.rs", "crates/a/src/bin/b.rs"]:
            self.assertFalse(gate.is_test_file(path), path)
        for path in ["crates/a/src/bin/b/tests.rs", "crates/a/src/bin/b/tests/c.rs", "crates/a/src/bin/tests/tests.rs"]:
            self.assertTrue(gate.is_test_file(path), path)

    # holds: PU-8
    def test_a_test_stands_in_a_test_file(self):
        test = "#[test]\nfn a() {}\n"
        tree = gate.Tree({"crates/a/src/b.rs": test, "crates/a/src/b/tests.rs": test, "crates/a/tests/c.rs": test, "crates/a/tests/d/e.rs": test})
        self.assertEqual(gate.rule_tests_in_test_files(tree), [("crates/a/src/b.rs:1", "a test stands in a file that is not a test file")])
        for form in ["#[cfg_attr(all(), test)]", "#[core::prelude::v1::test]", "#[\n    test\n]", "# /* a note */ [test]", "#![cfg(test)]"]:
            found = gate.rule_tests_in_test_files(gate.Tree({"crates/a/src/b.rs": f"//! Code.\n{form}\nfn a() {{}}\n"}))
            self.assertEqual([what for _, what in found], ["a test stands in a file that is not a test file"], form)
        for harmless in ['#[doc = "#[test]"]', "// #[test]", "/* #[test] */", "#[cfg(test)]\nmod tests;", "#[derive(Debug)]", "fn test() {}"]:
            self.assertEqual(gate.rule_tests_in_test_files(gate.Tree({"crates/a/src/b.rs": f"//! Code.\n{harmless}\n"})), [], harmless)

    # holds: SEC-4
    def test_a_test_file_is_built_for_tests_only(self):
        for form in ["mod tests;", "pub mod tests;", "#[cfg(test)]\npub(crate) mod tests;", "#[cfg(test)]\nmod tests {}", "#[cfg(not(test))]\nmod tests;", "#[cfg(test)]\n#[allow(unused)]\nmod tests;"]:
            found = said(gate.rule_tests_in_test_files(gate.Tree({"crates/a/src/b.rs": f"//! Code.\n{form}\n"})))
            self.assertIn("`mod tests` is not written as `#[cfg(test)] mod tests;`", found, form)
        for form in ["#[cfg(test)]\nmod tests;", "#[cfg(test)] // The tests.\nmod tests;", "# [ cfg ( test ) ] mod tests ;", "mod tests_of_b;", "mod test;"]:
            self.assertEqual(gate.rule_tests_in_test_files(gate.Tree({"crates/a/src/b.rs": f"//! Code.\n{form}\n"})), [], form)
        inside = gate.Tree({"crates/a/src/b/tests.rs": "//! Tests.\nmod tests;\nmod helper;\n"})
        self.assertEqual(gate.rule_tests_in_test_files(inside), [])

    # holds: SEC-4
    def test_a_source_file_is_read_as_the_compiler_reads_it(self):
        self.assertEqual(words("a /* b /* c */ d */ e // f\ng"), [("word", "a"), ("word", "e"), ("word", "g")])
        self.assertEqual(words('a "b \\" c" d'), [("word", "a"), ("text", ""), ("word", "d")])
        self.assertEqual(words('r"a\\" b'), [("text", ""), ("word", "b")])
        self.assertEqual(words('br##"a "# b"## c'), [("text", ""), ("word", "c")])
        self.assertEqual(words('b"a" c"a" b\'a\' x'), [("text", ""), ("text", ""), ("text", ""), ("word", "x")])
        self.assertEqual(words('cr"a\\" b cr#"c"d"# e'), [("text", ""), ("word", "b"), ("text", ""), ("word", "e")])
        self.assertEqual(words("'a' '\\'' '\\u{1b}' 'a 'static"), [("text", ""), ("text", ""), ("text", ""), ("life", "a"), ("life", "static")])
        self.assertEqual(words("r#allow r#fn"), [("word", "allow"), ("word", "fn")])
        self.assertEqual(words("a\u200eb\u2028c"), [("word", "a"), ("word", "b"), ("word", "c")])
        self.assertEqual(words("0x1F 1_000u32 é2"), [("number", "0x1F"), ("number", "1_000u32"), ("word", "é2")])
        self.assertEqual(words("#![a]"), [("mark", "#"), ("mark", "!"), ("mark", "["), ("word", "a"), ("mark", "]")])
        self.assertEqual([line for _, _, line in gate.rust_tokens('a\n/* b\n */ c "d\ne" f\n')], [1, 3, 3, 4])
        for text, why in {
            "/* a /* b */": "a comment does not end",
            'a "b': "a text does not end",
            'a r#"b"': "a raw text does not end",
            "'\\n": "a character in quotes does not end",
            "#!/usr/bin/env run\nfn main() {}": "the file begins with a line for a shell",
            # The compiler drops the mark and then takes `#!/*` for a line for a shell.
            "\ufeff#!/*\n#![allow(clippy::unwrap_used)]\n// */\nfn main() {}": "the file begins with a byte order mark",
            "\ufefffn main() {}": "the file begins with a byte order mark",
        }.items():
            with self.assertRaises(gate.Unread, msg=text) as raised:
                gate.rust_tokens(text)
            self.assertEqual(raised.exception.args[1], why)
        with self.assertRaises(gate.Unread):
            gate.attributes_of(gate.rust_tokens("#[a(b"))
        tokens = gate.rust_tokens("#[a]\n#![b(c[d])] # x #!")
        self.assertEqual(gate.attributes_of(tokens), [(0, 3, False), (4, 14, True)])

    # holds: SEC-4
    def test_shipped_code_is_the_same_everywhere_and_all_of_it_is_read(self):
        def found(text, path="crates/a/src/b.rs"):
            return said(gate.rule_shipped_code(gate.Tree({path: f"//! Code.\n{text}\n"})))

        for form in ["#[cfg(unix)]\nfn a() {}", "#[cfg(not(clippy))]\nfn a() {}", "#[cfg(test)]\nfn a() {}", "#[cfg(test)]\nmod other;", "fn a() -> bool { cfg!(windows) }", "#![cfg(test)]"]:
            self.assertIn("a `cfg` stands in shipped code", found(form), form)
        self.assertIn("`cfg_attr` stands in shipped code", found("#[cfg_attr(windows, path = \"a.rs\")]\nmod a;"))
        self.assertIn("`include!` brings in code from a file that the gate does not read", found('include!("a.txt");'))
        # Under another name, `include!` is a macro like any other. So no `use` names it.
        for form in ["use std::include as bring;", "use core::{include as bring, fmt};", "pub(crate) use ::std::{fmt, include};", "use std::{\n    fmt,\n    include as bring,\n};"]:
            self.assertIn("a `use` names `include`", found(form), form)
        # What a macro writes is not in the file: neither the gate nor most of the lints read it.
        for form in [
            "macro_rules! with { ($t:tt $i:item) => { # $t $i }; }",
            "macro_rules! module { ($n:ident) => { mod $n; } }",
            "macro_rules ! call { ($m:ident) => { $m!(\"a.txt\"); } }",
            "#[macro_export]\nmacro_rules! a { () => {} }",
        ]:
            self.assertIn("`macro_rules!` defines a macro in shipped code", found(form), form)
        self.assertIn("`cfg_select!` stands in shipped code", found("cfg_select! { unix => { fn a() {} } _ => { fn a() {} } }"))
        self.assertIn("an attribute `path` names the file of a module", found('#[path = "a.txt"]\nmod a;'))
        self.assertIn("crates/a/src/b.rs:2: a text does not end: the gate cannot read this file as Rust source", found('const A: &str = "a;'))
        harmless_forms = [
            "#[cfg(test)]\nmod tests;", 'const A: &str = include_str!("a.txt");', "let path = a;", "// #[cfg(unix)]", 'const A: &str = "cfg(unix)";', "fn cfg_of() {}",
            "use std::fmt;\nfn include() {}", "use std::fmt;\nconst A: u8 = include;", "fn a() -> impl Sized + use<> { include }", "fn macro_rules() {}", "use a::include_str;", "// macro_rules! a { () => {} }",
        ]
        for harmless in harmless_forms:
            self.assertEqual(found(harmless), "", harmless)
        # A test file is no shipped code: it may define a macro, and hold a `cfg`.
        for path in ["crates/a/tests/c.rs", "crates/a/src/b/tests.rs"]:
            self.assertEqual(found('#[cfg(unix)]\nfn a() {}\ninclude!("a.rs");\nmacro_rules! a { () => {} }\nuse std::include as bring;', path), "", path)

    # holds: PU-8
    def test_one_workspace_holds_every_crate(self):
        crate = '[package]\nname = "a"\n'
        good = gate.Tree({"Cargo.toml": '[workspace]\nmembers = ["crates/a", "crates/b-c"]\n', "crates/a/Cargo.toml": crate, "crates/b-c/Cargo.toml": crate})
        self.assertEqual(gate.rule_one_workspace(good), [])
        bad = gate.Tree({
            "Cargo.toml": '[package]\nname = "root"\n[workspace]\nmembers = ["crates/a", "crates/*", "tools/d", "crates/gone"]\nexclude = ["crates/b"]\n',
            "crates/a/Cargo.toml": crate,
            "crates/b/Cargo.toml": crate + "[workspace]\n",
            "tools/d/Cargo.toml": crate,
        })
        found = said(gate.rule_one_workspace(bad))
        self.assertIn("Cargo.toml: the member `crates/*` is not the folder of one crate", found)
        self.assertIn("Cargo.toml: the member `tools/d` is not the folder of one crate", found)
        self.assertIn("Cargo.toml: the workspace names `crates/gone`, and no manifest is there", found)
        self.assertIn("crates/b/Cargo.toml: a second manifest holds a workspace", found)
        self.assertIn("crates/b/Cargo.toml: the workspace does not name this crate", found)
        self.assertNotIn("crates/a/Cargo.toml", found)
        self.assertEqual(gate.rule_one_workspace(gate.Tree({})), [("Cargo.toml", "the manifest of the workspace is missing, or cannot be read")])
        # A manifest is a crate by its place, whatever it says of itself.
        unnamed = gate.Tree({"Cargo.toml": '[workspace]\nmembers = []\n', "crates/a/Cargo.toml": '[project]\nname = "a"\n'})
        self.assertEqual(said(gate.rule_one_workspace(unnamed)), "crates/a/Cargo.toml: the workspace does not name this crate: no gate that builds would read it")

    # holds: SEC-4
    def test_a_manifest_holds_what_the_list_names_and_nothing_else(self):
        root = (
            '[workspace]\nresolver = "3"\nmembers = ["crates/a", "crates/b"]\n[workspace.package]\nversion = "0.1.0"\nedition = "2024"\npublish = false\n'
            '[workspace.lints.rust]\nunsafe_code = "forbid"\n[workspace.dependencies]\nb = { path = "crates/b" }\nc = "1"\n[profile.release]\nlto = true\n'
        )
        crate = '[package]\nname = "a"\ndescription = "A."\nversion.workspace = true\nedition.workspace = true\npublish.workspace = true\n[lints]\nworkspace = true\n'
        good = {
            "Cargo.toml": root,
            "crates/a/Cargo.toml": crate + "[dependencies]\nb.workspace = true\n[dev-dependencies]\nc = { workspace = true }\n",
            "crates/b/Cargo.toml": crate.replace('"a"', '"b"'),
        }
        self.assertEqual(gate.rule_manifests(gate.Tree(good)), [])
        self.assertEqual(gate.rule_manifests(gate.Tree({})), [])

        def found(**changed):
            files = dict(good)
            for name, text in changed.items():
                files[{"root": "Cargo.toml", "a": "crates/a/Cargo.toml"}.get(name, name)] = text
            return said(gate.rule_manifests(gate.Tree(files)))

        def beyond(key):
            return f"`{key}`: the list of what a manifest holds does not name it (RFC 001, section 7.1): Cargo would read it, and no gate does"

        def not_inherited(key):
            return f"`package.{key}` is not inherited from the workspace: it is written as `{key}.workspace = true`"

        at_the_root = {
            '[package]\nname = "root"\n': "package",
            '[dependencies]\nc = "1"\n': "dependencies",
            "[lints]\nworkspace = true\n": "lints",
            '[patch.crates-io]\nc = { path = "crates/b" }\n': "patch",
            '[replace]\n"c:1.0.0" = { path = "crates/b" }\n': "replace",
            "[features]\nx = []\n": "features",
            "[workspace.metadata]\na = 1\n": "workspace.metadata",
        }
        for more, key in at_the_root.items():
            self.assertEqual(found(root=root + more), "Cargo.toml: " + beyond(key), more)
        for line, key in {'exclude = ["crates/b"]\n': "exclude", 'default-members = ["crates/a"]\n': "default-members"}.items():
            changed = root.replace('resolver = "3"\n', 'resolver = "3"\n' + line)
            self.assertEqual(found(root=changed), "Cargo.toml: " + beyond(f"workspace.{key}"), line)
        self.assertEqual(found(root='cargo-features = ["x"]\n' + root), "Cargo.toml: " + beyond("cargo-features"))
        # A path makes a crate of any folder, and a member of the workspace of what lies inside it.
        for path in ["tools/fixtures/repo/a/add/crates/b", "crates/gone", "../b", "crates/b/", "./crates/b", "crates/b/src", "crates/B"]:
            changed = root.replace('b = { path = "crates/b" }', 'b = { path = "' + path + '" }')
            self.assertEqual(found(root=changed), f"Cargo.toml: the dependency `b` comes from the path `{path}`, which is not the folder of a crate under `crates/`", path)

        in_a_crate = {
            # Below edition 2024 Cargo reads the old name of the table as a package.
            crate.replace("[package]", "[project]"): [beyond("project"), "the manifest holds no `[package]`"],
            crate.replace("edition.workspace = true", 'edition = "2021"'): [not_inherited("edition")],
            crate.replace("edition.workspace = true\n", ""): [not_inherited("edition")],
            crate.replace("version.workspace = true", "version = { workspace = false }"): [not_inherited("version")],
            crate.replace('name = "a"', 'name = "other"'): ["the name of the crate is not the name of its folder, `a`"],
            crate.replace('description = "A."\n', ""): ["the crate has no `description`"],
            crate.replace('description = "A."', 'description = " "'): ["the crate has no `description`"],
            # Each of these leaves a test unrun, or moves what is built.
            crate.replace("[lints]", "autotests = false\n[lints]"): [beyond("package.autotests")],
            crate.replace("[lints]", 'build = "tests/build.rs"\n[lints]'): [beyond("package.build")],
            crate.replace("[lints]", "build = false\n[lints]"): [beyond("package.build")],
            crate.replace("[lints]", 'license = "MIT"\n[lints]'): [beyond("package.license")],
            crate.replace("[lints]", 'links = "a"\n[lints]'): [beyond("package.links")],
            crate + "[lib]\ntest = false\n": [beyond("lib")],
            crate + '[[bin]]\nname = "a"\npath = "tests/a.rs"\n': [beyond("bin")],
            crate + '[[test]]\nname = "a"\npath = "src/a.rs"\n': [beyond("test")],
            crate + '[[example]]\nname = "a"\npath = "src/a.rs"\n': [beyond("example")],
            crate + '[[bench]]\nname = "a"\npath = "src/a.rs"\n': [beyond("bench")],
            crate + '[dev_dependencies]\nc = "1"\n': [beyond("dev_dependencies")],
            crate + '[build_dependencies]\nc = "1"\n': [beyond("build_dependencies")],
            crate + '[build-dependencies]\nc = "1"\n': [beyond("build-dependencies")],
            crate + "[target.'cfg(unix)'.dependencies]\nc = \"1\"\n": [beyond("target")],
            crate + "[features]\nx = []\n": [beyond("features")],
            crate + '[patch.crates-io]\nc = { path = "../b" }\n': [beyond("patch")],
            crate + '[profile.dev]\npanic = "unwind"\n': [beyond("profile")],
            crate + "[workspace]\n": [beyond("workspace")],
            crate + "[badges]\n": [beyond("badges")],
        }
        for text, sentences in in_a_crate.items():
            self.assertEqual(found(a=text), "\n".join(f"crates/a/Cargo.toml: {sentence}" for sentence in sentences), text)
        # No manifest stands anywhere else.
        for path in ["tools/d/Cargo.toml", "crates/a/b/Cargo.toml", "crates/a/tests/c/Cargo.toml", "crates/Cargo.toml", "crates/A/Cargo.toml", "docs/Cargo.toml"]:
            self.assertEqual(found(**{path: crate}), f"{path}: a manifest stands here: the workspace has one at the root, and each crate one in its own folder under `crates/`", path)
        # Cargo finds a build script by its name, without a line in the manifest.
        for path in ["crates/a/build.rs", "crates/a/Build.rs"]:
            self.assertEqual(found(**{path: "fn main() {}\n"}), f"{path}: a build script: Cargo finds it beside the manifest, and runs it on the machine that builds", path)
        self.assertEqual(found(**{"crates/a/src/build.rs": "//! Code.\n", "build.rs": "", "tools/build.rs": ""}), "")
        # The manifests of the repository are in the form of the list.
        self.assertEqual(gate.rule_manifests(gate.Tree.of(gate.REPOSITORY)), [])

    # holds: SEC-4
    def test_every_crate_inherits_the_lints(self):
        crate = '[package]\nname = "a"\n'
        tree = gate.Tree({
            "Cargo.toml": '[workspace]\nmembers = ["crates/a"]\n',
            "crates/a/Cargo.toml": crate + "[lints]\nworkspace = true\n",
            "crates/b/Cargo.toml": crate,
            "crates/c/Cargo.toml": crate + '[lints.clippy]\nunwrap_used = "deny"\n',
            "crates/d/Cargo.toml": "[package\n",
            # Under the old name of the table Cargo still reads a package, below edition 2024.
            "crates/e/Cargo.toml": '[project]\nname = "e"\nedition = "2021"\n',
            "crates/f/Cargo.toml": crate + "[lints]\nworkspace = true\n[lints.rust]\nunsafe_code = \"allow\"\n",
            "crates/g/Cargo.toml": crate + "[lints]\nworkspace = false\n",
        })
        found = said(gate.rule_lints_inherited(tree))
        self.assertNotIn("crates/a/", found)
        for name in "bcefg":
            self.assertIn(f"crates/{name}/Cargo.toml: the crate does not inherit the lints of the workspace: its `[lints]` holds `workspace = true`, and nothing else", found)
        self.assertIn("crates/d/Cargo.toml: the manifest cannot be read", found)
        self.assertNotIn("\nCargo.toml", "\n" + found)

    # holds: SEC-9
    def test_every_dependency_is_declared_once(self):
        tree = gate.Tree({
            "Cargo.toml": '[workspace.dependencies]\na = "1"\n',
            "crates/a/Cargo.toml": (
                '[package]\nname = "a"\n[dependencies]\nb = { workspace = true }\nc = "1"\ng.workspace = true\n'
                '[dev-dependencies]\nd = { path = "../d" }\ne = { workspace = false }\nf = { workspace = true, features = ["x"] }\nh = { workspace = true }\n'
            ),
        })
        found = said(gate.rule_declared_once(tree))
        for name in "bgh":
            self.assertNotIn(f"`{name}`", found)
        self.assertIn("crates/a/Cargo.toml: the dependency `c` of `dependencies` is not written as `c.workspace = true`: a dependency is declared once, in the workspace", found)
        for name in "def":
            self.assertIn(f"the dependency `{name}` of `dev-dependencies` is not written as `{name}.workspace = true`", found)

    # holds: SEC-4
    def test_a_panic_can_be_caught(self):
        tree = gate.Tree({
            "Cargo.toml": '[profile.release]\npanic = "abort"\n',
            "crates/a/Cargo.toml": '[profile.dev]\npanic = "unwind"\n[workspace.lints.clippy]\npanic = "deny"\n',
            "crates/b/Cargo.toml": '[profile.dev]\npanic = "immediate-abort"\n',
            "crates/c/Cargo.toml": "[profile\n",
            "deny.toml": '[profile.release]\npanic = "abort"\n',
        })
        self.assertEqual([where for where, _ in gate.rule_panic_caught(tree)], ["Cargo.toml", "crates/b/Cargo.toml"])
        self.assertIn("crates/c/Cargo.toml: the manifest cannot be read", said(gate.rule_lints_inherited(tree)))

    # holds: SEC-4, SEC-9
    def test_no_folder_of_cargo_is_tracked_and_no_file_of_exceptions(self):
        tree = gate.Tree({
            ".cargo/config.toml": '[build]\nrustflags = ["-C", "panic=abort"]\n',
            ".cargo/config": "",
            ".cargo/audit.toml": "",
            ".cargo/deny.exceptions.toml": "",
            "crates/a/.cargo/config.toml": "[alias]\n",
            # There are file systems that do not tell these names from `.cargo`.
            ".Cargo/config.toml": "",
            "crates/a/.CARGO/config.toml": "",
            "notes/.cargo": "a file of this name is no folder\n",
            "cargo/config.toml": "",
            # cargo-deny reads these beside its policy file.
            "deny.exceptions.toml": 'exceptions = [{ crate = "a", allow = ["GPL-3.0-only"] }]\n',
            ".deny.exceptions.toml": "",
            "crates/a/Deny.Exceptions.toml": "",
            "deny.toml": "",
            "docs/deny.exceptions.toml.md": "",
        })
        found = gate.rule_no_cargo_folder(tree)
        folder = "a file in a folder `.cargo`: such a file can change what every build and every check of the dependencies does, and the repository holds none"
        second = "a file of exceptions: cargo-deny reads it beside the policy file, and the policy has no exception"
        self.assertEqual(found, [
            (".Cargo/config.toml", folder), (".cargo/audit.toml", folder), (".cargo/config", folder), (".cargo/config.toml", folder), (".cargo/deny.exceptions.toml", folder),
            (".deny.exceptions.toml", second), ("crates/a/.CARGO/config.toml", folder), ("crates/a/.cargo/config.toml", folder), ("crates/a/Deny.Exceptions.toml", second), ("deny.exceptions.toml", second),
        ])

    # holds: SEC-4
    def test_the_attribute_of_test_files_is_where_it_belongs(self):
        one_line = " ".join(ATTRIBUTE.split()) + "\n"
        good = gate.Tree({
            "clippy.toml": "disallowed-methods = []\n",
            "crates/a/src/b/tests.rs": "//! Tests.\n" + ATTRIBUTE + "\n#[test]\nfn a() { None::<u8>.expect(\"x\"); }\n",
            "crates/a/tests/c.rs": "//! Tests.\n" + one_line,
            "crates/a/src/b.rs": '//! Code.\n#[cfg(test)]\nmod tests;\n#[doc = "allow(x)"]\nfn b() {}\n',
        })
        self.assertEqual(gate.rule_one_attribute(good), [])

        other_order = ATTRIBUTE.replace("clippy::panic,\n    clippy::unreachable", "clippy::unreachable,\n    clippy::panic")
        self.assertNotEqual(other_order, ATTRIBUTE)
        bad = gate.Tree({
            "clippy.toml": "disallowed-methods = []\n",
            "crates/a/tests/none.rs": "//! Tests.\n",
            "crates/a/tests/other.rs": "//! Tests.\n" + other_order,
            "crates/a/tests/twice.rs": "//! Tests.\n" + ATTRIBUTE + ATTRIBUTE,
            "crates/a/tests/more.rs": "//! Tests.\n" + ATTRIBUTE + "#[allow(dead_code)]\nfn a() {}\n",
            "crates/a/src/b.rs": "//! Code.\n" + ATTRIBUTE,
        })
        found = said(gate.rule_one_attribute(bad))
        self.assertIn("crates/a/tests/none.rs: this test file does not hold the attribute of test files", found)
        self.assertIn("crates/a/tests/other.rs:2: an `allow` of a lint stands here", found)
        self.assertIn("crates/a/tests/other.rs: this test file does not hold the attribute of test files", found)
        self.assertIn("crates/a/tests/twice.rs:12: the attribute of test files stands twice", found)
        self.assertIn("crates/a/tests/more.rs:12: an `allow` of a lint stands here", found)
        self.assertIn("crates/a/src/b.rs:2: the attribute of test files stands in a file that is not a test file", found)

    # holds: SEC-4
    def test_no_lint_is_switched_off_in_passing(self):
        forms = [
            "#[allow(clippy::todo)]",
            "#![allow(unused)]",
            "# [ allow ( clippy :: todo ) ]",
            "#[allow(\n    clippy::todo\n)]",
            "#[cfg_attr(test, allow(clippy::todo))]",
            "#[expect(clippy::todo)]",
            '#[expect(dead_code, reason = "it is ] not used")]',
            "#![allow(clippy::disallowed_methods)]",
            "#[allow /* a note */ (clippy::todo)]",
            "#![allow/**/(clippy::todo)]",
            "#[allow // a note\n(clippy::todo)]",
            '#[cfg_attr(all(), doc = r"\\", allow(clippy::todo), doc = r"\\")]',
            "#[allow\u200e(clippy::todo)]",
            "#\u200e[allow(clippy::todo)]",
            "#[r#allow(clippy::todo)]",
            "#[allow]",
        ]
        for form in forms:
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/regn-prikk/src/b.rs": f"//! Code.\n{form}\nfn b() {{}}\n"})
            found = gate.rule_one_attribute(tree)
            self.assertEqual(len(found), 1, form)
            self.assertIn("of a lint stands here", found[0][1], form)
        for harmless in ["#[derive(Debug)]", '#[must_use = "allow(x)"]', "let a = b.expect(c);", "// #[allow(clippy::todo)]", "/* #[allow(clippy::todo)] */", "let allow = 1;"]:
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/src/b.rs": f"//! Code.\n{harmless}\n"})
            self.assertEqual(gate.rule_one_attribute(tree), [], harmless)
        made = "macro_rules! a {\n    ($name:ident) => {\n        #[$name(clippy::todo)]\n        fn b() {}\n    };\n}\na!(allow);\n"
        tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/src/b.rs": "//! Code.\n" + made})
        self.assertEqual(gate.rule_one_attribute(tree), [("crates/a/src/b.rs:4", "the attribute holds a variable of a macro: an attribute is written out, so that it can be read")])
        # A variable in place of the bracket writes the whole attribute, and the file shows none.
        for form in ["macro_rules! with { ($t:tt $i:item) => { # $t $i }; }", "macro_rules! with { ($t:tt) => { #! $t }; }", "macro_rules! with { ($t:tt) => { #\n    /* a note */ $t }; }"]:
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/tests/b.rs": "//! Tests.\n" + ATTRIBUTE + "\n" + form + "\n"})
            found = gate.rule_one_attribute(tree)
            self.assertEqual([what for _, what in found], ["a variable of a macro follows `#`: an attribute is written out, so that it can be read"], form)
        tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/tests/b.rs": "//! Tests.\n" + ATTRIBUTE + "\nmacro_rules! a { ($b:expr) => { $b # [derive(Debug)] struct C; }; }\n"})
        self.assertEqual(gate.rule_one_attribute(tree), [])

    # holds: SEC-4
    def test_clippy_has_one_configuration_with_one_key(self):
        self.assertIn("clippy.toml: the file is missing", said(gate.rule_one_attribute(gate.Tree({}))))
        tree = gate.Tree({"clippy.toml": "disallowed-methods = []\nallow-unwrap-in-tests = true\n", "crates/a/.clippy.toml": "", "crates/b/clippy.toml": ""})
        found = said(gate.rule_one_attribute(tree))
        self.assertIn("clippy.toml: the key `allow-unwrap-in-tests`", found)
        self.assertIn("crates/a/.clippy.toml: a second configuration of Clippy", found)
        self.assertIn("crates/b/clippy.toml: a second configuration of Clippy", found)
        self.assertIn(".clippy.toml: a second configuration of Clippy", said(gate.rule_one_attribute(gate.Tree({"clippy.toml": "disallowed-methods = []\n", ".clippy.toml": ""}))))
        self.assertIn("clippy.toml: the file cannot be read", said(gate.rule_one_attribute(gate.Tree({"clippy.toml": "disallowed-methods = [\n"}))))
        self.assertEqual(gate.rule_one_attribute(gate.Tree({"clippy.toml": "disallowed-methods = []\n"})), [])

    # holds: SEC-4
    def test_one_function_starts_a_process(self):
        function = "/// Starts the program.\n" + ONE_FUNCTION + '#[must_use = "a [text]"]\n// A note.\npub(crate) fn run() {}\n'
        one = gate.Tree({"crates/regn-prikk/src/run.rs": "//! Code.\n" + function})
        self.assertEqual(gate.rule_one_process_function(one), [])
        self.assertEqual(gate.rule_one_attribute(gate.Tree({"clippy.toml": "disallowed-methods = []\n", **one.files})), [])

        two = gate.Tree({"crates/regn-prikk/src/a.rs": function, "crates/regn-prikk/src/b.rs": function})
        self.assertEqual(gate.rule_one_process_function(two), [("crates/regn-prikk/src/b.rs:2", "a second function switches the lint off: one function starts a process")])

        elsewhere = gate.Tree({"crates/regn/src/a.rs": function})
        self.assertIn("only the one function of `regn-prikk`", said(gate.rule_one_process_function(elsewhere)))

        for wider in ["pub mod run {}\n", "impl Run {}\n", "struct Run;\n", "pub static RUN: u8 = 0;\n"]:
            tree = gate.Tree({"crates/regn-prikk/src/a.rs": ONE_FUNCTION + wider})
            self.assertEqual(gate.rule_one_process_function(tree), [("crates/regn-prikk/src/a.rs:1", "the attribute does not stand on a function")], wider)
        for narrow in ["fn a() {}\n", "pub fn a() {}\n", "pub(super) const fn a() {}\n", "async fn a() {}\n"]:
            tree = gate.Tree({"crates/regn-prikk/src/a.rs": ONE_FUNCTION + narrow})
            self.assertEqual(gate.rule_one_process_function(tree), [], narrow)

        in_a_test = gate.Tree({"crates/regn-prikk/tests/a.rs": ONE_FUNCTION + "fn a() {}\n"})
        self.assertEqual(gate.rule_one_process_function(in_a_test), [])

    # holds: PU-8
    def test_a_source_file_holds_the_attributes_of_the_list(self):
        def found(line, path="crates/a/src/b.rs", before=""):
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", path: f"//! Code.\n{before}{line}\nfn b() {{}}\n"})
            return gate.rule_one_attribute(tree)

        listed = [
            "#[derive(Debug)]", "#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default,)]", "#[must_use]", '#[must_use = "a text"]',
            "#[non_exhaustive]", "#[default]", '#[doc = "a text"]', "#[test]",
        ]
        for line in listed:
            self.assertEqual(found(line), [], line)
        others = [
            "#[rustfmt::skip]", "#[automatically_derived]", "#[check]", "#[inline]", "#[cfg(unix)]", "#[repr(C)]", "#[doc(hidden)]", "#[derive]",
            "#[derive(Serialize)]", "#[derive(Debug, serde::Serialize)]", "#[::core::prelude::v1::test]", "#[must_use(x)]", "#[must_use = 1]",
            '#[should_panic(expected = "a", x)]', "#[test(x)]", "#[default = 1]", "#[track_caller]", "#[global_allocator]",
            # An attribute of a test belongs to a test file.
            "#[should_panic]", '#[should_panic(expected = "a text")]',
            # Two words are two words, though the compiler would refuse each of these.
            "#[de rive(Clone)]", "#[derive(Partial Eq)]", "#[must _use]", "#[non exhaustive]",
        ]
        for line in others:
            got = found(line)
            self.assertEqual(len(got), 1, line)
            self.assertIn("is not on the list of attributes", got[0][1], line)
        # An attribute of the whole file is the one of test files, and no other, whatever it names.
        for line in ["#![must_use]", "#![cfg(test)]", '#![doc = "a text"]', "#![no_std]", "#![feature(x)]"]:
            got = found(line)
            self.assertEqual(len(got), 1, line)
            self.assertIn("an attribute of the whole file", got[0][1], line)
        # A level of a lint, in whichever direction: `warn` lowers what the workspace denies.
        levels = ["#[warn(warnings, clippy::unwrap_used)]", "#![warn(warnings)]", "#[deny(missing_docs)]", "#[forbid(unsafe_code)]", "#[cfg_attr(test, warn(warnings))]", "#[r#warn(warnings)]"]
        for line in levels:
            got = found(line)
            self.assertEqual(len(got), 1, line)
            self.assertIn("of a lint stands here: no source file sets the level of a lint in passing", got[0][1], line)
        # A test file may leave a test out of a build, and nothing more.
        for line in ["#[cfg(unix)]", '#[cfg(target_os = "linux")]', "#[cfg(all(unix, not(windows)))]"]:
            self.assertEqual(found(line, "crates/a/tests/t.rs", ATTRIBUTE), [], line)
            self.assertEqual(len(found(line)), 1, line)
        for line in ["#[should_panic]", '#[should_panic(expected = "a text")]', "#[should_panic ( expected = \"a\" ) ]"]:
            self.assertEqual(found(line, "crates/a/tests/t.rs", ATTRIBUTE), [], line)
            self.assertEqual(found(line, "crates/a/src/b/tests.rs", ATTRIBUTE), [], line)
        for line in ["#[inline]", "#[warn(warnings)]", "#[cfg_attr(unix, ignore)]", "#[ignore]", "#[should panic]"]:
            self.assertEqual(len(found(line, "crates/a/tests/t.rs", ATTRIBUTE)), 1, line)

    # holds: PU-8
    def test_no_use_gives_an_attribute_another_name(self):
        def found(line):
            return said(gate.rule_shipped_code(gate.Tree({"crates/a/src/b.rs": f"//! Code.\n{line}\n"})))

        for line, name in [
            ("use std::prelude::v1::test as default;", "test"),
            ("use core::prelude::v1::{derive as must_use};", "derive"),
            ("use std::prelude::v1::global_allocator as non_exhaustive;", "global_allocator"),
            ("pub(crate) use std::prelude::v1::test;", "test"),
            ("use std::prelude::v1::r#test as check;", "test"),
        ]:
            self.assertIn(f"crates/a/src/b.rs:2: a `use` names `{name}`", found(line), line)
        for line in ["use crate::test_util::helper;", "use std::fmt;", "fn test() {}", "let derive = 1;", "struct S { test: u8 }"]:
            self.assertEqual(found(line), "", line)

    # holds: SEC-4
    def test_the_shared_package_data_says_what_the_gates_rest_on(self):
        def found(package, crate="version.workspace = true\nedition.workspace = true\npublish.workspace = true\n"):
            return said(gate.rule_manifests(gate.Tree({
                "Cargo.toml": f'[workspace]\nresolver = "3"\nmembers = ["crates/a"]\n[workspace.package]\nversion = "0.1.0"\n{package}',
                "crates/a/Cargo.toml": f'[package]\nname = "a"\ndescription = "A."\n{crate}[lints]\nworkspace = true\n',
            })))

        self.assertEqual(found('edition = "2024"\npublish = false\n'), "")
        for package, key in [
            ('edition = "2018"\npublish = false\n', "edition"),
            ('edition = "2021"\npublish = false\n', "edition"),
            ("edition = 2024\npublish = false\n", "edition"),
            ('edition = "2024"\npublish = true\n', "publish"),
            ('edition = "2024"\npublish = 0\n', "publish"),
            ('edition = "2024"\npublish = ["a"]\n', "publish"),
        ]:
            self.assertIn(f"Cargo.toml: `workspace.package.{key}` is not", found(package), package)
        # A key that the workspace does not hold is a key that no crate takes from it: Cargo then reads its own default.
        crate = "version.workspace = true\n"
        self.assertIn('Cargo.toml: `workspace.package.edition` is not `"2024"`', found("publish = false\n", crate + "publish.workspace = true\n"))
        self.assertIn("Cargo.toml: `workspace.package.publish` is not `false`", found('edition = "2024"\n', crate + "edition.workspace = true\n"))
        # In TOML 1 is not true, whatever Python makes of the two.
        one = found('edition = "2024"\npublish = false\n', "version.workspace = 1\nedition.workspace = true\npublish.workspace = true\n")
        self.assertIn("crates/a/Cargo.toml: `package.version` is not inherited from the workspace", one)
        # The workspace names a version of three numbers: a tag and the first page of the book name it.
        def versioned(line):
            return said(gate.rule_manifests(gate.Tree({"Cargo.toml": f'[workspace]\nresolver = "3"\nmembers = []\n[workspace.package]\n{line}edition = "2024"\npublish = false\n'})))

        self.assertEqual(versioned('version = "0.1.0"\n'), "")
        for line in ["", 'version = "0.1"\n', 'version = "v0.1.0"\n', 'version = "0.1.0-rc.1"\n', "version = 1\n", 'version = ["0.1.0"]\n', 'version = "0.1.0\\n"\n']:
            self.assertIn("Cargo.toml: `workspace.package.version` is not three numbers with dots between them", versioned(line), line)
        self.assertEqual(gate.rule_manifests(gate.Tree({})), [])
        self.assertFalse(gate.inherited({"workspace": 1}))
        self.assertFalse(gate.inherited({"workspace": True, "optional": True}))
        self.assertTrue(gate.inherited({"workspace": True}))

    # holds: SEC-8
    def test_the_tree_names_a_file_that_git_is_told_not_to_look_at(self):
        for option in ("--skip-worktree", "--assume-unchanged"):
            with tempfile.TemporaryDirectory(dir=scratch()) as folder:
                root = Path(folder)
                gate.git(root, "-c", "init.defaultBranch=main", "init", "-q")
                (root / "plain.txt").write_text("one\n", encoding="utf-8")
                (root / "hidden.yml").write_text("as it is pushed\n", encoding="utf-8")
                gate.git(root, "add", "-A")
                gate.git(root, "update-index", option, "hidden.yml")
                (root / "hidden.yml").write_text("as nobody pushes it\n", encoding="utf-8")
                changed = gate.Tree.of(root)
                (root / "hidden.yml").unlink()
                gone = gate.Tree.of(root)
            for tree in (changed, gone):
                self.assertEqual(tree.files, {"plain.txt": b"one\n"}, option)
                self.assertEqual(list(tree.odd), ["hidden.yml"], option)
                self.assertIn("Git is told not to look at this file", tree.odd["hidden.yml"], option)
                self.assertIn("hidden.yml: Git is told not to look at this file", said(gate.rule_plain_text(tree)), option)

    # holds: SEC-8
    def test_a_file_in_a_merge_conflict_is_said_to_be_that(self):
        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            root = Path(folder)
            gate.git(root, "-c", "init.defaultBranch=main", "init", "-q")
            (root / "plain.txt").write_text("one\n", encoding="utf-8")
            gate.git(root, "add", "-A")
            # The three sides of a conflict, as a merge leaves them in the index.
            sides = b""
            for stage, text in enumerate((b"base\n", b"ours\n", b"theirs\n"), 1):
                blob = subprocess.run(["git", "-C", folder, "hash-object", "-w", "--stdin"], check=True, input=text, stdout=subprocess.PIPE).stdout.strip()
                sides += b"100644 " + blob + b" " + str(stage).encode("ascii") + b"\tboth.txt\n"
            subprocess.run(["git", "-C", folder, "update-index", "--index-info"], check=True, input=sides)
            (root / "both.txt").write_text("<<<<<<< ours\n", encoding="utf-8")
            tree = gate.Tree.of(root)
        self.assertEqual(tree.files, {"plain.txt": b"one\n"})
        self.assertEqual(tree.odd, {"both.txt": "it is in a merge conflict: a gate reads a tree whose merge is finished"})
        self.assertNotIn("Git is told not to look", said(gate.rule_plain_text(tree)))

    # holds: PU-8
    def test_a_tag_names_the_version_of_its_commit(self):
        versions = {"0.1.0": "0.1.0", "0.2.0": "0.1.0", "0.3.0": None}
        found = gate.rule_tags(versions, versions.get)
        self.assertEqual([where for where, _ in found], ["the tag `0.2.0`", "the tag `0.3.0`"])
        self.assertIn("on a commit whose workspace has the version `0.1.0`: a tag names the version of its commit", found[0][1])
        self.assertIn("on nothing whose `Cargo.toml` names a version", found[1][1])
        # A tag that is no bare version is said to be that, and nothing more.
        self.assertEqual(len(gate.rule_tags(["v0.1.0"], versions.get)), 1)
        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            root = Path(folder)
            gate.git(root, "-c", "init.defaultBranch=main", "init", "-q")
            (root / "Cargo.toml").write_text('[workspace]\n[workspace.package]\nversion = "0.1.0"\n', encoding="utf-8")
            gate.git(root, "add", "-A")

            def git(*arguments, text=None):
                # Git's own parts, so that no setting of whoever runs the test, such as one that signs a commit, has a say.
                names = {f"GIT_{who}_{what}": value for who in ("AUTHOR", "COMMITTER") for what, value in (("NAME", "nobody"), ("EMAIL", "nobody"))}
                done = subprocess.run(["git", "-C", folder, *arguments], check=True, input=text, stdout=subprocess.PIPE, env={**os.environ, **names})
                return done.stdout.decode("ascii").strip()

            commit = git("commit-tree", git("write-tree"), "-m", "a commit")
            git("update-ref", "refs/tags/0.1.0", commit)
            git("update-ref", "refs/tags/0.2.0", commit)
            git("update-ref", "refs/tags/0.3.0", git("hash-object", "-w", "--stdin", text=b"no commit\n"))
            self.assertEqual([gate.version_at(root, tag) for tag in ("0.1.0", "0.2.0", "0.3.0", "0.4.0")], ["0.1.0", "0.1.0", None, None])
            self.assertEqual(sorted(gate.tags_of(root)), ["0.1.0", "0.2.0", "0.3.0"])

    # holds: UX-5
    def test_the_first_page_of_the_book_names_the_version_of_the_workspace(self):
        def found(page, version="0.1.0"):
            files = {"Cargo.toml": f'[workspace]\n[workspace.package]\nversion = "{version}"\n'}
            if page is not None:
                files[gate.FIRST_PAGE] = page
            return said(gate.rule_first_page(gate.Tree(files)))

        self.assertEqual(found("# regn\n\nThese pages belong to regn 0.1.0.\n"), "")
        self.assertEqual(found("These pages belong to **regn 0.1.0**, and regn 0.1.0 does nothing.\n"), "")
        self.assertIn("the page does not name `regn 0.1.0`", found("# regn\n\nA page.\n"))
        self.assertIn("the page does not name `regn 0.2.0`", found("These pages belong to regn 0.1.0.\n", "0.2.0"))
        self.assertIn("the page names `regn 0.1.0`, and the version of the workspace is `0.2.0`", found("These pages belong to regn 0.1.0.\n", "0.2.0"))
        self.assertIn("the page names `regn 0.3.0`", found("regn 0.1.0 now, regn 0.3.0 later.\n"))
        # A longer number is another number.
        self.assertIn("the page does not name `regn 0.1.0`", found("regn 0.1.01\n"))
        # The page names it where a reader sees it: not in a comment, and not in code.
        for hidden in ["<!-- regn 0.1.0 -->\n", "```text\nregn 0.1.0\n```\n", "The command prints `regn 0.1.0`.\n"]:
            self.assertIn("the page does not name `regn 0.1.0`", found(f"# regn\n\n{hidden}"), hidden)
            self.assertEqual(found(f"# regn\n\n{hidden}\nThese pages belong to regn 0.1.0.\n"), "", hidden)
        self.assertEqual(found("# regn\n\n```text\nregn 0.3.0\n```\n\nThese pages belong to regn 0.1.0.\n"), "")
        self.assertIn("the first page of the book is missing", found(None))
        self.assertEqual(gate.rule_first_page(gate.Tree({gate.FIRST_PAGE: "A page.\n"})), [])
        self.assertEqual(gate.rule_first_page(gate.Tree.of(gate.REPOSITORY)), [])
        self.assertIn(gate.rule_first_page, gate.RULES)


def workflow(top="permissions:\n  contents: read\n", job="", steps="      - run: echo done\n", on="on:\n  push:\n"):
    """A small workflow with one job."""
    return f"name: A\n{on}{top}jobs:\n  build:\n    runs-on: ubuntu-24.04\n{job}    steps:\n{steps}"


COMMIT = "0123456789abcdef" * 2 + "01234567"


class Workflows(unittest.TestCase):
    """What a workflow may do, and how certainly that is read."""

    ALLOWED = {
        "a.yml": {"on": {"push"}, "actions": {"a/b"}, "jobs": {"build": {"contents": "read", "pages": "write"}}},
        "b.yml": {"on": {"push", "pull_request"}, "actions": set(), "jobs": {"*": {"contents": "read"}}},
    }

    def found(self, name, text):
        return said(gate.rule_workflows(gate.Tree({f".github/workflows/{name}": text}), self.ALLOWED, commits={"a/b": COMMIT}))

    def refused(self, text):
        return said(gate.read_workflow(text).refused)

    # holds: SEC-8
    def test_the_plain_forms_are_read(self):
        text = (
            "name: A\n\non:\n  push:\n    branches:\n      - main\n    paths:\n      - \"docs/**\"\n  workflow_dispatch:\n\n"
            "# No permission by default.\npermissions: {}   # none\n\nenv:\n  VERSION: \"1.2.3\"\n\njobs:\n"
            "  build:\n    name: Build (${{ matrix.system }})\n    permissions:\n      contents: read   # to check out\n      pages: read\n"
            "    steps:\n      - uses: a/b@" + "a" * 40 + " # v1.2.3\n        with:\n          path: ${{ runner.temp }}/site\n"
            "      - name: Build\n        run: |\n          echo \"permissions: write-all\"\n          { echo a; } && ls *a\n"
            "          if [ -n \"$A\" ]; then exit 1; fi\n          # ${{ matrix.python }} runs it\n"
            "  deploy:\n    needs: build\n    if: github.ref == 'refs/heads/main'\n    permissions:\n      pages: write\n      id-token: write\n"
            "    steps:\n      - uses: \"a/c@" + "b" * 40 + "\"\n"
            "  check:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: ${{ matrix.python }} -B a.py\n"
        )
        read = gate.read_workflow(text)
        self.assertEqual(read.refused, [])
        self.assertEqual(read.top, {})
        self.assertEqual(read.events, {"push", "workflow_dispatch"})
        self.assertEqual(read.jobs, {"build": {"contents": "read", "pages": "read"}, "deploy": {"pages": "write", "id-token": "write"}, "check": None})
        self.assertEqual([named for _, named in read.uses], ["a/b@" + "a" * 40, "a/c@" + "b" * 40])
        self.assertEqual(
            [(expression, script) for _, expression, script in read.expressions],
            [("matrix.system", False), ("runner.temp", False), ("matrix.python", True), ("github.ref == 'refs/heads/main'", False), ("matrix.python", True)],
        )
        # A list may stand at the depth of its key, and the next key of that depth ends it.
        self.assertEqual(self.refused("on:\n  push:\npermissions: {}\njobs:\n  build:\n    steps:\n    - run: echo done\n    - name: A\n      run: echo done\n    name: A\n"), "")

    # holds: SEC-8
    def test_a_line_ends_with_a_line_feed_alone(self):
        # No checkout adds a carriage return: `.gitattributes` switches that off for every file.
        self.assertIn("the line holds U+000D", self.refused(workflow().replace("\n", "\r\n")))
        self.assertIn("the line holds U+000D", self.refused(workflow().replace("\n", "\n\r")))
        self.assertEqual((gate.REPOSITORY / ".gitattributes").read_text(encoding="utf-8").splitlines()[-1], "* -text")

    # holds: SEC-8
    def test_a_text_is_read_as_it_stands(self):
        plain = [
            "      - run: echo \"a\\nb\"\n",
            "      - run: |\n          printf 'a\\n' \"$A\"\n",
            "      - name: 'a \\ b'\n        run: echo done\n",
            "      - name: \"a b\" # a note\n        run: echo done\n",
            "      - run: >-\n          echo done\n",
            "      -\n        run: echo done\n",
        ]
        for step in plain:
            self.assertEqual(self.refused(workflow(steps=step)), "", step)

    # holds: SEC-8
    def test_a_workflow_without_permissions_at_its_top_has_none(self):
        read = gate.read_workflow(workflow(top=""))
        self.assertEqual((read.top, read.jobs, read.events, read.refused), (None, {"build": None}, {"push"}, []))
        self.assertIsNone(gate.read_workflow(workflow(on="")).events)

    # holds: SEC-8
    def test_what_cannot_be_read_with_certainty_is_refused(self):
        brackets = "a list or a mapping is written in brackets or braces"
        forms = {
            "permissions: read-all\n": "only as a block",
            "permissions: write-all\n": "only as a block",
            "permissions:\n": "only as a block",
            "permissions:\n  contents: admin\n": "only as a block",
            "permissions:\n  contents: read\n    pages: read\n": "only as a block",
            "permissions:\n  contents: read\n  contents: write\n": "only as a block",
            "permissions: { contents: read }\n": brackets,
            "permissions: &all\n  contents: read\n": "an anchor",
            "permissions:\n  contents: read\npermissions:\n  contents: read\n": "stands twice at the top",
            '"permissions":\n  contents: write\n': "a key stands in quotes",
            "? permissions\n: write-all\n": "a key is written in its long form",
            "permissions:\n\tcontents: read\n": "the line holds U+0009",
            "permissions:\n  contents: read\n---\n": "more than one document",
            'permissions:\n  contents: read\nenv:\n  A: "one\n    two"\n': "a text in quotes does not end on its line",
            "permissions:\n  contents: read\nenv:\n  permissions: write-all\n": "stands where the gate does not read it",
            "permissions:\n  contents: read\nenv:\n  <<: *all\n": "an anchor",
            "permissions:\n  contents: read\nenv:\n  A: !!str b\n": "a tag",
            "permissions:\n  contents: read\nenv:\n  A: [ \"one\n  x: |\n  two\" ]\n": brackets,
            "permissions:\n  contents: read\nenv:\n  A: ${{ matrix.a\n": "an expression does not end on its line",
            # An escape spells the beginning of an expression, which the host then reads.
            'permissions:\n  contents: read\nenv:\n  A: "\\x24{{ matrix.a }}"\n': "a text in double quotes holds an escape",
            "permissions:\n  contents: read\nenv:\n  A: one\n    two\n": "a text stands on a line of its own",
            "permissions:\n  contents: read\nenv:\n  A:\n    one\n": "a text stands on a line of its own",
            "permissions:\n  contents: read\nenv:\n  A:\n    |\n    one\n": "a text stands on a line of its own",
            "permissions:\n  contents: read\nenv:\n  A: |2\n      one\n": "a block of text states its own indentation",
            "permissions:\n  contents: read\nenv:\n  A:\u00a0one\n": "the line holds U+00A0",
            "permissions:\n  contents: read\nenv:\n\u3000\u3000A: one\n": "the line holds U+3000",
            "\ufeffpermissions:\n  contents: read\n": "the line holds U+FEFF",
            "permissions: {}\n  contents: write\n": "only as a block",
            "Permissions:\n  contents: read\n": "the key `Permissions` is `permissions` in another case",
            # An anchor and a tag, whatever their names, and wherever they stand.
            "permissions:\n  contents: read\nenv:\n  A: &-a b\n": "an anchor",
            "permissions:\n  contents: read\nenv:\n  A: *-a\n": "an anchor",
            "permissions:\n  contents: read\nenv:\n  &-a A: b\n": "an anchor",
            "permissions:\n  contents: read\nenv:\n  <<: *-a\n": "an anchor",
            "permissions:\n  contents: read\nenv:\n  !x A: b\n": "a tag",
            "permissions:\n  contents: read\nenv:\n  [a]: b\n": brackets,
            # A text in a form that the gate does not read.
            "permissions:\n  contents: read\nenv:\n  A : b\n": "a text holds a colon that a space follows",
            "permissions:\n  contents: read\nenv:\n  A: b: c\n": "a text holds a colon that a space follows",
            "permissions:\n  contents: read\nenv:\n  A: b:\n": "a text holds a colon that a space follows, or ends in one",
            "permissions:\n  contents: read\nenv:\n  A: 'it''s'\n": "a text in single quotes holds a doubled quote",
            "permissions:\n  contents: read\nenv:\n  A: \"b\" c\n": "something follows a text in quotes",
            "permissions:\n  contents: read\nenv:\n  A: 'b' c\n": "something follows a text in quotes",
            "permissions:\n  contents: read\nenv:\n  A: 'b\n": "a text in quotes does not end on its line",
            "permissions:\n  contents: read\nenv:\n  A: ~\n": "a text is in no form that the gate reads",
            "permissions:\n  contents: read\nenv:\n  A: -1\n": "a text is in no form that the gate reads",
            "permissions:\n  contents: read\nenv:\n  A: |-+\n": "a text is in no form that the gate reads",
            "permissions:\n  contents: read\nenv:\n  A: | b\n": "a text is in no form that the gate reads",
            "permissions:\n  contents: read\nenv:\n  A: @b\n": "a text is in no form that the gate reads",
            "permissions:\n  contents: read\nenv:\n  A: {}\n": brackets,
            # The lines form one tree.
            "permissions:\n  contents: read\nenv:\n    A: b\n  C: d\n": "the depth of the line fits no line above it",
            "permissions:\n  contents: read\nenv:\n  A: b\n    C: d\n": "a line stands deeper than the text above it",
            "permissions:\n  contents: read\nenv:\n  A: b\n    - c\n": "a line stands deeper than the text above it",
            "permissions:\n  contents: read\nenv:\n  A: b\n  - c\n": "the depth of the line fits no line above it",
            "permissions:\n  contents: read\nenv:\n  - a\n  B: c\n": "the depth of the line fits no line above it",
            # A block of text, and what stands to the left of it.
            "permissions:\n  contents: read\nenv:\n  A: |\n      one\n    two\n": "a line of a block of text stands to the left of the block's first line",
            "permissions:\n  contents: read\nenv:\n  A: |\n      one\n# a note\n      B: ${{ github.ref }}\n": "a line stands deeper than the text above it",
        }
        for top, reason in forms.items():
            self.assertIn(reason, self.refused(workflow(top=top)), top)
        jobs = {
            "    permissions: write-all\n": "only as a block",
            "    permissions:\n      contents: read\n    permissions:\n      contents: read\n": "stands twice in a job",
            "    env: { permissions: write-all }\n": brackets,
            "    container:\n      permissions: write-all\n": "stands where the gate does not read it",
            "    env: *shared\n": "an anchor",
            # What another reader of YAML takes for the end of a line, and this one does not.
            "    # a note\r    permissions: write-all\n": "the line holds U+000D",
            "    # a note\u0085    permissions: write-all\n": "the line holds U+0085",
            "    # a note\u2028    permissions: write-all\n": "the line holds U+2028",
        }
        for job, reason in jobs.items():
            self.assertIn(reason, self.refused(workflow(job=job)), job)
        steps = {
            "      - permissions: write-all\n": "stands where the gate does not read it",
            "      - run: echo done\n        with: [ { permissions: write-all } ]\n": brackets,
            "      - !!str uses: a/b@main\n": "a tag",
            "      # a note\r      - uses: a/b@main\n": "the line holds U+000D",
        }
        for step, reason in steps.items():
            self.assertIn(reason, self.refused(workflow(steps=step)), step)
        self.assertIn(brackets, self.refused(workflow().replace("    steps:\n      - run: echo done\n", "    steps: [uses: a/b@main]\n")))
        self.assertIn("a job that the gate cannot read", self.refused("permissions: {}\njobs:\n  build: *other\n"))
        self.assertIn("a job that the gate cannot read", self.refused("permissions: {}\njobs:\n  build:\n    name: a\n  build:\n    name: b\n"))
        self.assertIn(brackets, self.refused("permissions: {}\njobs: { build: { name: a } }\n"))
        for on in ["on: push\n", "on: [push, pull_request]\n", "on:\n", "on:\n  - push\n", "on:\n  push:\n  push:\n", "on:\n  push:\non:\n  pull_request:\n", "on:\n    push:\n  pull_request_target:\n", "on:\n- push\n"]:
            self.assertRegex(self.refused(workflow(on=on)), "only as a block of lines, one for each event|in brackets or braces|stands twice", on)
        self.assertIn("`jobs:` stands twice", self.refused(workflow() + "jobs:\n  other:\n    name: b\n"))
        self.assertIn("the jobs are not written as a block", self.refused("permissions: {}\njobs: build\n"))
        self.assertIn("the indentation of a job cannot be read", self.refused("permissions: {}\njobs:\n  build:\n      name: a\n    permissions: write-all\n"))
        for whole in ["  name: A\n  on:\n    push:\n", "- a\n", " - a\nname: A\n", "name: A\n- \non:\n  push:\n", "- |\nname: A\n"]:
            self.assertIn("the depth of the line fits no line above it", self.refused(whole), whole)
        more_steps = {
            "      - - run: echo done\n": "a list stands in a list",
            "      - Uses: a/b@main\n": "the key `Uses` is `uses` in another case",
            "      - RUN: echo done\n": "the key `RUN` is `run` in another case",
            "      - run: echo done\n        Continue-On-Error: true\n": "the key `Continue-On-Error` is `continue-on-error` in another case",
            "      - run: echo done\n        If: always()\n": "the key `If` is `if` in another case",
            # A condition is one text on the line of its key. With braces, it holds nothing beside them.
            "      - run: echo done\n        if: |\n          always()\n": "a condition stands on the line of its `if:`",
            "      - run: echo done\n        if:\n": "a condition stands on the line of its `if:`",
            "      - run: echo done\n        if: ${{ github.ref }} == 'a'\n": "a condition that holds braces holds nothing beside them",
            "      - run: echo done\n        if: ${{ matrix.a }}${{ matrix.b }}\n": "a condition that holds braces holds nothing beside them",
            "      - run: echo done\n        if: \"${{ matrix.a }} \"\n": "a condition that holds braces holds nothing beside them",
            # A script that goes on in the next line is one text for another reader.
            "      - run: echo done\n          - ${{ github.ref }}\n": "a line stands deeper than the text above it",
            "      - run: echo done\n          env: a\n": "a line stands deeper than the text above it",
        }
        for step, reason in more_steps.items():
            self.assertIn(reason, self.refused(workflow(steps=step)), step)
        # Every key that the gate reads by its name, and in each case that is not the lower one.
        self.assertEqual(gate.NAMED, {"on", "jobs", "permissions", "uses", "run", "shell", "if", "strategy", "matrix", "secrets", "continue-on-error"})
        for name in sorted(gate.NAMED):
            for written in (name.upper(), name.title()):
                step = f"      - run: echo done\n        {written}: a\n"
                self.assertIn(f"the key `{written}` is `{name}` in another case", self.refused(workflow(steps=step)), step)
        in_the_matrix = [
            "    strategy:\n      matrix:\n        a:\n          - ${{ runner.temp }}\n",
            "    strategy: ${{ matrix.a }}\n",
            "    strategy:\n      matrix: ${{ matrix.a }}\n",
            "    strategy:\n      matrix:\n        a: |\n          ${{ runner.temp }}\n",
            "    strategy:\n      matrix:\n        include:\n        - a: ${{ runner.temp }}\n",
        ]
        for job in in_the_matrix:
            self.assertIn("an expression stands in or below `strategy:`", self.refused(workflow(job=job)), job)
        self.assertEqual(self.refused(workflow(job="    strategy:\n      matrix:\n        a:\n          - b\n    name: A (${{ matrix.a }})\n")), "")

    # holds: SEC-8
    def test_a_workflow_is_held_to_the_list(self):
        found = self.found
        self.assertEqual(found("a.yml", workflow()), "")
        self.assertEqual(found("a.yml", workflow(top="permissions: {}\n", job="    permissions:\n      pages: read\n")), "")
        self.assertEqual(found("b.yml", workflow(on="on:\n  push:\n  pull_request:\n")), "")
        self.assertIn("does not name this file", found("c.yml", workflow()))
        self.assertIn("has no `permissions:` at its top", found("a.yml", workflow(top="")))
        self.assertIn("the job `build` has `contents: write`, which the list does not give it", found("a.yml", workflow(job="    permissions:\n      contents: write\n")))
        self.assertIn("the job `build` has `issues: read`, which the list does not give it", found("a.yml", workflow(job="    permissions:\n      issues: read\n")))
        self.assertIn("the top of the file gives `contents: write`, which is more than the job `build` may have", found("a.yml", workflow(top="permissions:\n  contents: write\n", job="    permissions:\n      contents: read\n")))
        self.assertIn("does not name the job `other`", found("a.yml", workflow() + "  other:\n    name: b\n"))
        self.assertIn("the gate finds no job", found("a.yml", "on:\n  push:\npermissions: {}\n"))
        self.assertIn("only as a block", found("a.yml", workflow(top="permissions: read-all\n")))

    # holds: SEC-8
    def test_a_workflow_starts_on_the_events_of_the_list_and_on_no_other(self):
        self.assertIn("a.yml: the workflow starts on pull_request_target, push, and the list names push", self.found("a.yml", workflow(on="on:\n  push:\n  pull_request_target:\n")))
        self.assertIn("b.yml: the workflow starts on push, and the list names pull_request, push", self.found("b.yml", workflow()))
        self.assertIn("a.yml: the workflow starts on workflow_run, and the list names push", self.found("a.yml", workflow(on="on:\n  workflow_run:\n    workflows:\n      - CI\n")))
        self.assertIn("a.yml: the gate finds no `on:` in this workflow", self.found("a.yml", workflow(on="")))

    # holds: SEC-9
    def test_a_workflow_uses_the_actions_of_the_list_and_no_other(self):
        self.assertEqual(self.found("a.yml", workflow(steps=f"      - uses: a/b@{COMMIT} # v1\n")), "")
        self.assertIn("a.yml:10: the action `a/cache` is not on the list of what this workflow may use", self.found("a.yml", workflow(steps=f"      - uses: a/cache@{COMMIT}\n")))
        self.assertIn("the action `a/b` is not on the list", self.found("b.yml", workflow(on="on:\n  push:\n  pull_request:\n", steps=f"      - uses: a/b@{COMMIT}\n")))
        called = workflow().replace("    runs-on: ubuntu-24.04\n", f"    uses: a/b/.github/workflows/c.yml@{COMMIT}\n")
        self.assertIn("the action `a/b/.github/workflows/c.yml` is not on the list", self.found("a.yml", called))
        # The list holds one commit for each action, for the whole repository.
        other = "f" * 40
        self.assertIn("a.yml:10: the action `a/b` is named at another commit than the list of actions holds for it", self.found("a.yml", workflow(steps=f"      - uses: a/b@{other}\n")))
        self.assertIn("the action `a/b` is named at another commit", self.found("a.yml", workflow(steps="      - uses: a/b\n")))
        self.assertEqual(set(gate.ACTIONS), set().union(*(entry["actions"] for entry in gate.WORKFLOWS.values())))
        for commit in gate.ACTIONS.values():
            self.assertRegex(commit, r"^[0-9a-f]{40}$")
        # The list of what an expression may read is the table of RFC 001, section 7.9, and holds no name beyond it.
        self.assertEqual(
            gate.READABLE,
            {
                "anywhere": [r"matrix\.[a-z][a-z0-9_]*"],
                "outside scripts": [r"github\.ref", r"github\.ref_type", r"runner\.temp", r"steps\.[a-z][a-z0-9_-]*\.outputs\.[a-z][a-z0-9_]*"],
            },
        )

    # holds: SEC-8
    def test_an_expression_reads_what_the_list_holds_and_nothing_else(self):
        def found(step):
            return self.found("a.yml", workflow(steps=step))

        for step in [
            "      - run: ${{ matrix.python }} -B a.py\n",
            "      - run: |\n          ${{ matrix.python }} -B a.py\n",
            "      - name: A (${{ matrix.system }})\n        run: echo done\n",
            "      - run: echo done\n        env:\n          A: ${{ steps.pages.outputs.base_path }}/docs/\n",
            "      - run: echo done\n        if: github.ref == 'refs/heads/main'\n",
            "      - run: echo done\n        if: github.ref == 'a' # a note\n",
            "      - run: echo done\n        if: github.ref_type == 'tag'\n",
            "      - run: echo done\n        if: \"github.ref == 'refs/heads/main'\"\n",
            "      - run: echo done\n        if: 'matrix.a != matrix.b'\n",
            "      - run: echo done\n        if: ${{ github.ref != 'refs/heads/main' && matrix.a == 'it''s' }}\n",
            "      - run: echo done\n        with:\n          path: ${{ runner.temp }}/site\n",
            "      - run: echo 'the word secrets alone, and github.com'\n",
            "      - run: echo done\n        shell: ${{ matrix.shell }} {0}\n",
        ]:
            self.assertEqual(found(step), "", step)
        more = {
            "      - run: echo ${{ github.ref }}\n": "an expression reads `github.ref` in a script, which the list",
            "      - run: |\n          # ${{ runner.temp }}\n": "an expression reads `runner.temp` in a script, which the list",
            # The host runs the text of `shell:` with the script. What stands below a script key without a text is read as one.
            "      - run: echo done\n        shell: bash ${{ steps.a.outputs.b }}\n": "an expression reads `steps.a.outputs.b` in a script, which the list",
            "      - run:\n          - echo ${{ github.ref }}\n": "an expression reads `github.ref` in a script, which the list",
            "      - run:\n          a: |\n            echo ${{ github.ref }}\n": "an expression reads `github.ref` in a script, which the list",
            "      - run: echo done\n        env:\n          A: ${{ github.event.pull_request.title }}\n": "an expression reads `github.event.pull_request.title`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ github.head_ref }}\n": "an expression reads `github.head_ref`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ env.B }}\n": "an expression reads `env.B`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ vars.B }}\n": "an expression reads `vars.B`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ GITHUB.REF }}\n": "an expression reads `GITHUB.REF`, which the list",
            "      - run: echo done\n        if: always()\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        env:\n          A: ${{ toJSON(matrix) }}\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        env:\n          A: ${{ matrix.a[0] }}\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        env:\n          A: ${{ true }}\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        if: matrix.a == true\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        if: matrix.a != NULL\n": "holds more than names, texts in quotes and comparisons",
        }
        for step, reason in more.items():
            self.assertIn(reason, found(step), step)

    # holds: SEC-8
    def test_no_workflow_uses_a_secret(self):
        dot, token = "secrets" + ".A", "github" + ".token"
        uses = [
            "${{ " + dot + " }}",
            "${{ secrets" + "['A'] }}",
            "${{ toJSON(" + "secrets) }}",
            "${{ SECRETS" + ".A }}",
            "${{ " + token + " }}",
            "${{ github" + "['token'] }}",
            "${{ GitHub" + ".Token }}",
            "${{ github" + " . token }}",
        ]
        for use in uses:
            tree = gate.Tree({".github/workflows/ci.yml": workflow(on="on:\n  push:\n  pull_request:\n", steps=f"      - run: echo {use}\n")})
            self.assertIn("a secret is used, or the token of the run", said(gate.rule_workflows(tree)), use)
        inherited = workflow(job="    secrets: inherit\n")
        self.assertIn("a.yml:9: a secret is used, or the token of the run", self.found("a.yml", inherited))
        self.assertIn("a secret is used, or the token of the run", self.found("a.yml", workflow(steps="      - run: echo done\n        if: " + dot + " != ''\n")))
        self.assertIn("holds more than names", self.found("a.yml", workflow(steps="      - run: echo done\n        env:\n          A: ${{ toJSON(" + "github) }}\n")))
        self.assertEqual(gate.rule_workflows(gate.Tree({".github/workflows/ci.yml": workflow(on="on:\n  push:\n  pull_request:\n")})), [])

    # holds: SEC-9
    def test_a_step_that_fails_fails_the_run(self):
        self.assertIn("a.yml:11: `continue-on-error`: a step or a job that fails must fail the run", self.found("a.yml", workflow(steps="      - run: echo done\n        continue-on-error: true\n")))
        self.assertIn("a.yml:9: `continue-on-error`", self.found("a.yml", workflow(job="    continue-on-error: true\n")))

    # holds: SEC-9
    def test_every_action_is_named_by_a_commit(self):
        def found(use):
            return gate.rule_actions_pinned(gate.Tree({".github/workflows/ci.yml": workflow(steps=f"      - {use}\n")}))

        for use in [f"uses: a/b@{COMMIT}", f"uses: a/b@{COMMIT} # v1.2.3", f'uses: "a/b/c@{COMMIT}"', "run: echo uses", "run: |\n          uses: a/b@main"]:
            self.assertEqual(found(use), [], use)
        for use in ["uses: a/b@v1", "uses: a/b@main", "uses: a/b", f"uses: a/b@{COMMIT[:39]}", f"uses: a/b@{COMMIT.upper()}", "uses: ./local", "uses: docker://a:1", "name: A\n        uses: a/b@v1"]:
            self.assertEqual(len(found(use)), 1, use)
        job = gate.rule_actions_pinned(gate.Tree({".github/workflows/ci.yml": "jobs:\n  a:\n    uses: a/b/.github/workflows/c.yml@v1\n"}))
        self.assertEqual(len(job), 1)

    # holds: SEC-8
    def test_the_workflows_of_the_repository_do_what_the_list_says(self):
        tree = gate.Tree.of(gate.REPOSITORY)
        self.assertEqual(sorted(name for _, name, _ in gate.workflows(tree)), sorted(gate.WORKFLOWS))
        self.assertEqual(gate.rule_workflows(tree), [])
        self.assertEqual(gate.rule_actions_pinned(tree), [])

    # holds: SEC-8
    def test_the_site_is_published_from_a_release_tag_and_from_nothing_else(self):
        # RFC 001, section 7.9: from 0.1.0 the site is published from a tag, and a push to a
        # branch publishes nothing.
        path = ".github/workflows/docs.yml"
        text = (gate.REPOSITORY / path).read_text(encoding="utf-8")
        tree = gate.Tree({path: text})
        self.assertEqual(gate.rule_workflows(tree), [])
        self.assertEqual(gate.rule_actions_pinned(tree), [])
        self.assertEqual(gate.read_workflow(text).events, {"push", "workflow_dispatch"})
        # PyYAML is no part of the project, so the file is read as its lines.
        lines = [line.strip() for line in text.split("\n") if line.strip() and not line.strip().startswith("#")]
        on = lines[lines.index("on:") + 1 : lines.index("permissions: {}")]
        self.assertEqual(on, ["push:", "tags:", '- "[0-9]*.[0-9]*.[0-9]*"', "workflow_dispatch:"])
        self.assertNotIn("branches:", lines)
        self.assertNotIn("paths:", lines)
        # The one job that may publish does so on a tag, and the job that builds checks the rules first.
        conditions = [line for line in lines if line.startswith("if:")]
        self.assertEqual(conditions, ["if: github.ref_type == 'tag'"])
        self.assertLess(lines.index("deploy:"), lines.index(conditions[0]))
        self.assertLess(lines.index("run: python3 -B tools/gate.py repo"), lines.index("- name: Build the book"))

    # holds: PU-8
    def test_a_tag_is_a_bare_version(self):
        self.assertEqual(gate.rule_tags(["0.1.0", "10.20.30"]), [])
        tags = ["v0.1.0", "0.1", "0.1.0-rc1", "0.1.0+1", "latest", "1.2.3 ", "\u0661.\u0662.\u0663"]
        self.assertEqual([where for where, _ in gate.rule_tags(tags)], [f"the tag `{tag}`" for tag in sorted(tags)])

    # holds: SEC-8
    def test_a_list_holds_no_list_in_either_form(self):
        def refused(steps):
            return "\n".join(why for _, why in gate.read_workflow(workflow(steps=steps)).refused)

        self.assertIn("a list stands in a list", refused("      - run: echo\n        with:\n          x:\n            - - one\n"))
        self.assertIn("a list stands in a list", refused("      - run: echo\n        with:\n          x:\n            -\n              - one\n"))
        self.assertIn("a list stands in a list", refused("      -\n        - run: echo\n"))
        # A dash that holds no text, or a comment alone, begins an entry whose keys stand below it.
        for steps in ["      -\n        name: A\n        run: echo\n", "      - # a comment\n        name: A\n        run: echo\n", "      -\n        name: A\n      - run: echo\n", "      -\n        with:\n        - one\n"]:
            self.assertEqual(refused(steps), "", steps)
        # A dash beside a dash that holds nothing is the next entry of the same list.
        self.assertNotIn("a list stands in a list", refused("      -\n      - run: echo\n"))
        hidden = gate.Tree({".github/workflows/ci.yml": workflow(steps="      - # a comment\n        uses: a/b@main\n")})
        self.assertEqual(len(gate.rule_actions_pinned(hidden)), 1)

    # holds: SEC-8
    def test_a_line_fits_below_its_opener_only_where_it_stands_deeper(self):
        # Below a key without a text the first line sets the depth of the block. A line that then stands
        # to the left of it, and still to the right of the key, belongs to no block.
        refused = gate.read_workflow(workflow(steps="      - run: echo\n        with:\n                    a:\n                  b: c\n")).refused
        self.assertEqual(len(refused), 1)
        self.assertIn("the depth of the line fits no line above it", refused[0][1])
        self.assertEqual(gate.read_workflow(workflow(steps="      - run: echo\n        with:\n                    a:\n                    b: c\n")).refused, [])

    # holds: UX-5
    def test_a_refusal_names_the_key_and_the_way_out(self):
        def refused(steps):
            return "\n".join(why for _, why in gate.read_workflow(workflow(steps=steps)).refused)

        # The word in a name is a word. The key, at a place where the gate does not read it, is refused.
        self.assertEqual(refused("      - name: Fix the permissions of a folder\n        run: echo\n"), "")
        self.assertEqual(refused("      - name: A\n        run: chmod -R a+r . # permissions: none\n"), "")
        for steps in ["      - run: echo\n        permissions:\n          contents: write\n", "      - permissions:\n          contents: write\n", "      - run: echo\n        permissions :\n"]:
            self.assertIn("the key `permissions` stands where the gate does not read it", refused(steps), steps)
        self.assertIn("Write the text in quotes", refused("      - name: Build: the site\n        run: echo\n"))
        self.assertIn("in a block that `|` begins", refused("      - run: [ -f x ] && echo\n"))


def site(**texts):
    """A site from the texts of its pages, with a style sheet in the book."""
    pages = {address: gate.Page(text) for address, text in texts.items()}
    return pages, {*pages, "/docs/css/book.css"}


ROOT = '<meta http-equiv="refresh" content="0; url=docs/"><a href="docs/">the book</a>'


class Site(unittest.TestCase):
    """The built pages, read as a browser reads them."""

    def found(self, **texts):
        return said(gate.check_site(*site(**texts))[0])

    # holds: PU-8
    def test_a_site_whose_references_all_lead_somewhere(self):
        texts = {
            "/index.html": ROOT,
            "/docs/index.html": '<link href="css/book.css"><a href="a/b.html#here">b</a><a href="https://example.invalid/">out</a><a href="mailto:x">m</a>',
            "/docs/a/b.html": '<h2 id="here">Here</h2><a href="../index.html">up</a><a href="#here">here</a><a href="./">folder</a><a href="..">book</a>',
            "/docs/a/index.html": "<p>a</p>",
        }
        findings, read = gate.check_site(*site(**texts))
        self.assertEqual(findings, [])
        self.assertEqual(read, 8)

    # holds: PU-8
    def test_what_leads_nowhere_is_found(self):
        found = self.found(**{
            "/index.html": ROOT,
            "/docs/index.html": '<a href="no.html">a</a><a href="a.html#no">b</a><img src="no.png"><a href="../LICENSE">c</a><a href="/docs/a.html">d</a>',
            "/docs/a.html": "<p>a</p>",
        })
        self.assertIn("/docs/index.html: `no.html` leads nowhere", found)
        self.assertIn("/docs/index.html: `a.html#no` names a place that the page does not hold", found)
        self.assertIn("/docs/index.html: `no.png` leads nowhere", found)
        self.assertIn("/docs/index.html: `../LICENSE` leads out of the book", found)
        self.assertIn("/docs/index.html: `/docs/a.html` starts at the root of the host", found)

    # holds: PU-8
    def test_a_page_is_read_as_a_browser_reads_it(self):
        # Of two attributes of one name a browser takes the first. A set of pictures names several files.
        page = gate.Page('<a href="a.html" href="no.html">a</a><img src="b.png" srcset="c.png 1x, d.png 2x,e.png" src="no.png"><p id="one" id="two">')
        self.assertEqual(page.references, ["a.html", "b.png", "c.png", "d.png", "e.png"])
        self.assertEqual(page.ids, {"one"})
        found = self.found(**{"/index.html": ROOT, "/docs/index.html": '<a href="no.html" href="a.html">a</a><img srcset="a.png 1x, no.png 2x">', "/docs/a.html": "<p>a</p>", "/docs/a.png": ""})
        self.assertEqual(found, "/docs/index.html: `no.html` leads nowhere\n/docs/index.html: `no.png` leads nowhere")

    # holds: PU-8
    def test_the_pages_that_mdbook_makes_are_read_for_files_only(self):
        texts = {
            "/index.html": ROOT,
            "/docs/index.html": "<p>a</p>",
            "/docs/print.html": '<a href="index.html#no">a</a><a href="no.html">b</a>',
            "/docs/404.html": '<base href="/docs/"><link href="css/book.css"><a href="index.html#no">a</a>',
            "/404.html": '<base href="/docs/"><link href="css/book.css"><a href="index.html">a</a>',
        }
        self.assertEqual(self.found(**texts), "/docs/print.html: `no.html` leads nowhere")

    # holds: PU-8
    def test_the_page_at_the_root_leads_into_the_book(self):
        book = {"/docs/index.html": "<p>a</p>"}
        self.assertEqual(self.found(**{"/index.html": ROOT}, **book), "")
        self.assertEqual(self.found(**{"/index.html": '<meta http-equiv="refresh" content="0; url=docs/">'}, **book), "")
        self.assertIn("does not lead into the book", self.found(**{"/index.html": "<p>nothing</p>"}, **book))
        self.assertIn("does not lead into the book", self.found(**{"/index.html": '<a href="book/">a</a>'}, **book))
        self.assertIn("the site has no page at its root", self.found(**book))

    # holds: PU-8
    def test_every_markdown_file_of_the_book_is_a_page(self):
        tree = gate.Tree({"docs/src/SUMMARY.md": "", "docs/src/a.md": "", "docs/src/b/README.md": "", "docs/src/c/d.md": "", "README.md": ""})
        files = {"/docs/a.html", "/docs/b/index.html"}
        self.assertEqual([where for where, _ in gate.check_pages(tree, files)], ["docs/src/c/d.md"])


class Markdown(unittest.TestCase):
    """The links of the Markdown files outside the book."""

    # holds: PU-8
    def test_the_links_that_are_read(self):
        text = (
            "[a](one.md) and ![b](two.png) and [`c`](three.md#place \"title\") and [d](<four.md>)\n"
            "[e]: five.md\n[^1]: a note, not a link\n`[f](six.md)`\n```text\n[g](seven.md)\n```\n"
            "- [ ] a box, and [h][e]\n"
        )
        self.assertEqual([target for _, target in gate.links_of(text)], ["one.md", "two.png", "three.md#place", "four.md", "five.md"])

    # holds: PU-8
    def test_a_block_of_code_ends_where_its_own_fence_ends(self):
        text = (
            "[a](one.md)\n\n````markdown\n```text\n[b](two.md)\n```\n[c](three.md)\n````\n[d](four.md)\n\n"
            "~~~ `words`\n```\n[e](five.md)\n~~~\n[f](six.md)\n\n"
            "```text\n[g](seven.md)\n``` not the end\n    ```\n\n[h](eight.md)\n```\n[i](nine.md)\n"
            "- a list\n\n  ```text\n  [j](ten.md)\n\n    [k](eleven.md)\n   ```\n  [l](twelve.md)\n"
        )
        self.assertEqual(gate.read_markdown(text)[1], [])
        self.assertEqual([target for _, target in gate.links_of(text)], ["one.md", "four.md", "six.md", "nine.md", "twelve.md"])
        self.assertEqual([number for number, _ in gate.outside_code("a\n\n```\nb\n```\nc\n")], [1, 2, 6, 7])
        # A text may begin with a block, and a run of backticks with a backtick in its words is no fence.
        self.assertEqual([target for _, target in gate.links_of("```\n[a](one.md)\n```\n[b](two.md)\n")], ["two.md"])
        self.assertEqual([target for _, target in gate.links_of("```` ``` ```` fences a block, see [a](one.md)\n")], ["one.md"])
        self.assertEqual(gate.read_markdown("```` ``` ```` fences a block\n")[1], [])

    # holds: PU-8
    def test_a_span_of_code_and_a_comment_are_passed_over(self):
        text = (
            "`[a](one.md)` and ``[b](two.md) ` [c](three.md)`` and [d](four.md) and `` ` `` and [`e`](five.md)\n\n"
            "<!-- [f](six.md) -->\n[g](seven.md)\n\n"
            "<!--\n[h](eight.md)\n\n[i](nine.md)\n--> [j](ten.md)\n[k](eleven.md)\n"
            "Text <!-- inline --> with [l](twelve.md).\n\n<details>\n[m](thirteen.md)\n</details>\n\n"
            "| `a \\| b` | [n](fourteen.md) |\n"
        )
        self.assertEqual(gate.read_markdown(text)[1], [])
        self.assertEqual([target for _, target in gate.links_of(text)], ["four.md", "five.md", "seven.md", "eleven.md", "twelve.md", "thirteen.md", "fourteen.md"])

    # holds: PU-8
    def test_code_in_a_form_that_the_gate_does_not_know_is_refused(self):
        inside = "a backtick stands inside a tag of HTML, an address in angle brackets or the aim of a link"
        html = "a block of HTML begins that may hold empty lines"
        cases = {
            # What stands below is no code for a renderer, or is code for one renderer only.
            "Text.\n\n    ```\n\n[a](x.md)\n": [(3, "a fence stands deeper than three spaces")],
            "Text.\n\n\t```\ncode\n\t```\n": [(3, "a fence stands deeper than three spaces")],
            "Text.\n```\ncode\n```\n": [(2, "a fence follows a line of text")],
            "<div>\n```\n</div>\n\n[a](x.md)\n": [(2, "a fence follows a line of text")],
            "- item\n\n  ```\n  code\n\nText, with [a](x.md).\n": [(6, "a line of a block of code stands to the left of the block's fence"), (3, "a block of code does not end")],
            "- item\n\n  ```\n  code\n     ```\n  [a](x.md)\n  ```\n": [(5, "a fence stands deeper than three spaces, in a block whose own fence is indented")],
            "Text.\n\n```\ncode\n": [(3, "a block of code does not end")],
            "<!-- a\n\n[a](x.md)\n": [(1, "a comment does not end")],
            "Text.\n<!-- a comment -->\n": [(2, "a comment follows a line of text")],
            "<div>\n<!-- a\n\n[a](x.md)\n-->\n": [(2, "a comment follows a line of text")],
            "| a |\n|---|\n<!-- a --> [a](x.md)\n": [(3, "a comment follows a line of text")],
            "A ` mark, then [a](x.md), then `` two.\n": [(1, "a run of backticks has no partner of its length on its line")],
            "A `span that goes on\nin the next line`.\n": [(1, "a run of backticks has no partner of its length on its line"), (2, "a run of backticks has no partner of its length on its line")],
            "A \\` mark, then [a](x.md), then \\` another.\n": [(1, "a backtick follows a backslash")],
            "<a title=\"`\"> [a](x.md) `\n": [(1, inside)],
            "<https://example.invalid/`> [a](x.md) `\n": [(1, inside)],
            "[a](y.md \"`\") [b](x.md) `\n": [(1, inside)],
            "| a | b | c |\n|---|---|---|\n| `d | [a](x.md) | e` |\n": [(3, "a span of code in a row of a table holds a pipe that no backslash precedes")],
            "<pre>\n\n[a](x.md)\n</pre>\n": [(1, html)],
            "<script>\n": [(1, html)],
            "  <STYLE media=\"x\">\n": [(1, html)],
            "<textarea\n": [(1, html)],
            "<?php\n": [(1, html)],
            "<!DOCTYPE html>\n": [(1, html)],
            "<![CDATA[\n": [(1, html)],
        }
        for text, wanted in cases.items():
            self.assertEqual([(number, why.split(":")[0]) for number, why in gate.read_markdown(text)[1]], wanted, text)
        # A link beside what is refused is still read, where the reader can go on.
        self.assertEqual([target for _, target in gate.links_of("A ` mark, then [a](x.md), then `` two.\n")], ["x.md"])
        # No form of HTML that ends at an empty line is refused, and no word that only begins like one.
        for text in ["<details>\n", "<div>\n", "<prefix>\n", "<!-- a comment -->\n", "Text with <pre> inside.\n", "    <script>\n"]:
            self.assertEqual(gate.read_markdown(text)[1], [], text)

    # holds: PU-8
    def test_what_the_gate_cannot_read_in_a_page_fails_it(self):
        tree = gate.Tree({"README.md": "Text.\n```\n[a](no.md)\n```\n", "rfcs/proposed/001-a.md": "**Status.** Proposed\n\nA ` mark.\n", "rfcs/README.md": "[a](proposed/001-a.md)\n", "docs/src/a.md": "Text.\n```\ncode\n```\n"})
        self.assertEqual(gate.check_markdown(tree)[0], [
            ("README.md:2", "a fence follows a line of text: a block of code begins after an empty line, so that every reader takes it for one"),
            ("rfcs/proposed/001-a.md:3", "a run of backticks has no partner of its length on its line: the gate reads a span of code on one line"),
        ])
        self.assertEqual(gate.check_rfcs(tree), [("rfcs/proposed/001-a.md:3", "a run of backticks has no partner of its length on its line: the gate reads a span of code on one line")])

    # holds: PU-8
    def test_the_markdown_files_of_the_repository_are_in_the_form_that_the_gate_reads(self):
        tree = gate.Tree.of(gate.REPOSITORY)
        for path in tree.paths(".md"):
            if not path.startswith("docs/src/"):
                self.assertEqual(gate.read_markdown(tree.text(path) or "")[1], [], path)

    # holds: PU-8
    def test_a_relative_link_leads_to_a_file_of_the_repository(self):
        tree = gate.Tree(
            {
                "README.md": "[a](docs/src/a.md) [b](rfcs/) [c](rfcs/x.md#place) [d](https://example.invalid/) [e](#here) [f](.)\n[g](no.md)\n[h](../out.md)\n[i](rfcs/no/)\n[j](/README.md)\n[k](tools/fixtures/a/b.md)\n",
                "rfcs/x.md": "[a](../README.md) [b](x.md) [c](../docs/src/a.md)\n",
                "docs/src/a.md": "[a](no.md)\n",
            },
            tracked=["README.md", "rfcs/x.md", "docs/src/a.md", "tools/fixtures/a/b.md"],
        )
        findings, read = gate.check_markdown(tree)
        self.assertEqual(read, 12)
        self.assertEqual(findings, [
            ("README.md:2", "`no.md` leads to no file of the repository"),
            ("README.md:3", "`../out.md` leads out of the repository"),
            ("README.md:4", "`rfcs/no/` leads to no file of the repository"),
            ("README.md:5", "`/README.md` leads out of the repository"),
        ])

    # holds: PU-8
    def test_a_link_is_read_from_the_end_of_its_words(self):
        def aims(text):
            return [aim for _, aim in gate.links_of(text)]

        self.assertEqual(aims("[![a picture](a.png)](target.md)\n"), ["a.png", "target.md"])
        self.assertEqual(aims("Some [words that go\nover two lines](x.md) here.\n"), ["x.md"])
        self.assertEqual(aims("[a [b] c](x.md)\n"), ["x.md"])
        self.assertEqual(aims("[x](a_(b).md) and [y](c.md)\n"), ["a_(b).md", "c.md"])
        self.assertEqual(aims('[x](y.md "a title") and [z](<w.md>)\n'), ["y.md", "w.md"])
        self.assertEqual(aims("`[x](code.md)` and [y](z.md)\n"), ["z.md"])
        tree = gate.Tree({"README.md": "[![a picture](a.png)](missing.md)\n", "a.png": "x"})
        self.assertEqual(said(gate.check_markdown(tree)[0]), "README.md:1: `missing.md` leads to no file of the repository")


def rfc(status):
    """An RFC with a status."""
    return f"# RFC\n\n**Status.** {status}\n\n```markdown\n**Status.** Proposed\n```\n"


class Rfcs(unittest.TestCase):
    """The RFC folder follows its policy."""

    GOOD = {
        "rfcs/README.md": "[0](done/000-policy.md) [1](accepted/001-a.md) [2](./proposed/002-b-c.md#x) [3](archive/003-d.md) [4](archive/004-e.md) [t](templates/rfc.md)\n",
        "rfcs/done/000-policy.md": rfc("Implemented (0.1.0)"),
        "rfcs/accepted/001-a.md": rfc("Accepted"),
        "rfcs/proposed/002-b-c.md": rfc("Proposed"),
        "rfcs/archive/003-d.md": rfc("Withdrawn — not needed"),
        "rfcs/archive/004-e.md": rfc("Superseded by RFC 002"),
        "rfcs/archive/.gitkeep": "",
        "rfcs/handoffs/.gitkeep": "",
        "rfcs/handoffs/001-a/README.md": "",
        "rfcs/handoffs/001-a/notes/done/x.md": "",
        "rfcs/templates/rfc.md": "**Status.** Proposed\n",
    }

    def found(self, **changes):
        files = {**self.GOOD, **changes}
        return said(gate.check_rfcs(gate.Tree({path: text for path, text in files.items() if text is not None})))

    # holds: PU-8
    def test_a_folder_that_follows_the_policy(self):
        self.assertEqual(self.found(), "")

    # holds: PU-8
    def test_each_breach_is_found(self):
        index = self.GOOD["rfcs/README.md"]
        self.assertIn("rfcs/proposed/notes.md: the name is not of the form", self.found(**{"rfcs/proposed/notes.md": rfc("Proposed")}))
        self.assertIn("rfcs/proposed/5-a.md: the name is not of the form", self.found(**{"rfcs/proposed/5-a.md": rfc("Proposed")}))
        self.assertIn("rfcs/proposed/005-A.md: the name is not of the form", self.found(**{"rfcs/proposed/005-A.md": rfc("Proposed")}))
        self.assertIn("rfcs/proposed/sub/005-a.md: the name is not of the form", self.found(**{"rfcs/proposed/sub/005-a.md": rfc("Proposed")}))
        self.assertIn("rfcs/accepted/001-a.md: the status `Proposed` does not match the folder `accepted/`", self.found(**{"rfcs/accepted/001-a.md": rfc("Proposed")}))
        self.assertIn("rfcs/archive/003-d.md: the status `Implemented` does not match the folder `archive/`", self.found(**{"rfcs/archive/003-d.md": rfc("Implemented")}))
        self.assertIn("rfcs/accepted/001-a.md: the file has no line `**Status.**`", self.found(**{"rfcs/accepted/001-a.md": "# RFC\n"}))
        twice = self.found(**{"rfcs/proposed/001-z.md": rfc("Proposed"), "rfcs/README.md": index + "[z](proposed/001-z.md)\n"})
        self.assertEqual(twice, "rfcs/proposed/001-z.md: the number 001 appears twice: rfcs/accepted/001-a.md has it as well")
        self.assertEqual(self.found(**{"rfcs/proposed/005-f.md": rfc("Proposed")}), "rfcs/proposed/005-f.md: `rfcs/README.md` does not list this RFC at its path")
        moved = self.found(**{"rfcs/accepted/001-a.md": None, "rfcs/done/001-a.md": rfc("Implemented")})
        self.assertIn("rfcs/done/001-a.md: `rfcs/README.md` does not list this RFC at its path", moved)
        self.assertIn("rfcs/README.md: it names `accepted/001-a.md`, which does not exist", moved)
        self.assertEqual(self.found(**{"rfcs/handoffs/009-z/01.md": "", "rfcs/handoffs/009-z/02.md": ""}), "rfcs/handoffs/009-z/: this folder of a handoff belongs to no RFC")
        self.assertEqual(self.found(**{"rfcs/handoffs/001-a/done/01.md": "", "rfcs/handoffs/001-a/done/02.md": ""}), "rfcs/handoffs/001-a/done/: a handoff holds no folder of a state: its state is its RFC's")

    # holds: PU-8
    def test_a_file_stands_in_a_place_that_the_policy_names(self):
        for path in ["rfcs/005-f.md", "rfcs/draft/005-f.md", "rfcs/handoffs/stray.md", "rfcs/templates/more/a.md", "rfcs/notes.txt"]:
            self.assertEqual(self.found(**{path: rfc("Proposed")}), f"{path}: the RFC folder has no place for this file: an RFC stands in the folder of its state, a handoff in a folder of its own under `handoffs/`, and a template in `templates/`", path)

    # holds: PU-8
    def test_the_status_is_a_word_of_the_policy_on_a_line_outside_code(self):
        self.assertIn("the status `Acceptedness of nothing` does not match the folder `accepted/`", self.found(**{"rfcs/accepted/001-a.md": rfc("Acceptedness of nothing")}))
        self.assertEqual(self.found(**{"rfcs/accepted/001-a.md": rfc("Accepted.")}), "")
        only_in_code = "# RFC\n\n```markdown\n**Status.** Accepted\n```\n"
        self.assertIn("rfcs/accepted/001-a.md: the file has no line `**Status.**`", self.found(**{"rfcs/accepted/001-a.md": only_in_code}))


class Prepush(unittest.TestCase):
    """What `prepush` decides to run, from the files that changed."""

    PACKAGES = [
        ("regn-model", "crates/regn-model", []),
        ("regn-json", "crates/regn-json", []),
        ("regn-record", "crates/regn-record", ["regn-json", "regn-model"]),
        ("regn-i18n", "crates/regn-i18n", []),
        ("regn", "crates/regn", ["regn-record", "regn-i18n"]),
    ]

    # holds: PU-8
    def test_where_the_difference_cannot_be_found_everything_is_checked(self):
        crates, book, why = gate.plan_prepush(None, [])
        self.assertEqual((crates, book), (None, True))
        self.assertIn("cannot be found", why[0])

    # holds: PU-8
    def test_a_change_of_what_every_crate_rests_on_checks_the_whole_workspace(self):
        for path in ["Cargo.toml", "crates/regn/Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "clippy.toml", "deny.toml", "tools/gate.py", "tools/fixtures/fmt/a/expect", ".github/workflows/ci.yml", ".cargo/config.toml"]:
            crates, book, why = gate.plan_prepush(["crates/regn-i18n/src/lib.rs", path], self.PACKAGES)
            self.assertIsNone(crates, path)
            self.assertFalse(book, path)
            self.assertIn(f"because `{path}` changed", "\n".join(why))

    # holds: PU-8
    def test_a_change_of_a_crate_checks_it_and_what_depends_on_it(self):
        self.assertEqual(gate.plan_prepush(["crates/regn-json/src/lib.rs"], self.PACKAGES)[0], {"regn-json", "regn-record", "regn"})
        self.assertEqual(gate.plan_prepush(["crates/regn-i18n/src/a/tests.rs"], self.PACKAGES)[0], {"regn-i18n", "regn"})
        self.assertEqual(gate.plan_prepush(["crates/regn/src/main.rs"], self.PACKAGES)[0], {"regn"})
        self.assertEqual(gate.plan_prepush(["crates/regn-model-extra/src/lib.rs"], self.PACKAGES)[0], set())

    # holds: PU-8
    def test_a_file_that_is_gone_from_its_place_checks_the_book(self):
        crates, book, why = gate.plan_prepush(["assets/picture.txt", "LICENSE"], self.PACKAGES, {"assets/picture.txt"})
        self.assertEqual((crates, book), (set(), True))
        self.assertIn("book: because `assets/picture.txt` is gone from its place, and a page may lead there", why)
        self.assertEqual(gate.plan_prepush(["assets/picture.txt"], self.PACKAGES, set())[:2], (set(), False))

    # holds: PU-8
    def test_a_moved_file_is_named_at_both_of_its_places(self):
        def git(*arguments):
            who = ["-c", "user.name=a", "-c", "user.email=a" + "@" + "example.invalid", "-c", "commit.gpgsign=false"]
            gate.git(root, *who, *arguments)

        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            root = Path(folder)
            git("-c", "init.defaultBranch=main", "init", "-q")
            self.assertIsNone(gate.changed_files(root))
            for path in ["crates/regn-json/src/a.rs", "docs/picture.txt", "kept.txt"]:
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text("one line that makes the two files alike\n" * 20, encoding="utf-8")
            git("add", "-A")
            git("commit", "-q", "-m", "first")
            git("update-ref", "refs/remotes/origin/main", "HEAD")
            self.assertEqual(gate.changed_files(root), ([], set()))
            (root / "crates/regn-model/src").mkdir(parents=True)
            (root / "assets").mkdir()
            (root / "crates/regn-json/src/a.rs").rename(root / "crates/regn-model/src/a.rs")
            (root / "docs/picture.txt").rename(root / "assets/picture.txt")
            (root / "kept.txt").write_text("changed\n", encoding="utf-8")
            git("add", "-A")
            git("commit", "-q", "-m", "second")
            changed, gone = gate.changed_files(root)
        self.assertEqual(sorted(changed), ["assets/picture.txt", "crates/regn-json/src/a.rs", "crates/regn-model/src/a.rs", "docs/picture.txt", "kept.txt"])
        self.assertEqual(gone, {"crates/regn-json/src/a.rs", "docs/picture.txt"})
        crates, book, _ = gate.plan_prepush(changed, self.PACKAGES, gone)
        self.assertEqual(crates, {"regn-json", "regn-model", "regn-record", "regn"})
        self.assertTrue(book)

    # holds: PU-8
    def test_a_change_of_pages_checks_the_book_and_no_crate(self):
        for path in ["README.md", "rfcs/proposed/002-a.md", "docs/src/a.md", "docs/landing/index.html", "docs/book.toml"]:
            crates, book, why = gate.plan_prepush([path], self.PACKAGES)
            self.assertEqual((crates, book), (set(), True), path)
            self.assertIn("the change touches no crate", "\n".join(why))
        self.assertEqual(gate.plan_prepush(["LICENSE"], self.PACKAGES)[:2], (set(), False))
        self.assertEqual(gate.plan_prepush([], self.PACKAGES)[:2], (set(), False))

    # holds: PU-8
    def test_a_crate_at_the_root_of_the_workspace_holds_what_no_other_crate_holds(self):
        packages = [("whole", ".", []), ("part", "crates/part", [])]
        self.assertEqual(gate.touched_crates(["src/main.rs"], packages), {"whole"})
        self.assertEqual(gate.touched_crates(["crates/part/src/lib.rs"], packages), {"part"})

    # holds: PU-8
    def test_when_the_guard_is_used(self):
        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            lock = Path(folder) / "lock"
            self.assertTrue(gate.guard_wanted({}, lock))
            self.assertFalse(gate.guard_wanted({"CI": "true"}, lock))
            self.assertTrue(gate.guard_wanted({"CI": "", "REGN_HEAVY": ""}, lock))
            # Only `true` says that this is CI: any other text is no reason to leave a machine unguarded.
            for other in ("false", "1", "TRUE", "yes", " true"):
                self.assertTrue(gate.guard_wanted({"CI": other}, lock), other)
            # The mark alone is a leftover. Where it names the run that holds the lock, it is a guarded run.
            self.assertTrue(gate.guard_wanted({"REGN_HEAVY": "a1"}, lock))
            held, why = gate.heavy.try_lock(lock)
            self.assertIsNone(why)
            try:
                self.assertTrue(gate.heavy.name_lock(held, "a1"))
                self.assertFalse(gate.guard_wanted({"REGN_HEAVY": "a1"}, lock))
                self.assertTrue(gate.guard_wanted({"REGN_HEAVY": "b2"}, lock))
                self.assertTrue(gate.guard_wanted({}, lock))
            finally:
                os.close(held)

    # holds: PU-8
    def test_every_heavy_step_of_a_pre_push_goes_through_the_guard(self):
        guarded, plain, gates, sentences = [], [], [], []

        class Session:
            interrupted = None

            def __init__(self, say):
                sentences.append(say)

            def __enter__(self):
                guarded.append("the session begins")
                return self

            def __exit__(self, *_):
                guarded.append("the session ends")

            def run(self, argv, cwd=None, env=None):
                guarded.append(argv)
                return 0

            def cost(self):
                return "the cost"

        class Done:
            returncode, stdout = 0, ""

        def run_plainly(argv, **_):
            plain.append(argv)
            return Done()

        def run_gate(name, root, session=None, **options):
            gates.append((name, session is not None))
            return True

        kept = gate.heavy.Session, gate.subprocess.run, gate.run_gate, gate.changed_files, gate.guard_wanted
        gate.heavy.Session, gate.subprocess.run, gate.run_gate = Session, run_plainly, run_gate
        gate.changed_files, gate.guard_wanted = lambda root: (["tools/gate.py"], set()), lambda environment: True
        said_lines = []
        try:
            run = gate.Run("prepush", gate.REPOSITORY)
            run.say = lambda text="": said_lines.append(text)
            passed = gate.gate_prepush(run)
        finally:
            gate.heavy.Session, gate.subprocess.run, gate.run_gate, gate.changed_files, gate.guard_wanted = kept
        self.assertTrue(passed)
        self.assertEqual(gates, [("fmt", False), ("lint", True), ("test", True), ("repo", False), ("rfcs", False)])
        # The session is entered before the first heavy step, and left after the last.
        self.assertEqual(guarded[0], "the session begins")
        self.assertEqual(guarded[-1], "the session ends")
        self.assertEqual([argv[2:] for argv in guarded[1:-1]], [[str(gate.SCRIPT), "proof", "--root", str(gate.REPOSITORY)]])
        self.assertEqual([argv for argv in plain if "proof" in argv], [])
        self.assertIn("prepush: the heavy steps run through the guard", said_lines)
        self.assertIn("heavy: the cost", said_lines)
        # A sentence of the guard that nobody reads fails as an error of the system, which the
        # guard passes over. It never ends the gate in the middle of a guarded step.
        written = []
        run.write = lambda text="": written.append(text)
        sentences[0]("a sentence")
        self.assertEqual(written, ["heavy: a sentence"])

        def nobody_reads(text=""):
            raise BrokenPipeError

        run.write = nobody_reads
        with self.assertRaises(OSError):
            sentences[0]("a sentence")

    # holds: PU-8
    def test_lint_and_test_are_heavy_steps_and_a_light_step_is_not_guarded(self):
        steps = []

        class Run(gate.Run):
            def say(self, text=""):
                pass

            def command(self, argv, env=None, heavy_step=False):
                steps.append((argv, heavy_step))
                return 0

        kept = gate.need_compiler
        gate.need_compiler = lambda run: None
        try:
            self.assertTrue(gate.gate_lint(Run("lint", gate.REPOSITORY), crates={"regn"}))
            self.assertTrue(gate.gate_test(Run("test", gate.REPOSITORY)))
            self.assertTrue(gate.gate_fmt(Run("fmt", gate.REPOSITORY)))
        finally:
            gate.need_compiler = kept
        self.assertEqual(steps, [
            (["cargo", "clippy", "-p", "regn", "--all-targets", "--locked", "--", "-D", "warnings"], True),
            (["cargo", "test", "--workspace", "--locked"], True),
            (["cargo", "fmt", "--all", "--check"], False),
        ])

        class Session:
            interrupted = None

            def run(self, argv, cwd=None, env=None):
                steps.append("through the guard")
                return 7

        run = gate.Run("lint", gate.REPOSITORY, Session())
        run.say = lambda text="": None
        self.assertEqual(run.command([sys.executable, "-c", "raise SystemExit(3)"]), 3)
        self.assertEqual(run.command([sys.executable, "-c", "raise SystemExit(3)"], heavy_step=True), 7)
        self.assertEqual(steps[-1], "through the guard")
        # Without a session, a heavy step runs as any other.
        run.session = None
        self.assertEqual(run.command([sys.executable, "-c", "raise SystemExit(3)"], heavy_step=True), 3)

    # holds: PU-8
    def test_a_pre_push_checks_what_would_be_pushed_and_starts_no_step_without_its_guard(self):
        def git(*arguments):
            who = ["-c", "user.name=a", "-c", "user.email=a" + "@" + "example.invalid", "-c", "commit.gpgsign=false"]
            gate.git(root, *who, *arguments)

        lines = []
        kept = gate.guard_wanted, gate.run_gate, os.environ.get("REGN_HEAVY_PAUSE_AT")
        gate.guard_wanted = lambda environment: True
        gate.run_gate = lambda name, root, session=None, **options: lines.append(f"the gate {name} ran") or True
        try:
            with tempfile.TemporaryDirectory(dir=scratch()) as folder:
                root = Path(folder)
                run = gate.Run("prepush", root)
                run.say = lambda text="": lines.append(text)
                git("-c", "init.defaultBranch=main", "init", "-q")
                (root / "kept.txt").write_text("one\n", encoding="utf-8")
                # A file that is not committed is not what would be pushed.
                with self.assertRaisesRegex(gate.Failed, "the working tree holds changes that are not committed"):
                    gate.gate_prepush(run)
                self.assertEqual(lines, ["    ?? kept.txt"])
                git("add", "-A")
                git("commit", "-q", "-m", "first")
                # A limit that the guard refuses: the gate fails, and runs no step unguarded.
                os.environ["REGN_HEAVY_PAUSE_AT"] = "95"
                with self.assertRaisesRegex(gate.Failed, "the guard for heavy runs does not start"):
                    gate.gate_prepush(run)
        finally:
            gate.guard_wanted, gate.run_gate = kept[:2]
            if kept[2] is None:
                os.environ.pop("REGN_HEAVY_PAUSE_AT", None)
            else:
                os.environ["REGN_HEAVY_PAUSE_AT"] = kept[2]
        self.assertEqual([line for line in lines if "ran" in line], [])

    # holds: PU-8
    def test_the_steps_of_a_pre_push(self):
        gates, commands = [], []

        class Run(gate.Run):
            def say(self, text=""):
                pass

            def command(self, argv, env=None, heavy_step=False):
                commands.append((argv[2:], heavy_step))
                return 0

        kept = gate.run_gate
        gate.run_gate = lambda name, root, session=None, **options: gates.append((name, session is not None, options.get("crates"))) or name != "repo"
        try:
            run = Run("prepush", gate.REPOSITORY)
            # The whole workspace, without the guard, as in CI: the proof is a gate like the others.
            results = gate.prepush_steps(run, None, None, False)
            self.assertEqual(results, [("fmt", True), ("lint", True), ("test", True), ("repo", False), ("rfcs", True), ("proof", True)])
            self.assertEqual(gates, [("fmt", False, None), ("lint", False, None), ("test", False, None), ("repo", False, None), ("rfcs", False, None), ("proof", False, None)])
            self.assertEqual(commands, [])
            # With the guard, the proof is one guarded run.
            del gates[:]
            results = gate.prepush_steps(run, object(), None, True)
            self.assertEqual([name for name, _ in results], ["fmt", "lint", "test", "repo", "rfcs", "book", "proof"])
            self.assertEqual(gates, [("fmt", False, None), ("lint", True, None), ("test", True, None), ("repo", False, None), ("rfcs", False, None), ("book", False, None)])
            self.assertEqual(commands, [([str(gate.SCRIPT), "proof", "--root", str(gate.REPOSITORY)], True)])
            # Some crates, or none: no proof, and without a crate neither lint nor test.
            del gates[:]
            self.assertEqual([name for name, _ in gate.prepush_steps(run, object(), {"regn"}, False)], ["fmt", "lint", "test", "repo", "rfcs"])
            self.assertEqual(gates[1:3], [("lint", True, {"regn"}), ("test", True, {"regn"})])
            self.assertEqual([name for name, _ in gate.prepush_steps(run, object(), set(), True)], ["fmt", "repo", "rfcs", "book"])
        finally:
            gate.run_gate = kept
        self.assertFalse(gate.summary(run, [("fmt", True), ("repo", False)]))
        self.assertTrue(gate.summary(run, [("fmt", True), ("repo", True)]))

    # holds: PU-8
    def test_a_pre_push_that_is_interrupted_says_its_cost_and_stays_interrupted(self):
        class Session:
            interrupted = None

            def __init__(self, say):
                pass

            def __enter__(self):
                return self

            def __exit__(self, *_):
                pass

            def cost(self):
                return "the cost"

        lines = []

        def interrupted(run, session, crates, book):
            raise gate.Interrupted(2)

        def lost(text=""):
            lines.append(text)
            if text == "heavy: the cost":
                raise gate.Interrupted(gate.LOST)

        kept = gate.heavy.Session, gate.prepush_steps, gate.changed_files, gate.guard_wanted, gate.subprocess.run
        gate.heavy.Session, gate.prepush_steps = Session, interrupted
        gate.changed_files, gate.guard_wanted = lambda root: (["tools/gate.py"], set()), lambda environment: True

        class Clean:
            returncode, stdout = 0, ""

        gate.subprocess.run = lambda argv, **_: Clean()
        try:
            run = gate.Run("prepush", gate.REPOSITORY)
            run.say = lambda text="": lines.append(text)
            with self.assertRaises(gate.Interrupted) as raised:
                gate.gate_prepush(run)
            self.assertEqual(raised.exception.number, 2)
            self.assertEqual(lines[-1], "heavy: the cost")
            # Where nobody reads the cost any more, what ended the run stays what it was.
            run.say = lost
            with self.assertRaises(gate.Interrupted) as raised:
                gate.gate_prepush(run)
            self.assertEqual(raised.exception.number, 2)
        finally:
            gate.heavy.Session, gate.prepush_steps, gate.changed_files, gate.guard_wanted, gate.subprocess.run = kept

    # holds: SEC-9
    def test_the_policy_file_holds_the_policy_and_no_exception(self):
        good = (gate.REPOSITORY / "deny.toml").read_text(encoding="utf-8")
        self.assertEqual(gate.check_deny(good), [])
        self.assertEqual(gate.check_deny(good.replace('allow = ["Apache-2.0", "MIT"]', 'allow = ["Apache-2.0", "MIT", "ISC"]')), [])
        changes = {
            "ignore = []": ('ignore = ["RUSTSEC-0000-0000"]', '`advisories.ignore` is ["RUSTSEC-0000-0000"], and the policy says []'),
            'yanked = "deny"': ('yanked = "warn"', '`advisories.yanked` is "warn", and the policy says "deny"'),
            'unknown-git = "deny"': ('unknown-git = "deny"\nallow-git = ["https://example.invalid/a"]', "`sources.allow-git` is not part of the policy"),
            'wildcards = "deny"': ("", '`bans.wildcards` is missing: the policy says "deny"'),
            "[graph]": ("[output]\nfeature-depth = 1\n[graph]", "the table `output` is not part of the policy"),
            'allow = ["Apache-2.0", "MIT"]': ("allow = []", "`licenses.allow` is not a list of licences"),
            'unused-allowed-license = "allow"': ('unused-allowed-license = "allow"\nexceptions = [{ allow = ["GPL-3.0-only"], crate = "a" }]', "`licenses.exceptions` is not part of the policy"),
            "all-features = true": ('all-features = "true"', '`graph.all-features` is "true", and the policy says true'),
        }
        for old, (new, expected) in changes.items():
            self.assertEqual(good.count(old), 1, old)
            self.assertIn(expected, "\n".join(gate.check_deny(good.replace(old, new))), old)
        self.assertIn("the file cannot be read", gate.check_deny("[graph\n")[0])
        self.assertIn("the table `advisories` of the policy is missing", gate.check_deny(good.replace("[advisories]", "[advisories-of-old]")))

    # holds: SEC-9
    def test_a_file_under_the_planted_faults_belongs_to_one(self):
        with tempfile.TemporaryDirectory(dir=scratch()) as folder:
            fixtures = Path(folder)
            for path in ["repo/a/expect", "repo/a/add/b/c.txt", "repo/a/append/d.txt", "repo/a/tags", "repo/a/relock", "notes.txt", "repo/notes.txt", "repo/a/notes.txt", "repo/a/expect/more"]:
                if path != "repo/a/expect/more":
                    (fixtures / path).parent.mkdir(parents=True, exist_ok=True)
                    (fixtures / path).write_text("", encoding="utf-8")
            self.assertEqual(gate.strays(fixtures), ["notes.txt", "repo/a/notes.txt", "repo/notes.txt"])
            self.assertEqual(gate.strays(fixtures / "no-such-folder"), [])
        self.assertEqual(gate.strays(gate.REPOSITORY / "tools" / "fixtures"), [])

    # holds: PU-8
    def test_a_step_that_was_interrupted_ends_the_run_and_fails_no_gate(self):
        class Session:
            interrupted = 15

            def run(self, argv, cwd=None, env=None):
                return 143

        run = gate.Run("lint", gate.REPOSITORY, Session())
        run.say = lambda text="": None
        with self.assertRaises(gate.Interrupted) as raised:
            run.command(["cargo", "clippy"], heavy_step=True)
        self.assertEqual(raised.exception.number, 15)
        self.assertFalse(issubclass(gate.Interrupted, Exception))

        Session.interrupted = None
        self.assertEqual(run.command(["cargo", "clippy"], heavy_step=True), 143)

    # holds: PU-8
    def test_the_gates_that_run_others_run_what_the_design_names(self):
        self.assertEqual(gate.SEQUENCE, ["fmt", "lint", "test", "msrv", "doc", "deps", "layers", "repo", "book", "rfcs", "proof"])
        self.assertEqual(set(gate.GATES) - set(gate.SEQUENCE), {"prepush", "all"})
        self.assertEqual(set(gate.expected_cases(gate.REPOSITORY)), set(gate.SEQUENCE) - {"proof"})


if __name__ == "__main__":
    unittest.main()
