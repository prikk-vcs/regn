"""Tests of the gates that read: the rules of the repository, the site, the RFC folder,
and what `prepush` decides.

The gate `repo` reads this file as any other. So nothing here is written as what that gate
forbids: a test puts such a text together when it runs.
"""

import sys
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
        self.assertEqual(kinds("it is at C:" + "\\Users\\somebody."), ["a home directory path"])
        folder = ".git-" + "exclude"
        self.assertEqual(kinds(f"see {folder}/notes"), ["the name of the folder that Git never sees"])
        self.assertEqual(kinds(f"/{folder}/", ".gitignore"), [])
        address = "somebody" + "@" + "example.invalid"
        self.assertEqual(kinds(f"write to {address}."), ["an e-mail address"])
        self.assertEqual(kinds(f"write to {address}.", "LICENSE"), [])
        self.assertEqual(kinds(f"write to {address}.", "NOTICE"), [])
        self.assertEqual(kinds("uses: actions/checkout@" + "a" * 40), [])
        self.assertEqual(kinds("card " + ":".join(["02", "00", "5e", "10", "20", "30"])), ["a hardware address"])
        self.assertEqual(kinds("-" * 5 + "BEGIN OPENSSH PRIVATE KEY" + "-" * 5), ["the first line of a private key"])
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
    def test_a_file_that_is_not_text_is_not_read(self):
        tree = gate.Tree({"picture.bin": b"\0\1\2 /" + b"home/somebody"})
        self.assertEqual(gate.rule_private(tree, []), [])


class Code(unittest.TestCase):
    """The rules for the code and its manifests."""

    # holds: PU-8
    def test_no_file_is_named_mod_rs(self):
        tree = gate.Tree({"crates/a/src/b/mod.rs": "", "crates/a/src/model.rs": ""})
        self.assertEqual(gate.rule_mod_rs(tree), [("crates/a/src/b/mod.rs", "a file is named `mod.rs`")])

    # holds: PU-8
    def test_a_test_stands_in_a_test_file(self):
        test = "#[test]\nfn a() {}\n"
        tree = gate.Tree({"crates/a/src/b.rs": test, "crates/a/src/b/tests.rs": test, "crates/a/tests/c.rs": test, "crates/a/tests/d/e.rs": test})
        self.assertEqual(gate.rule_tests_in_test_files(tree), [("crates/a/src/b.rs:1", "a test stands in a file that is not a test file")])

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
            "crates/a/Cargo.toml": '[profile.dev]\npanic = "unwind"\n',
            ".cargo/config.toml": '[build]\nrustflags = ["-C", "panic=abort"]\n',
            "deny.toml": "[advisories]\nignore = []\n",
        })
        self.assertEqual([where for where, _ in gate.rule_panic_caught(tree)], [".cargo/config.toml", "Cargo.toml"])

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
        ]
        for form in forms:
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/regn-prikk/src/b.rs": f"//! Code.\n{form}\nfn b() {{}}\n"})
            found = gate.rule_one_attribute(tree)
            self.assertEqual(len(found), 1, form)
            self.assertIn("of a lint stands here", found[0][1], form)
        for harmless in ["#[derive(Debug)]", "#[cfg(unix)]", "#[deny(missing_docs)]", '#[should_panic(expected = "allow(x)")]', "let a = b.expect(c);"]:
            tree = gate.Tree({"clippy.toml": "disallowed-methods = []\n", "crates/a/src/b.rs": f"//! Code.\n{harmless}\n"})
            self.assertEqual(gate.rule_one_attribute(tree), [], harmless)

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


def workflow(top="permissions:\n  contents: read\n", job="", steps="      - run: echo done\n"):
    """A small workflow with one job."""
    return f"name: A\non: push\n{top}jobs:\n  build:\n    runs-on: ubuntu-24.04\n{job}    steps:\n{steps}"


class Workflows(unittest.TestCase):
    """What a workflow may do, and how certainly that is read."""

    # holds: SEC-8
    def test_the_plain_forms_are_read(self):
        text = (
            "name: A\n\non:\n  push:\n    branches:\n      - main\n    paths:\n      - \"docs/**\"\n\n"
            "# No permission by default.\npermissions: {}   # none\n\nenv:\n  VERSION: \"1.2.3\"\n\njobs:\n"
            "  build:\n    name: Build\n    permissions:\n      contents: read   # to check out\n      pages: read\n"
            "    steps:\n      - uses: a/b@" + "a" * 40 + "\n        with:\n          path: ${{ runner.temp }}/site\n"
            "      - name: Build\n        run: |\n          echo \"permissions: write-all\"\n          { echo a; } && ls *a\n"
            "          if [ -n \"$A\" ]; then exit 1; fi\n"
            "  deploy:\n    needs: build\n    if: github.ref == 'refs/heads/main'\n    permissions:\n      pages: write\n      id-token: write\n"
            "    steps:\n      - uses: a/c@" + "b" * 40 + "\n"
            "  check:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: echo done\n"
        )
        top, jobs, refused = gate.read_workflow(text)
        self.assertEqual(refused, [])
        self.assertEqual(top, {})
        self.assertEqual(jobs, {"build": {"contents": "read", "pages": "read"}, "deploy": {"pages": "write", "id-token": "write"}, "check": None})

    # holds: SEC-8
    def test_a_workflow_without_permissions_at_its_top_has_none(self):
        top, jobs, refused = gate.read_workflow(workflow(top=""))
        self.assertEqual((top, jobs, refused), (None, {"build": None}, []))

    # holds: SEC-8
    def test_what_cannot_be_read_with_certainty_is_refused(self):
        forms = {
            "permissions: read-all\n": "only as a block",
            "permissions: write-all\n": "only as a block",
            "permissions:\n": "only as a block",
            "permissions:\n  contents: admin\n": "only as a block",
            "permissions:\n  contents: read\n    pages: read\n": "only as a block",
            "permissions:\n  contents: read\n  contents: write\n": "only as a block",
            "permissions: { contents: read }\n": "a mapping is written in braces",
            "permissions: &all\n  contents: read\n": "an anchor",
            "permissions:\n  contents: read\npermissions:\n  contents: read\n": "stands twice at the top",
            '"permissions":\n  contents: write\n': "a key stands in quotes",
            "? permissions\n: write-all\n": "a key is written in its long form",
            "permissions:\n\tcontents: read\n": "a tab stands in the indentation",
            "permissions:\n  contents: read\n---\n": "more than one document",
            'permissions:\n  contents: read\nenv:\n  A: "one\n    two"\n': "a text in quotes does not end on its line",
            "permissions:\n  contents: read\nenv:\n  permissions: write-all\n": "stands where the gate does not read it",
            "permissions:\n  contents: read\nenv:\n  <<: *all\n": "an anchor",
        }
        for top, reason in forms.items():
            refused = said(gate.read_workflow(workflow(top=top))[2])
            self.assertIn(reason, refused, top)
        jobs = {
            "    permissions: write-all\n": "only as a block",
            "    permissions:\n      contents: read\n    permissions:\n      contents: read\n": "stands twice in a job",
            "    env: { permissions: write-all }\n": "a mapping is written in braces",
            "    container:\n      permissions: write-all\n": "stands where the gate does not read it",
            "    env: *shared\n": "an anchor",
        }
        for job, reason in jobs.items():
            refused = said(gate.read_workflow(workflow(job=job))[2])
            self.assertIn(reason, refused, job)
        steps = {
            "      - permissions: write-all\n": "stands where the gate does not read it",
            "      - run: echo done\n        with: [ { permissions: write-all } ]\n": "a mapping is written in braces",
        }
        for step, reason in steps.items():
            refused = said(gate.read_workflow(workflow(steps=step))[2])
            self.assertIn(reason, refused, step)
        self.assertIn("a job that the gate cannot read", said(gate.read_workflow("permissions: {}\njobs:\n  build: *other\n")[2]))
        self.assertIn("a job that the gate cannot read", said(gate.read_workflow("permissions: {}\njobs:\n  build:\n    steps: []\n  build:\n    steps: []\n")[2]))
        self.assertIn("the jobs are not written as a block", said(gate.read_workflow("permissions: {}\njobs: { build: { steps: [] } }\n")[2]))

    # holds: SEC-8
    def test_a_workflow_is_held_to_the_list(self):
        allowed = {"a.yml": {"build": {"contents": "read", "pages": "write"}}, "b.yml": {"*": {"contents": "read"}}}

        def found(name, text):
            return said(gate.rule_workflows(gate.Tree({f".github/workflows/{name}": text}), allowed))

        self.assertEqual(found("a.yml", workflow()), "")
        self.assertEqual(found("a.yml", workflow(top="permissions: {}\n", job="    permissions:\n      pages: read\n")), "")
        self.assertEqual(found("b.yml", workflow()), "")
        self.assertIn("does not name this file", found("c.yml", workflow()))
        self.assertIn("has no `permissions:` at its top", found("a.yml", workflow(top="")))
        self.assertIn("the job `build` has `contents: write`, which the list does not give it", found("a.yml", workflow(job="    permissions:\n      contents: write\n")))
        self.assertIn("the job `build` has `issues: read`, which the list does not give it", found("a.yml", workflow(job="    permissions:\n      issues: read\n")))
        self.assertIn("the top of the file gives `contents: write`, which is more than the job `build` may have", found("a.yml", workflow(top="permissions:\n  contents: write\n", job="    permissions:\n      contents: read\n")))
        self.assertIn("does not name the job `other`", found("a.yml", workflow() + "  other:\n    steps: []\n"))
        self.assertIn("the gate finds no job", found("a.yml", "permissions: {}\n"))
        self.assertIn("only as a block", found("a.yml", workflow(top="permissions: read-all\n")))

    # holds: SEC-8
    def test_no_workflow_uses_a_secret(self):
        dot, token = "secrets" + ".A", "github" + ".token"
        for use in ["${{ " + dot + " }}", "${{ secrets" + "['A'] }}", "${{ " + token + " }}", "# " + dot]:
            tree = gate.Tree({".github/workflows/ci.yml": workflow(steps=f"      - run: echo {use}\n")})
            self.assertIn("a secret is used, or the token of the run", said(gate.rule_workflows(tree)), use)
        self.assertEqual(gate.rule_workflows(gate.Tree({".github/workflows/ci.yml": workflow()})), [])

    # holds: SEC-9
    def test_every_action_is_named_by_a_commit(self):
        commit = "0123456789abcdef" * 2 + "01234567"

        def found(use):
            return gate.rule_actions_pinned(gate.Tree({".github/workflows/ci.yml": workflow(steps=f"      - {use}\n")}))

        for use in [f"uses: a/b@{commit}", f"uses: a/b@{commit} # v1.2.3", f'uses: "a/b/c@{commit}"', "run: echo uses"]:
            self.assertEqual(found(use), [], use)
        for use in ["uses: a/b@v1", "uses: a/b@main", "uses: a/b", f"uses: a/b@{commit[:39]}", f"uses: a/b@{commit.upper()}", "uses: ./local", "uses: docker://a:1"]:
            self.assertEqual(len(found(use)), 1, use)
        job = gate.rule_actions_pinned(gate.Tree({".github/workflows/ci.yml": "jobs:\n  a:\n    uses: a/b/.github/workflows/c.yml@v1\n"}))
        self.assertEqual(len(job), 1)

    # holds: PU-8
    def test_a_tag_is_a_bare_version(self):
        self.assertEqual(gate.rule_tags(["0.1.0", "10.20.30"]), [])
        tags = ["v0.1.0", "0.1", "0.1.0-rc1", "0.1.0+1", "latest", "1.2.3 "]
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
        self.assertTrue(gate.guard_wanted({}))
        self.assertFalse(gate.guard_wanted({"REGN_HEAVY": "1"}))
        self.assertFalse(gate.guard_wanted({"CI": "true"}))
        self.assertTrue(gate.guard_wanted({"CI": "", "REGN_HEAVY": ""}))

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
