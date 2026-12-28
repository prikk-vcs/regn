"""Tests of the gates that read: the rules of the repository, the site, the RFC folder,
and what `prepush` decides.

The gate `repo` reads this file as any other. So nothing here is written as what that gate
forbids: a test puts such a text together when it runs.
"""

import os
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
        moved = gate.Tree({
            "crates/a/Cargo.toml": '[package]\nname = "a"\n[[bin]]\nname = "a"\npath = "tests/a.rs"\n',
            "crates/b/Cargo.toml": '[package]\nname = "b"\n[lib]\npath = "src/b/tests.rs"\n',
            "crates/c/Cargo.toml": '[package]\nname = "c"\nbuild = false\n[lib]\nname = "c"\n[[bin]]\nname = "c"\n',
            "crates/d/Cargo.toml": '[package]\nname = "d"\nbuild = "tests/build.rs"\n',
        })
        self.assertEqual(gate.rule_tests_in_test_files(moved), [
            ("crates/a/Cargo.toml", "`bin` names the file of a target: the gate knows a test file by its place"),
            ("crates/b/Cargo.toml", "`lib` names the file of a target: the gate knows a test file by its place"),
            ("crates/d/Cargo.toml", "`build` names the file of the build script: the gate knows a test file by its place"),
        ])

    # holds: SEC-4
    def test_a_source_file_is_read_as_the_compiler_reads_it(self):
        self.assertEqual(words("a /* b /* c */ d */ e // f\ng"), [("word", "a"), ("word", "e"), ("word", "g")])
        self.assertEqual(words('a "b \\" c" d'), [("word", "a"), ("text", ""), ("word", "d")])
        self.assertEqual(words('r"a\\" b'), [("text", ""), ("word", "b")])
        self.assertEqual(words('br##"a "# b"## c'), [("text", ""), ("word", "c")])
        self.assertEqual(words('b"a" c"a" b\'a\' x'), [("text", ""), ("text", ""), ("text", ""), ("word", "x")])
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
        self.assertIn("an attribute `path` names the file of a module", found('#[path = "a.txt"]\nmod a;'))
        self.assertIn("crates/a/src/b.rs:2: a text does not end: the gate cannot read this file as Rust source", found('const A: &str = "a;'))
        for harmless in ["#[cfg(test)]\nmod tests;", 'const A: &str = include_str!("a.txt");', "let path = a;", "// #[cfg(unix)]", 'const A: &str = "cfg(unix)";', "fn cfg_of() {}"]:
            self.assertEqual(found(harmless), "", harmless)
        for path in ["crates/a/tests/c.rs", "crates/a/src/b/tests.rs"]:
            self.assertEqual(found('#[cfg(unix)]\nfn a() {}\ninclude!("a.rs");', path), "", path)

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
        self.assertIn("Cargo.toml: the manifest at the root holds a package", found)
        self.assertIn("Cargo.toml: the workspace leaves a folder out", found)
        self.assertIn("Cargo.toml: the member `crates/*` is not the folder of one crate", found)
        self.assertIn("Cargo.toml: the member `tools/d` is not the folder of one crate", found)
        self.assertIn("Cargo.toml: the workspace names `crates/gone`, and no manifest is there", found)
        self.assertIn("crates/b/Cargo.toml: a second manifest holds a workspace", found)
        self.assertIn("crates/b/Cargo.toml: the workspace does not name this crate", found)
        self.assertNotIn("crates/a/Cargo.toml", found)
        self.assertEqual(gate.rule_one_workspace(gate.Tree({})), [("Cargo.toml", "the manifest of the workspace is missing, or cannot be read")])

    # holds: SEC-4
    def test_every_crate_inherits_the_lints(self):
        crate = '[package]\nname = "a"\n'
        tree = gate.Tree({
            "Cargo.toml": '[workspace]\nmembers = ["crates/a"]\n',
            "crates/a/Cargo.toml": crate + "[lints]\nworkspace = true\n",
            "crates/b/Cargo.toml": crate,
            "crates/c/Cargo.toml": crate + '[lints.clippy]\nunwrap_used = "deny"\n',
            "crates/d/Cargo.toml": "[package\n",
        })
        found = said(gate.rule_lints_inherited(tree))
        self.assertNotIn("crates/a/", found)
        self.assertIn("crates/b/Cargo.toml: the crate does not inherit", found)
        self.assertIn("crates/c/Cargo.toml: the crate does not inherit", found)
        self.assertIn("crates/d/Cargo.toml: the manifest cannot be read", found)

    # holds: SEC-9
    def test_every_dependency_is_declared_once(self):
        tree = gate.Tree({
            "Cargo.toml": '[workspace.dependencies]\na = "1"\n',
            "crates/a/Cargo.toml": (
                '[package]\nname = "a"\n[dependencies]\nb = { workspace = true }\nc = "1"\n'
                '[dev-dependencies]\nd = { path = "../d" }\n[build-dependencies]\ne = { workspace = false }\n'
                "[target.'cfg(unix)'.dependencies]\nf = { git = \"https://example.invalid/f\" }\n"
            ),
        })
        found = said(gate.rule_declared_once(tree))
        self.assertNotIn("`b`", found)
        for name in "cdef":
            self.assertIn(f"the dependency `{name}`", found)
        self.assertIn("`target.cfg(unix).dependencies`", found)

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

    # holds: SEC-4
    def test_no_folder_of_cargo_is_tracked(self):
        tree = gate.Tree({
            ".cargo/config.toml": '[build]\nrustflags = ["-C", "panic=abort"]\n',
            ".cargo/config": "",
            ".cargo/audit.toml": "",
            "crates/a/.cargo/config.toml": "[alias]\n",
            "notes/.cargo": "a file of this name is no folder\n",
            "cargo/config.toml": "",
        })
        self.assertEqual([where for where, _ in gate.rule_no_cargo_folder(tree)], [".cargo/audit.toml", ".cargo/config", ".cargo/config.toml", "crates/a/.cargo/config.toml"])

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
        for harmless in ["#[derive(Debug)]", "#[cfg(unix)]", "#[deny(missing_docs)]", '#[should_panic(expected = "allow(x)")]', "let a = b.expect(c);", "// #[allow(clippy::todo)]", "/* #[allow(clippy::todo)] */", "let allow = 1;"]:
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/src/b.rs": f"//! Code.\n{harmless}\n"})
            self.assertEqual(gate.rule_one_attribute(tree), [], harmless)
        made = "macro_rules! a {\n    ($name:ident) => {\n        #[$name(clippy::todo)]\n        fn b() {}\n    };\n}\na!(allow);\n"
        tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/src/b.rs": "//! Code.\n" + made})
        self.assertEqual(gate.rule_one_attribute(tree), [("crates/a/src/b.rs:4", "the attribute holds a variable of a macro: an attribute is written out, so that it can be read")])

    # holds: SEC-4
    def test_clippy_has_one_configuration_with_one_key(self):
        self.assertIn("clippy.toml: the file is missing", said(gate.rule_one_attribute(gate.Tree({}))))
        tree = gate.Tree({"clippy.toml": "disallowed-methods = []\nallow-unwrap-in-tests = true\n", "crates/a/.clippy.toml": "", "crates/b/clippy.toml": ""})
        found = said(gate.rule_one_attribute(tree))
        self.assertIn("clippy.toml: the key `allow-unwrap-in-tests`", found)
        self.assertIn("crates/a/.clippy.toml: a second configuration of Clippy", found)
        self.assertIn("crates/b/clippy.toml: a second configuration of Clippy", found)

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
        return said(gate.rule_workflows(gate.Tree({f".github/workflows/{name}": text}), self.ALLOWED))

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
        for on in ["on: push\n", "on: [push, pull_request]\n", "on:\n", "on:\n  - push\n", "on:\n  push:\n  push:\n", "on:\n  push:\non:\n  pull_request:\n"]:
            self.assertRegex(self.refused(workflow(on=on)), "only as a block of lines, one for each event|in brackets or braces|stands twice", on)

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
            "      - run: echo done\n        if: ${{ github.ref != 'refs/heads/main' && matrix.a == 'it''s' }}\n",
            "      - run: echo done\n        with:\n          path: ${{ runner.temp }}/site\n",
            "      - run: echo 'the word secrets alone, and github.com'\n",
        ]:
            self.assertEqual(found(step), "", step)
        more = {
            "      - run: echo ${{ github.ref }}\n": "an expression reads `github.ref` in a script, which the list",
            "      - run: |\n          # ${{ runner.temp }}\n": "an expression reads `runner.temp` in a script, which the list",
            "      - run: echo done\n        env:\n          A: ${{ github.event.pull_request.title }}\n": "an expression reads `github.event.pull_request.title`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ github.head_ref }}\n": "an expression reads `github.head_ref`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ env.B }}\n": "an expression reads `env.B`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ vars.B }}\n": "an expression reads `vars.B`, which the list",
            "      - run: echo done\n        env:\n          A: ${{ GITHUB.REF }}\n": "an expression reads `GITHUB.REF`, which the list",
            "      - run: echo done\n        if: always()\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        if: github.ref == 'a' # a note\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        env:\n          A: ${{ toJSON(matrix) }}\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        env:\n          A: ${{ matrix.a[0] }}\n": "holds more than names, texts in quotes and comparisons",
            "      - run: echo done\n        env:\n          A: ${{ true }}\n": "an expression reads `true`, which the list",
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

    # holds: PU-8
    def test_a_tag_is_a_bare_version(self):
        self.assertEqual(gate.rule_tags(["0.1.0", "10.20.30"]), [])
        tags = ["v0.1.0", "0.1", "0.1.0-rc1", "0.1.0+1", "latest", "1.2.3 ", "\u0661.\u0662.\u0663"]
        self.assertEqual([where for where, _ in gate.rule_tags(tags)], [f"the tag `{tag}`" for tag in sorted(tags)])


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
            "[a](one.md)\n````markdown\n```text\n[b](two.md)\n```\n[c](three.md)\n````\n[d](four.md)\n"
            "~~~\n```\n[e](five.md)\n~~~\n[f](six.md)\n"
            "```text\n[g](seven.md)\n``` not the end\n[h](eight.md)\n```\n[i](nine.md)\n"
            "  - a list\n\n    ```text\n    [j](ten.md)\n    ```\n    [k](eleven.md)\n"
        )
        self.assertEqual([target for _, target in gate.links_of(text)], ["one.md", "four.md", "six.md", "nine.md", "eleven.md"])
        self.assertEqual([number for number, _ in gate.outside_code("a\n```\nb\n```\nc\n")], [1, 5, 6])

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
            # The mark alone is a leftover. With the lock held, it is a guarded run.
            self.assertTrue(gate.guard_wanted({"REGN_HEAVY": "1"}, lock))
            held, why = gate.heavy.try_lock(lock)
            self.assertIsNone(why)
            try:
                self.assertFalse(gate.guard_wanted({"REGN_HEAVY": "1"}, lock))
                self.assertTrue(gate.guard_wanted({}, lock))
            finally:
                os.close(held)

    # holds: PU-8
    def test_every_heavy_step_of_a_pre_push_goes_through_the_guard(self):
        guarded, plain, gates = [], [], []

        class Session:
            interrupted = None

            def __init__(self, say):
                pass

            def __enter__(self):
                return self

            def __exit__(self, *_):
                pass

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
        self.assertEqual([argv[2:] for argv in guarded], [[str(gate.SCRIPT), "proof", "--root", str(gate.REPOSITORY)]])
        self.assertEqual([argv for argv in plain if "proof" in argv], [])
        self.assertIn("prepush: the heavy steps run through the guard", said_lines)
        self.assertIn("heavy: the cost", said_lines)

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
