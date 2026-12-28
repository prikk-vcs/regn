"""Tests of the gate script: what it decides, as functions over prepared data.

The gate `proof` runs them. Each test names the requirement that it holds.
"""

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
        self.assertEqual(len(wanted), 15)

    # holds: SEC-9
    def test_only_a_copy_of_the_proof_is_ever_removed(self):
        with self.assertRaises(gate.Failed):
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "debug")
        with self.assertRaises(gate.Failed):
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "proof")
        with self.assertRaises(gate.Failed):
            gate.remove_copy(gate.REPOSITORY, gate.REPOSITORY / "target" / "proof" / ".." / "debug")


if __name__ == "__main__":
    unittest.main()
