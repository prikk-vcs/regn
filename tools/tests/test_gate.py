"""Tests of the gate script: what it decides, as functions over prepared data.

The gate `proof` runs them. Each test names the requirement that it holds.
"""

import json
import os
import signal
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import gate  # noqa: E402


def scratch():
    """A folder for a test's own files, below the build's folder and never in the system's."""
    folder = gate.REPOSITORY / "target" / "tests"
    folder.mkdir(parents=True, exist_ok=True)
    return tempfile.TemporaryDirectory(dir=folder)


class Versions(unittest.TestCase):
    """tools/versions is read strictly."""

    def read(self, text):
        with scratch() as folder:
            root = Path(folder)
            (root / "tools").mkdir()
            (root / "tools" / "versions").write_text(text, encoding="utf-8")
            return gate.read_versions(root)

    # holds: SEC-9
    def test_names_and_versions_are_read(self):
        found = self.read("# a comment\n\nmdbook = 0.5.4\ncargo-deny = 0.20.2\n")
        self.assertEqual(found, {"mdbook": "0.5.4", "cargo-deny": "0.20.2"})

    # holds: SEC-9
    def test_a_line_of_another_form_fails(self):
        for text in ["mdbook 0.5.4\n", "mdbook = latest\n", "mdbook = 0.5\n", "mdbook=0.5.4\n", "= 0.5.4\n"]:
            with self.assertRaises(gate.Failed, msg=text):
                self.read(text)

    # holds: SEC-9
    def test_a_name_twice_fails(self):
        with self.assertRaises(gate.Failed):
            self.read("mdbook = 0.5.4\nmdbook = 0.5.5\n")

    # holds: SEC-9
    def test_a_file_that_is_missing_fails(self):
        with scratch() as folder:
            with self.assertRaises(gate.Failed):
                gate.read_versions(Path(folder))


class LastLine(unittest.TestCase):
    """The last line of every run has one form."""

    # holds: PU-8
    def test_the_form(self):
        self.assertEqual(
            gate.last_line("lint", True, "commit 0123456789ab, clean tree"),
            "gate lint: PASSED (commit 0123456789ab, clean tree)",
        )
        self.assertEqual(gate.last_line("repo", False, "no commit"), "gate repo: FAILED (no commit)")


def package(name, *dependencies):
    """A package as `cargo metadata` lists it, as far as the check reads it."""
    return {"name": name, "dependencies": [{"name": entry, "kind": None} for entry in dependencies]}


class Layers(unittest.TestCase):
    """The table of layers is compared with every dependency between crates."""

    # holds: SEC-9
    def test_what_the_table_allows_passes(self):
        packages = [
            package("regn", "regn-record", "regn-prikk", "regn-render", "regn-json", "regn-model", "regn-i18n"),
            package("regn-record", "regn-json", "regn-model"),
            package("regn-prikk", "regn-json", "regn-model"),
            package("regn-render", "regn-model", "regn-i18n"),
            package("regn-model", "some-outside-crate"),
            package("regn-json"),
            package("regn-i18n"),
        ]
        self.assertEqual(gate.check_layers(packages, gate.LAYERS), [])

    # holds: SEC-9
    def test_a_lower_crate_may_not_depend_on_a_higher_one(self):
        found = gate.check_layers([package("regn-model", "regn-record")], gate.LAYERS)
        self.assertEqual(found, [("regn-model", "it depends on `regn-record`, which its row does not allow")])

    # holds: SEC-9
    def test_a_crate_with_no_crate_at_all_may_depend_on_nothing(self):
        found = gate.check_layers([package("regn-json", "some-outside-crate")], gate.LAYERS)
        self.assertEqual(
            found, [("regn-json", "it depends on `some-outside-crate`, and its row allows no crate at all")]
        )

    # holds: SEC-9
    def test_a_crate_that_the_table_does_not_name_fails(self):
        found = gate.check_layers([package("regn-extra")], gate.LAYERS)
        self.assertEqual(found, [("regn-extra", "the table of layers does not name this crate")])

    # holds: SEC-9
    def test_a_dependency_for_tests_counts_as_any_other(self):
        packages = [{"name": "regn-prikk", "dependencies": [{"name": "regn-render", "kind": "dev"}]}]
        found = gate.check_layers(packages, gate.LAYERS)
        self.assertEqual(found, [("regn-prikk", "it depends on `regn-render`, which its row does not allow")])


class Places(unittest.TestCase):
    """Cargo itself says where each crate stands: in a folder of its own under `crates/`."""

    @staticmethod
    def metadata(*packages):
        return {"workspace_root": "/w", "packages": [{"name": name, "manifest_path": manifest, "dependencies": list(dependencies)} for name, manifest, dependencies in packages]}

    # holds: SEC-4, PU-8
    def test_every_crate_stands_in_its_own_folder(self):
        good = self.metadata(
            ("regn", "/w/crates/regn/Cargo.toml", [{"name": "regn-json", "path": "/w/crates/regn-json"}, {"name": "regn-model", "rename": "model", "path": "/w/crates/regn-model"}, {"name": "from-the-registry"}]),
            ("regn-json", "/w/crates/regn-json/Cargo.toml", []),
            ("regn-model", "/w/crates/regn-model/Cargo.toml", []),
        )
        self.assertEqual(gate.check_places(good), [])
        own = "every crate stands in a folder of its own under `crates/`"
        # A path makes a member of the workspace of whatever lies inside its folder.
        among_the_faults = "tools/fixtures/repo/a-case/add/crates/regn-json"
        found = gate.check_places(self.metadata(
            ("regn", "/w/crates/regn/Cargo.toml", [{"name": "regn-json", "path": f"/w/{among_the_faults}"}, {"name": "outside", "path": "/elsewhere/outside"}]),
            ("regn-json", f"/w/{among_the_faults}/Cargo.toml", []),
            ("regn-model", "/w/crates/model/Cargo.toml", []),
            ("whole", "/w/Cargo.toml", []),
        ))
        self.assertEqual(found, [
            ("regn", f"it takes `outside` from the path `/elsewhere/outside`, and not from `crates/outside`: {own}"),
            ("regn", f"it takes `regn-json` from the path `{among_the_faults}`, and not from `crates/regn-json`: {own}"),
            ("regn-json", f"its manifest is `{among_the_faults}/Cargo.toml`, and not `crates/regn-json/Cargo.toml`: {own}"),
            ("regn-model", f"its manifest is `crates/model/Cargo.toml`, and not `crates/regn-model/Cargo.toml`: {own}"),
            ("whole", f"its manifest is `Cargo.toml`, and not `crates/whole/Cargo.toml`: {own}"),
        ])

    # holds: SEC-4
    def test_the_gate_asks_cargo_and_reports_both_checks(self):
        metadata = self.metadata(("regn-extra", "/w/tools/regn-extra/Cargo.toml", []))
        said = []

        class Run(gate.Run):
            def say(self, text=""):
                said.append(text)

            def output(self, argv, env=None):
                return 0, json.dumps(metadata)

        kept = gate.need_compiler
        gate.need_compiler = lambda run: None
        try:
            run = Run("layers", gate.REPOSITORY)
            self.assertTrue(gate.gate_layers(run))
        finally:
            gate.need_compiler = kept
        self.assertEqual(run.findings, 2)
        self.assertIn("$ cargo metadata --no-deps --format-version 1", said)
        self.assertIn("layers: regn-extra: its manifest is `tools/regn-extra/Cargo.toml`, and not `crates/regn-extra/Cargo.toml`: every crate stands in a folder of its own under `crates/`", said)
        self.assertIn("layers: regn-extra: the table of layers does not name this crate", said)


class Dependencies(unittest.TestCase):
    """The gate `deps` runs its tools on the policy file, and beside no second file."""

    # holds: SEC-9
    def test_no_second_file_holds_an_exception(self):
        deny = "cargo-deny reads exceptions for licences from this file, beside the policy"
        audit = "cargo-audit reads its configuration from this file, which can name advisories to pass over"
        with scratch() as folder:
            top = Path(os.path.realpath(folder))
            root, home = top / "a" / "root", top / "home"
            (root / ".cargo").mkdir(parents=True)
            (root / "home").mkdir()
            home.mkdir()

            def found(environment=None):
                # What stands above the folder of the test belongs to the machine, and is left out here.
                files = gate.second_files(root, {"CARGO_HOME": str(home)} if environment is None else environment)
                return [(where, what.split(":")[0]) for where, what in files if not Path(where).is_absolute() or top in Path(where).parents]

            self.assertEqual(found(), [])
            for file in [root / "deny.exceptions.toml", root / ".cargo" / "deny.exceptions.toml", top / "a" / ".deny.exceptions.toml", root / ".cargo" / "audit.toml", home / "audit.toml", root / "home" / "audit.toml"]:
                file.write_text("", encoding="utf-8")
            self.assertEqual(found(), [
                ("deny.exceptions.toml", deny),
                (".cargo/deny.exceptions.toml", deny),
                (str(top / "a" / ".deny.exceptions.toml"), deny),
                (".cargo/audit.toml", audit),
                (str(home / "audit.toml"), audit),
            ])
            # A home of Cargo that is no whole path is taken from the folder of the run.
            self.assertEqual(found({"CARGO_HOME": "home"})[-1], ("home/audit.toml", audit))
            whole = dict(gate.second_files(root, {"CARGO_HOME": str(home)}))["deny.exceptions.toml"]
            self.assertEqual(whole, f"{deny}: the gate could not say what the policy alone allows. The policy has no second file, and the gate does not run beside one")

    # holds: SEC-9
    def test_the_tools_are_given_the_policy_file_and_every_path_is_looked_at(self):
        commands, said = [], []
        metadata = {"workspace_root": "/w", "packages": [{"name": "out", "source": None, "manifest_path": "/elsewhere/out/Cargo.toml"}]}
        codes = {"deny": 0, "audit": 0}

        class Run(gate.Run):
            def say(self, text=""):
                said.append(text)

            def command(self, argv, env=None, heavy_step=False):
                commands.append(argv)
                return codes[argv[1]]

            def output(self, argv, env=None):
                return 0, json.dumps(metadata)

        kept = gate.need_compiler, gate.need_tool, gate.second_files
        gate.need_compiler, gate.need_tool = lambda run: None, lambda run, name: None
        gate.second_files = lambda root, environment: [("deny.exceptions.toml", "a second file")]
        try:
            run = Run("deps", gate.REPOSITORY)
            self.assertTrue(gate.gate_deps(run))
            for failing in codes:
                codes[failing] = 1
                self.assertFalse(gate.gate_deps(Run("deps", gate.REPOSITORY)), failing)
                codes[failing] = 0
        finally:
            gate.need_compiler, gate.need_tool, gate.second_files = kept
        self.assertEqual(commands[:2], [["cargo", "deny", "--config", "deny.toml", "--locked", "check"], ["cargo", "audit", "--deny", "warnings"]])
        self.assertEqual(run.findings, 2)
        self.assertIn("deps: deny.exceptions.toml: a second file", said)
        self.assertIn("deps: out: it comes from the path /elsewhere/out, which leads out of the workspace", said)

    # holds: SEC-9
    def test_the_compiler_is_the_one_that_the_repository_names(self):
        answers = []

        class Run(gate.Run):
            def output(self, argv, env=None):
                self.asked = argv
                return answers.pop(0)

        with scratch() as folder:
            run = Run("fmt", Path(folder))
            with self.assertRaisesRegex(gate.Failed, "rust-toolchain.toml does not name a compiler"):
                gate.need_compiler(run)
            (Path(folder) / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.2.3"\n', encoding="utf-8")
            answers[:] = [(0, "rustc 1.2.3 (0123456789 2026-01-01)\n")]
            gate.need_compiler(run)
            self.assertEqual(run.asked, ["rustc", "--version"])
            answers[:] = [(0, "rustc 1.2.4 (0123456789 2026-01-01)\n")]
            with self.assertRaisesRegex(gate.Failed, "the compiler is rustc 1.2.4, and rust-toolchain.toml names 1.2.3"):
                gate.need_compiler(run)
            answers[:] = [(1, "error: no such toolchain\n")]
            with self.assertRaisesRegex(gate.Failed, "`rustc` did not say its version. rust-toolchain.toml names 1.2.3"):
                gate.need_compiler(run)


class PathsOutside(unittest.TestCase):
    """A dependency by a path that leads out of the workspace is found."""

    # holds: SEC-8
    def test_only_a_path_outside_the_workspace_is_found(self):
        with scratch() as folder:
            root = Path(folder) / "workspace"
            elsewhere = Path(folder) / "elsewhere" / "planted"
            metadata = {
                "workspace_root": str(root),
                "packages": [
                    {"name": "at-the-root", "source": None, "manifest_path": str(root / "Cargo.toml")},
                    {"name": "inside", "source": None, "manifest_path": str(root / "crates" / "inside" / "Cargo.toml")},
                    {
                        "name": "from-the-registry",
                        "source": "registry+https://github.com/rust-lang/crates.io-index",
                        "manifest_path": str(Path(folder) / "registry" / "from-the-registry" / "Cargo.toml"),
                    },
                    {"name": "planted", "source": None, "manifest_path": str(elsewhere / "Cargo.toml")},
                ],
            }
            self.assertEqual(gate.paths_outside(metadata), [("planted", str(elsewhere))])


class Proof(unittest.TestCase):
    """A proof is content only with a gate that fails and names the fault."""

    # holds: SEC-9, PU-8
    def test_a_case_in_which_nothing_is_planted_is_not_proven(self):
        with scratch() as folder:
            case = Path(folder) / "nothing-is-planted"
            case.mkdir()
            (case / "expect").write_text("anything\n", encoding="utf-8")
            reason = gate.prove(gate.REPOSITORY, "layers", case)
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "proof" / "layers" / case.name)
        self.assertIsNotNone(reason)
        self.assertIn("the gate passed", reason)

    # holds: SEC-9
    def test_a_case_without_its_words_is_not_proven(self):
        with scratch() as folder:
            case = Path(folder) / "no-words"
            case.mkdir()
            self.assertIn("has no file `expect`", gate.prove(gate.REPOSITORY, "layers", case))
            (case / "expect").write_text("\n", encoding="utf-8")
            self.assertIn("is empty", gate.prove(gate.REPOSITORY, "layers", case))

    # holds: PU-8
    def test_a_request_to_end_is_answered_as_an_interrupt_is(self):
        with self.assertRaises(gate.Interrupted) as raised:
            gate.asked_to_end(15, None)
        self.assertEqual(raised.exception.number, 15)
        self.assertNotIsInstance(raised.exception, Exception)

    # holds: SEC-9
    def test_the_gate_must_say_every_line_of_the_words(self):
        with scratch() as folder:
            case = Path(folder) / "two-lines"
            (case / "add" / "rfcs").mkdir(parents=True)
            (case / "add" / "rfcs" / "notes.md").write_text("Planted.\n", encoding="utf-8")
            copy = gate.REPOSITORY / "target" / "proof" / "rfcs" / case.name
            (case / "expect").write_text("rfcs/notes.md: the RFC folder has no place for this file\n\n  gate rfcs: FAILED\n", encoding="utf-8")
            self.assertIsNone(gate.prove(gate.REPOSITORY, "rfcs", case))
            self.assertFalse(copy.exists())
            (case / "expect").write_text("rfcs/notes.md: the RFC folder has no place for this file\nwords that no gate says\n", encoding="utf-8")
            reason = gate.prove(gate.REPOSITORY, "rfcs", case)
            gate.remove_copy(gate.REPOSITORY, copy)
        self.assertIn("the gate failed without the words `words that no gate says`", reason)

    # holds: SEC-9
    def test_every_lint_of_the_workspace_needs_its_planted_fault(self):
        wanted = gate.expected_cases(gate.REPOSITORY)["lint"]
        for lint in ["unsafe-code", "missing-docs", "unwrap-used", "print-stdout", "disallowed-methods"]:
            self.assertIn(lint, wanted)
        # Beside them: the one case that the script names itself.
        self.assertIn("missing-docs-in-a-library", wanted)
        self.assertEqual(len(wanted), 16)

    # holds: SEC-9
    def test_the_planted_faults_are_compared_with_the_list(self):
        lines, commands, proven = [], [], []

        class Run(gate.Run):
            def say(self, text=""):
                lines.append(text)

            def command(self, argv, env=None, heavy_step=False):
                commands.append(argv)
                return 0

        def prove(root, name, case):
            proven.append(f"{name}/{case.name}")
            return "the gate passed" if case.name == "a-case-that-proves-nothing" else None

        with scratch() as folder:
            root = Path(folder)
            (root / "Cargo.toml").write_text('[workspace.lints.clippy]\nunwrap_used = "deny"\n', encoding="utf-8")
            for path in ["repo/a-case/expect", "repo/a-case-that-proves-nothing/expect", "repo/unknown/expect", "lint/unwrap-used/expect", "lint/no-such-lint/expect", "other/a-case/expect", "notes.txt", "repo/a-case/notes.txt"]:
                (root / "tools" / "fixtures" / path).parent.mkdir(parents=True, exist_ok=True)
                (root / "tools" / "fixtures" / path).write_text("words\n", encoding="utf-8")
            kept = gate.prove, gate.CASES
            gate.prove, gate.CASES = prove, {"repo": {"a-case", "a-case-that-proves-nothing", "a-case-that-is-missing"}}
            try:
                run = Run("proof", root)
                self.assertTrue(gate.prove_all(run, 0.0))
            finally:
                gate.prove, gate.CASES = kept
        self.assertEqual(commands, [[sys.executable, "-B", "-m", "unittest", "discover", "-s", "tools/tests"]])
        self.assertEqual(proven, ["lint/unwrap-used", "repo/a-case", "repo/a-case-that-proves-nothing"])
        findings = [line for line in lines if ": proven (" not in line and not line.endswith(" s in all")]
        self.assertEqual(findings, [
            "proof: tools/fixtures/notes.txt: this file is no part of a planted fault: nothing reads it",
            "proof: tools/fixtures/repo/a-case/notes.txt: this file is no part of a planted fault: nothing reads it",
            "proof: lint/no-such-lint: the workspace's manifest holds no lint of this name",
            "proof: other/a-case: the script does not know this planted fault",
            "proof: repo/a-case-that-is-missing: this planted fault must exist, and does not",
            "proof: repo/unknown: the script does not know this planted fault",
            "proof: repo/a-case-that-proves-nothing: NOT PROVEN: the gate passed",
        ])
        self.assertEqual(run.findings, 7)

    # holds: PU-8
    def test_two_proofs_do_not_run_in_one_folder(self):
        with scratch() as folder:
            root = Path(folder)
            (root / "target").mkdir()
            held, why = gate.heavy.try_lock(root / "target" / "proof.lock")
            self.assertIsNone(why)
            try:
                with self.assertRaisesRegex(gate.Failed, "another proof runs in this folder"):
                    gate.gate_proof(gate.Run("proof", root))
            finally:
                os.close(held)

    # holds: SEC-9
    def test_only_a_copy_of_the_proof_is_ever_removed(self):
        with self.assertRaises(gate.Failed):
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "debug")
        with self.assertRaises(gate.Failed):
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "proof")
        with self.assertRaises(gate.Failed):
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "proof" / ".." / "debug")


class Output(unittest.TestCase):
    """A gate that nobody reads any more ends as a program whose reader went away."""

    # holds: PU-8
    def test_a_line_that_nobody_reads_ends_the_gate(self):
        run = gate.Run("repo", gate.REPOSITORY)

        def lost(text=""):
            raise BrokenPipeError

        run.write = lost
        with self.assertRaises(gate.Interrupted) as raised:
            run.say("a line")
        self.assertEqual(raised.exception.number, gate.LOST)
        with self.assertRaises(gate.Interrupted):
            run.finding("a place", "a thing")

    # holds: PU-8
    @unittest.skipUnless(os.name == "posix", "the test reads how a program ended")
    def test_a_gate_whose_reader_went_away_ends_as_the_system_ends_such_a_program(self):
        with scratch() as folder:
            (Path(folder) / "rfcs").mkdir()
            reader, writer = os.pipe()
            os.close(reader)
            try:
                done = subprocess.run(
                    [sys.executable, "-B", str(gate.SCRIPT), "rfcs", "--root", folder],
                    stdout=writer,
                    stderr=subprocess.PIPE,
                    check=False,
                    timeout=120,
                )
            finally:
                os.close(writer)
        self.assertEqual(done.returncode, -signal.SIGPIPE)
        self.assertEqual(done.stderr, b"")


if __name__ == "__main__":
    unittest.main()
