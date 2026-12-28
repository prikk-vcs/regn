#!/usr/bin/env python3
"""The gates of regn.

    python3 -B tools/gate.py NAME [--root DIRECTORY]

A gate holds one rule of the project. Its last line says PASSED or FAILED, and its exit code
is 0 or 1. A gate that lacks a tool, or finds it in another version than tools/versions
names, fails and says which tool: it never skips. A run that is interrupted says neither,
and ends as an interrupted program.

With --root a gate reads that directory in place of the repository. The gate `proof` uses
it to run a gate on a copy of the repository with one planted fault.

The design is RFC 001 (rfcs/accepted/001-the-ground.md), sections 6.2 and 7.
"""

import sys

if sys.version_info < (3, 11):
    sys.stdout.write(
        "gate: this script needs Python 3.11 or newer, and this is %d.%d\n" % sys.version_info[:2]
    )
    sys.exit(1)

import html.parser
import ipaddress
import json
import os
import posixpath
import re
import shlex
import shutil
import signal
import stat
import subprocess
import time
import tomllib
import traceback
import urllib.parse
from contextlib import nullcontext
from pathlib import Path, PurePosixPath

import heavy

SCRIPT = Path(__file__).resolve()
REPOSITORY = SCRIPT.parent.parent

# The table of layers: which crates of regn a crate may depend on.
# Source: docs/src/design/architecture.md, section 5, and RFC 001, section 7.6.
# Changing it is a change of the architecture, and needs an RFC.
#   None      the crate depends on no crate at all
#   a set     the crates of regn that it may depend on; what else it may depend on is a
#             matter of the policy for dependencies
LAYERS = {
    "regn-json": None,
    "regn-model": set(),
    "regn-i18n": None,
    "regn-record": {"regn-json", "regn-model"},
    "regn-prikk": {"regn-json", "regn-model"},
    "regn-render": {"regn-model", "regn-i18n"},
    "regn": {"regn-json", "regn-model", "regn-i18n", "regn-record", "regn-prikk", "regn-render"},
}

# How each tool of tools/versions is asked for its version.
TOOLS = {
    "mdbook": ["mdbook", "--version"],
    "cargo-deny": ["cargo", "deny", "--version"],
    "cargo-audit": ["cargo", "audit", "--version"],
}

# What each workflow may do, by job. `*` stands for every job of the file.
# Source: RFC 001, section 7.9. A workflow file that this list does not name fails the gate.
WORKFLOWS = {
    "ci.yml": {"*": {"contents": "read"}},
    "docs.yml": {
        "build": {"contents": "read", "pages": "read"},
        "deploy": {"pages": "write", "id-token": "write"},
    },
}

# The attribute that every test file carries, and no other file: RFC 001, section 7.3.
# It is compared without its spaces and line breaks: `rustfmt` holds those.
TEST_ATTRIBUTE = (
    "allow(clippy::unwrap_used,clippy::expect_used,clippy::indexing_slicing,clippy::string_slice,"
    "clippy::arithmetic_side_effects,clippy::panic,clippy::unreachable,clippy::disallowed_methods)"
)

# The attribute of the one function that starts a process, and the crate that holds it:
# RFC 001, section 7.6.
PROCESS_ATTRIBUTE = "allow(clippy::disallowed_methods)"
PROCESS_CRATE = "crates/regn-prikk/"

# False alarms of the rule "nothing private": the file, the text that the gate found there,
# and why that text is not private. A review reads every entry. An entry that the gate no
# longer needs fails the gate, so that no entry outlives its reason.
ALLOWED = [
    # ("path/of/the/file", "the text", "the reason"),
]

# The planted faults that must exist, by gate. The gate `lint` has one more for each lint
# of the workspace: its folder is the lint's name with hyphens.
CASES = {
    "fmt": {"a-line-that-is-not-formatted"},
    "test": {"a-test-that-fails"},
    "msrv": {"a-call-newer-than-the-lowest-version"},
    "doc": {"a-link-that-leads-nowhere"},
    "deps": {"a-licence-that-is-not-allowed", "a-tool-in-another-version"},
    "layers": {"a-dependency-that-its-row-forbids", "a-crate-that-the-table-does-not-name"},
    "repo": {
        "a-home-directory-path",
        "the-name-of-the-private-folder",
        "an-e-mail-address",
        "an-ipv4-address",
        "an-ipv6-address",
        "a-hardware-address",
        "the-first-line-of-a-key",
        "a-file-named-mod-rs",
        "a-test-outside-a-test-file",
        "a-crate-that-does-not-inherit-the-lints",
        "a-test-file-without-the-attribute",
        "the-attribute-in-another-file",
        "another-allow",
        "an-expect",
        "a-second-key-in-clippy-toml",
        "a-profile-that-aborts",
        "an-allow-outside-the-one-crate",
        "a-second-allow-inside-the-one-crate",
        "an-action-that-is-not-pinned",
        "a-workflow-that-the-list-does-not-name",
        "a-workflow-without-permissions-at-its-top",
        "a-permission-that-the-list-does-not-give",
        "permissions-that-the-gate-cannot-read",
        "a-secret",
        "a-tag-with-a-prefix",
        "a-dependency-that-is-not-declared-once",
    },
    "book": {
        "a-link-to-a-page-that-does-not-exist",
        "a-link-to-a-page-named-readme",
        "a-tag-that-is-never-closed",
        "a-link-out-of-the-book",
        "a-root-page-that-leads-nowhere",
        "a-page-that-the-summary-does-not-name",
        "a-link-outside-the-book-that-leads-nowhere",
    },
    "rfcs": {
        "a-name-of-another-form",
        "a-status-that-does-not-match-its-folder",
        "a-number-twice",
        "an-rfc-that-the-index-does-not-list",
        "a-path-in-the-index-that-does-not-exist",
        "a-handoff-without-its-rfc",
        "a-handoff-with-a-folder-of-a-state",
    },
}


class Failed(Exception):
    """A gate cannot pass, for the reason that the message gives."""


class Interrupted(BaseException):
    """A step was interrupted from outside. No gate says anything, and the script ends.

    It is no `Exception`, so that no gate takes it for a failure of its own.
    """

    def __init__(self, number):
        super().__init__(number)
        self.number = number


class Run:
    """One run of one gate on one root.

    With a session of the guard, the steps that build run through it.
    """

    def __init__(self, name, root, session=None):
        self.name = name
        self.root = root
        self.session = session
        self.findings = 0

    def say(self, text=""):
        print(text, flush=True)

    def finding(self, where, what):
        """Reports one thing that the gate found, and fails the gate."""
        self.findings += 1
        self.say(f"{self.name}: {where}: {what}")

    def command(self, argv, env=None, heavy_step=False):
        """Runs a command in the root, with its output going where ours goes.

        A heavy step runs through the guard, where this run has a session of it.
        """
        self.say("$ " + shlex.join(argv))
        if heavy_step and self.session is not None:
            code = self.session.run(argv, cwd=self.root, env=env)
            if self.session.interrupted is not None:
                raise Interrupted(self.session.interrupted)
            return code
        try:
            return subprocess.run(argv, cwd=self.root, env=env, check=False).returncode
        except FileNotFoundError:
            raise Failed(f"`{argv[0]}` is not installed, or is not on the path") from None

    def output(self, argv, env=None):
        """Runs a command in the root and returns its exit code and what it printed."""
        try:
            done = subprocess.run(
                argv,
                cwd=self.root,
                env=env,
                check=False,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                encoding="utf-8",
                errors="replace",
            )
        except FileNotFoundError:
            raise Failed(f"`{argv[0]}` is not installed, or is not on the path") from None
        return done.returncode, done.stdout


# --- what a gate needs ------------------------------------------------------------------


def read_versions(root):
    """Reads tools/versions: lines of the form `name = version`."""
    path = root / "tools" / "versions"
    try:
        text = path.read_text(encoding="utf-8")
    except OSError:
        raise Failed("tools/versions cannot be read") from None
    versions = {}
    for number, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        found = re.fullmatch(r"([a-z][a-z0-9-]*) = (\d+\.\d+\.\d+)", line)
        if not found:
            raise Failed(f"tools/versions:{number}: not of the form `name = 1.2.3`")
        if found.group(1) in versions:
            raise Failed(f"tools/versions:{number}: `{found.group(1)}` is named twice")
        versions[found.group(1)] = found.group(2)
    return versions


def need_tool(run, name):
    """Fails unless the tool is installed in the version that tools/versions names."""
    wanted = read_versions(run.root).get(name)
    if wanted is None:
        raise Failed(f"tools/versions does not name `{name}`")
    try:
        code, text = run.output(TOOLS[name])
    except Failed:
        code, text = 1, ""
    found = re.search(r"\d+\.\d+\.\d+", text)
    if code != 0 or not found:
        raise Failed(f"`{name}` is not installed. tools/versions names {wanted}")
    if found.group(0) != wanted:
        raise Failed(f"`{name}` {found.group(0)} is installed, and tools/versions names {wanted}")


def need_compiler(run):
    """Fails unless the compiler is the one that rust-toolchain.toml names."""
    try:
        with open(run.root / "rust-toolchain.toml", "rb") as file:
            wanted = tomllib.load(file)["toolchain"]["channel"]
    except (OSError, KeyError, tomllib.TOMLDecodeError):
        raise Failed("rust-toolchain.toml does not name a compiler") from None
    code, text = run.output(["rustc", "--version"])
    found = re.match(r"rustc (\S+)", text)
    if code != 0 or not found:
        raise Failed(f"`rustc` did not say its version. rust-toolchain.toml names {wanted}")
    if found.group(1) != wanted:
        raise Failed(
            f"the compiler is rustc {found.group(1)}, and rust-toolchain.toml names {wanted}"
        )


def workspace_manifest(root):
    """Reads the manifest of the workspace."""
    try:
        with open(root / "Cargo.toml", "rb") as file:
            return tomllib.load(file)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise Failed(f"Cargo.toml cannot be read: {error}") from None


def scope(crates):
    """The arguments that choose the whole workspace, or some crates of it."""
    if crates is None:
        return ["--workspace"]
    chosen = []
    for crate in sorted(crates):
        chosen += ["-p", crate]
    return chosen


# --- the gates that build ---------------------------------------------------------------


def gate_fmt(run):
    """the code is formatted"""
    need_compiler(run)
    return run.command(["cargo", "fmt", "--all", "--check"]) == 0


def gate_lint(run, crates=None):
    """no lint fires"""
    need_compiler(run)
    argv = ["cargo", "clippy", *scope(crates), "--all-targets", "--locked", "--", "-D", "warnings"]
    return run.command(argv, heavy_step=True) == 0


def gate_test(run, crates=None):
    """the tests pass"""
    need_compiler(run)
    return run.command(["cargo", "test", *scope(crates), "--locked"], heavy_step=True) == 0


def gate_msrv(run):
    """the workspace builds with the lowest Rust version that it declares"""
    try:
        lowest = workspace_manifest(run.root)["workspace"]["package"]["rust-version"]
    except KeyError:
        raise Failed("Cargo.toml declares no lowest Rust version") from None
    try:
        code, text = run.output(["rustup", "toolchain", "list"])
    except Failed:
        raise Failed(f"`rustup` is not installed. The gate needs it to run Rust {lowest}") from None
    installed = [line.split()[0] for line in text.splitlines() if line.strip()]
    if code != 0 or not any(name == lowest or name.startswith(lowest + "-") for name in installed):
        raise Failed(
            f"Rust {lowest} is not installed. Install it with: "
            f"rustup toolchain install {lowest} --profile minimal"
        )
    argv = ["rustup", "run", lowest, "cargo", "check", "--workspace", "--all-targets", "--locked"]
    return run.command(argv + ["--target-dir", "target/msrv"]) == 0


def gate_doc(run):
    """the API documentation builds without a warning"""
    need_compiler(run)
    env = dict(os.environ, RUSTDOCFLAGS="-D warnings")
    return run.command(["cargo", "doc", "--workspace", "--no-deps", "--locked"], env=env) == 0


def gate_deps(run):
    """no dependency breaks the policy"""
    need_compiler(run)
    need_tool(run, "cargo-deny")
    need_tool(run, "cargo-audit")
    passed = run.command(["cargo", "deny", "--locked", "check"]) == 0
    passed = run.command(["cargo", "audit", "--deny", "warnings"]) == 0 and passed
    argv = ["cargo", "metadata", "--format-version", "1", "--locked"]
    run.say("$ " + shlex.join(argv))
    code, text = run.output(argv)
    if code != 0:
        run.say(text)
        raise Failed("`cargo metadata` failed")
    for name, where in paths_outside(json.loads(text)):
        run.finding(name, f"it comes from the path {where}, which leads out of the workspace")
    return passed


def paths_outside(metadata):
    """Finds the packages that come from a path outside the workspace's folder."""
    root = Path(metadata["workspace_root"])
    outside = []
    for package in metadata["packages"]:
        if package["source"] is not None:
            continue
        manifest = Path(package["manifest_path"])
        if root != manifest.parent and root not in manifest.parents:
            outside.append((package["name"], str(manifest.parent)))
    return outside


def gate_layers(run):
    """no crate depends on a crate that the table of layers forbids"""
    need_compiler(run)
    argv = ["cargo", "metadata", "--no-deps", "--format-version", "1"]
    run.say("$ " + shlex.join(argv))
    code, text = run.output(argv)
    if code != 0:
        run.say(text)
        raise Failed("`cargo metadata` failed")
    for crate, what in check_layers(json.loads(text)["packages"], LAYERS):
        run.finding(crate, what)
    return True


def check_layers(packages, layers):
    """Compares every dependency between crates of the workspace with the table."""
    findings = []
    for package in sorted(packages, key=lambda package: package["name"]):
        crate = package["name"]
        if crate not in layers:
            findings.append((crate, "the table of layers does not name this crate"))
            continue
        allowed = layers[crate]
        for dependency in sorted(package["dependencies"], key=lambda entry: entry["name"]):
            name = dependency["name"]
            if allowed is None:
                findings.append((crate, f"it depends on `{name}`, and its row allows no crate at all"))
            elif name in layers and name not in allowed:
                findings.append((crate, f"it depends on `{name}`, which its row does not allow"))
    return findings


# --- the files that Git tracks ----------------------------------------------------------


class Tree:
    """The files that Git tracks in a root, as far as a gate reads them.

    The planted faults under tools/fixtures/ are tracked and are not read: they must look
    like what the gates forbid.
    """

    SKIPPED = "tools/fixtures/"

    def __init__(self, files, tracked=None):
        self.files = {path: data.encode("utf-8") if isinstance(data, str) else data for path, data in files.items()}
        self.tracked = set(self.files) if tracked is None else set(tracked)
        self.texts = {}

    @classmethod
    def of(cls, root):
        """Reads the files that Git tracks in a root."""
        try:
            listed = subprocess.run(
                ["git", "-C", str(root), "ls-files", "-z"],
                check=False,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
            )
        except FileNotFoundError:
            raise Failed("`git` is not installed, or is not on the path") from None
        if listed.returncode != 0:
            raise Failed("Git cannot list the files of this directory")
        tracked = [raw.decode("utf-8", errors="replace") for raw in listed.stdout.split(b"\0") if raw]
        files = {}
        for path in tracked:
            if path.startswith(cls.SKIPPED):
                continue
            try:
                files[path] = (root / path).read_bytes()
            except OSError:
                continue  # Tracked, and not in the working tree.
        return cls(files, tracked)

    def paths(self, suffix=""):
        """The files that are read, in order; with a suffix, those whose name ends with it."""
        return sorted(path for path in self.files if path.endswith(suffix))

    def text(self, path):
        """The text of a file; None for a file that is not there, and for one that is not text."""
        if path not in self.texts:
            data = self.files.get(path)
            self.texts[path] = None if data is None or b"\0" in data else data.decode("utf-8", errors="replace")
        return self.texts[path]

    def holds(self, path):
        """Says whether Git tracks this file, or a file below this folder."""
        return path in self.tracked or any(other.startswith(path + "/") for other in self.tracked)


def numbered(text):
    """The lines of a text, counted from 1."""
    return enumerate(text.split("\n"), 1)


def is_test_file(path):
    """A test file is named `tests.rs`, or is a `.rs` file below a folder named `tests`."""
    parts = PurePosixPath(path).parts
    return path.endswith(".rs") and (parts[-1] == "tests.rs" or "tests" in parts[:-1])


# --- the gate `repo`: nothing private ---------------------------------------------------

# The patterns are broad on purpose. Each is written so that it does not find itself in this
# file, and this file holds no example of what they find.
HOME = re.compile(r"/(?:home|Users)/[^\s\"'`)>\]]*|[A-Za-z]:\\+Users\\[^\s\"'`)>\]]*")
FOLDER = re.compile(r"\.git-e[x]clude")
EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")
# An address may end a sentence: a full stop behind it does not hide it, a further number does.
IPV4 = re.compile(r"(?<![\w.])(?:\d{1,3}\.){3}\d{1,3}(?!\w|\.\d)")
IPV6 = re.compile(r"(?<![\w:.])(?:[0-9A-Fa-f]{0,4}:){2,7}[0-9A-Fa-f]{0,4}(?![\w:]|\.\d)")
HARDWARE = re.compile(r"(?<![\w:-])(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}(?![\w:-])")
KEY = re.compile(r"-{5}BEGIN [A-Z0-9 ]*PRIVATE KEY-{5}")

# The shapes of the tokens of the large hosts.
TOKENS = [
    ("GitHub", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{36,}")),
    ("GitHub", re.compile(r"\bgithub_pat_[A-Za-z0-9_]{22,}")),
    ("GitLab", re.compile(r"\bglpat-[A-Za-z0-9_-]{20,}")),
    ("crates.io", re.compile(r"\bcio[A-Za-z0-9]{32}\b")),
    ("npm", re.compile(r"\bnpm_[A-Za-z0-9]{36}\b")),
    ("PyPI", re.compile(r"\bpypi-[A-Za-z0-9_-]{50,}")),
    ("AWS", re.compile(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b")),
    ("Slack", re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}")),
    ("Google", re.compile(r"\bAIza[0-9A-Za-z_-]{35}\b")),
]

# The addresses that anybody may write: the loopback addresses, and the ranges that are
# kept for documentation.
OPEN = [
    ipaddress.ip_network(text)
    for text in ("127.0.0.0/8", "192.0.2.0/24", "198.51.100.0/24", "203.0.113.0/24", "::1/128", "2001:db8::/32", "3fff::/20")
]

OWN = "tools/gate.py"


def address_of(text):
    """The address that a text is.

    None for a text that is no address, for a loopback address, and for an address of a
    range that is kept for documentation.
    """
    if not any(char.isalnum() for char in text):
        return None
    try:
        address = ipaddress.ip_address(text)
    except ValueError:
        return None
    if any(address.version == network.version and address in network for network in OPEN):
        return None
    return address


def private_in(line, path=""):
    """Finds what looks private in one line: what it is, the text, and whether to show the text."""
    name = PurePosixPath(path).name
    for found in HOME.finditer(line):
        yield "a home directory path", found.group(0), True
    if path != ".gitignore":
        for found in FOLDER.finditer(line):
            yield "the name of the folder that Git never sees", found.group(0), True
    if name not in ("LICENSE", "NOTICE"):
        for found in EMAIL.finditer(line):
            yield "an e-mail address", found.group(0), True
    for pattern, what in ((IPV4, "an IPv4 address"), (IPV6, "an IPv6 address")):
        for found in pattern.finditer(line):
            if address_of(found.group(0)) is not None:
                yield what, found.group(0), True
    for found in HARDWARE.finditer(line):
        yield "a hardware address", found.group(0), True
    if KEY.search(line):
        yield "the first line of a private key", "", False
    for host, pattern in TOKENS:
        if pattern.search(line):
            yield f"a text with the shape of a token of {host}", "", False


def rule_private(tree, allowed=None):
    """Nothing private is committed: neither in the text of a file, nor in its name."""
    allowed = ALLOWED if allowed is None else allowed
    listed = {(path, text) for path, text, _ in allowed}
    own = {text for _, text, _ in allowed}
    findings, used = [], set()
    for path in tree.paths():
        lines = [(0, path), *numbered(tree.text(path) or "")]
        for number, line in lines:
            for what, text, shown in private_in(line, path):
                if (path, text) in listed:
                    used.add((path, text))
                elif not (path == OWN and text in own):  # The list itself holds each text that it allows.
                    where = f"{path}:{number}" if number else f"{path}: its name"
                    findings.append((where, f"{what}: {text}" if shown else what))
    for path, text, _ in allowed:
        if (path, text) not in used:
            findings.append((path, f"the list of allowed texts names `{text}` here, and the gate no longer finds it"))
    return findings


# --- the gate `repo`: the code ----------------------------------------------------------


def rule_mod_rs(tree):
    """No file is named `mod.rs`."""
    return [(path, "a file is named `mod.rs`") for path in tree.paths() if PurePosixPath(path).name == "mod.rs"]


def rule_tests_in_test_files(tree):
    """A test stands in a test file."""
    findings = []
    for path in tree.paths(".rs"):
        if is_test_file(path):
            continue
        for number, line in numbered(tree.text(path) or ""):
            if re.search(r"#\s*\[\s*test\s*\]", line):
                findings.append((f"{path}:{number}", "a test stands in a file that is not a test file"))
    return findings


def manifests(tree, findings=None):
    """Reads every manifest: its path, and what it holds."""
    for path in tree.paths():
        if PurePosixPath(path).name != "Cargo.toml":
            continue
        try:
            yield path, tomllib.loads(tree.text(path) or "")
        except tomllib.TOMLDecodeError as error:
            if findings is not None:
                findings.append((path, f"the manifest cannot be read: {error}"))


def rule_lints_inherited(tree):
    """Every crate inherits the lints of the workspace."""
    findings = []
    for path, manifest in manifests(tree, findings):
        lints = manifest.get("lints")
        if "package" in manifest and not (isinstance(lints, dict) and lints.get("workspace") is True):
            findings.append((path, "the crate does not inherit the lints of the workspace: it lacks `[lints] workspace = true`"))
    return findings


def dependencies_of(manifest):
    """Every dependency that a manifest names, of any sort and for any target: its table, its name, its value."""
    sorts = ("dependencies", "dev-dependencies", "build-dependencies")
    tables = [(sort, manifest.get(sort)) for sort in sorts]
    targets = manifest.get("target")
    for target, held in (targets.items() if isinstance(targets, dict) else []):
        if isinstance(held, dict):
            tables += [(f"target.{target}.{sort}", held.get(sort)) for sort in sorts]
    for table, entries in tables:
        if isinstance(entries, dict):
            for name, value in entries.items():
                yield table, name, value


def rule_declared_once(tree):
    """Every dependency is declared once, in the workspace, and a crate inherits it."""
    findings = []
    for path, manifest in manifests(tree):
        if "package" not in manifest:
            continue
        for table, name, value in dependencies_of(manifest):
            if not (isinstance(value, dict) and value.get("workspace") is True):
                findings.append((path, f"the dependency `{name}` of `{table}` does not say `workspace = true`"))
    return findings


def aborts(value):
    """Says whether something read from a TOML file makes a panic end the program at once."""
    if isinstance(value, dict):
        return any((key == "panic" and held == "abort") or aborts(held) for key, held in value.items())
    if isinstance(value, list):
        return any(aborts(held) for held in value)
    return isinstance(value, str) and re.search(r"panic\s*=\s*abort", value) is not None


def rule_panic_caught(tree):
    """A panic can be caught: no manifest and no configuration of Cargo makes it end the program at once."""
    findings = []
    for path in tree.paths():
        if not path.endswith(".toml") and path != ".cargo/config":
            continue
        try:
            held = tomllib.loads(tree.text(path) or "")
        except tomllib.TOMLDecodeError:
            continue
        if aborts(held):
            findings.append((path, "`panic` is set to `abort`: a defect of regn could then end without its sentence"))
    return findings


ATTRIBUTE = re.compile(r"#\s*(!?)\s*\[")


def attribute_at(text, index):
    """Reads an attribute from behind its opening bracket: what it says, and where it ends.

    What it says is given without spaces, and without the texts that it holds in quotes.
    """
    depth, quoted, said = 1, False, []
    while index < len(text) and depth:
        char = text[index]
        if quoted:
            if char == "\\":
                index += 1
            elif char == '"':
                quoted = False
        elif char == '"':
            quoted = True
        elif char == "]" and depth == 1:
            depth = 0
        else:
            depth += (char == "[") - (char == "]")
            if not char.isspace():
                said.append(char)
        index += 1
    return "".join(said), index


def attributes(text):
    """Finds the attributes of a Rust source text: line, whether inner, what it says, where it ends.

    The text is not parsed. An attribute in a comment or in a text is found as well: the
    rules that read attributes are strict, and a false alarm is answered by other words.
    """
    for found in ATTRIBUTE.finditer(text):
        said, end = attribute_at(text, found.end())
        yield text.count("\n", 0, found.start()) + 1, bool(found.group(1)), said, end


def switched(said):
    """The word by which an attribute switches a lint off or expects it: `allow`, `expect`, or None."""
    found = re.search(r"(?<![A-Za-z0-9_])(allow|expect)\(", said)
    return found.group(1) if found else None


def rule_one_attribute(tree):
    """The attribute of test files is where it belongs, and no lint is switched off in passing."""
    findings = []
    for path in tree.paths(".rs"):
        test_file, carried = is_test_file(path), 0
        for line, inner, said, _ in attributes(tree.text(path) or ""):
            word = switched(said)
            if not word:
                continue
            where = f"{path}:{line}"
            if inner and said == TEST_ATTRIBUTE:
                carried += 1
                if not test_file:
                    findings.append((where, "the attribute of test files stands in a file that is not a test file"))
                elif carried > 1:
                    findings.append((where, "the attribute of test files stands twice"))
            elif not inner and said == PROCESS_ATTRIBUTE and not test_file:
                continue  # The rule for the one function that starts a process judges it.
            else:
                findings.append((where, f"an `{word}` of a lint stands here: no source file switches a lint off in passing"))
        if test_file and not carried:
            findings.append((path, "this test file does not hold the attribute of test files"))
    for path in tree.paths():
        if PurePosixPath(path).name in ("clippy.toml", ".clippy.toml") and path != "clippy.toml":
            findings.append((path, "a second configuration of Clippy: the one at the root is the only one"))
    text = tree.text("clippy.toml")
    if text is None:
        findings.append(("clippy.toml", "the file is missing"))
    else:
        try:
            keys = sorted(tomllib.loads(text))
        except tomllib.TOMLDecodeError as error:
            keys = []
            findings.append(("clippy.toml", f"the file cannot be read: {error}"))
        for key in keys:
            if key != "disallowed-methods":
                findings.append(("clippy.toml", f"the key `{key}`: the file holds `disallowed-methods` and nothing else"))
    return findings


def on_a_function(text, end):
    """Says whether the attribute that ends here stands on a function."""
    rest = text[end:]
    while True:
        rest = rest.lstrip()
        found = ATTRIBUTE.match(rest)
        if rest.startswith("//"):
            rest = rest.partition("\n")[2]
        elif found:
            rest = rest[attribute_at(rest, found.end())[1] :]
        else:
            break
    return re.match(r"(?:pub(?:\s*\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?fn\b", rest) is not None


def rule_one_process_function(tree):
    """One function starts a process: the lint for it is switched off once, in one crate, on a function."""
    findings, seen = [], 0
    for path in tree.paths(".rs"):
        if is_test_file(path):
            continue
        text = tree.text(path) or ""
        for line, inner, said, end in attributes(text):
            if inner or said != PROCESS_ATTRIBUTE:
                continue
            where = f"{path}:{line}"
            if not path.startswith(PROCESS_CRATE):
                findings.append((where, "only the one function of `regn-prikk` that starts `prikk` may switch this lint off"))
            elif not on_a_function(text, end):
                findings.append((where, "the attribute does not stand on a function"))
            else:
                seen += 1
                if seen > 1:
                    findings.append((where, "a second function switches the lint off: one function starts a process"))
    return findings


# --- the gate `repo`: the workflows -----------------------------------------------------

LEVELS = {"none": 0, "read": 1, "write": 2}
PLAIN_KEY = re.compile(r"([A-Za-z_][A-Za-z0-9_-]*)\s*:(?:\s+(.*))?$")
QUOTED = r"""(?:"(?:[^"\\]|\\.)*"|'(?:[^']|'')*')"""
FORM = "the gate reads `permissions:` only as a block of lines `name: level`, or as `{}` for none"
SECRET = re.compile(r"secrets\s*[.\[]|github\s*\.\s*token", re.IGNORECASE)
USES = re.compile(r"\s*(?:-\s+)*uses\s*:\s*(.*?)\s*(?:#.*)?$")


def workflows(tree):
    """The workflow files: path, name, text."""
    folder = ".github/workflows/"
    for path in tree.paths():
        if path.startswith(folder):
            yield path, path[len(folder) :], tree.text(path) or ""


def rule_actions_pinned(tree):
    """Every action of a workflow is named by a commit."""
    findings = []
    for path, _, text in workflows(tree):
        for number, line in numbered(text):
            found = USES.match(line)
            if found and not re.fullmatch(r"[^@\s]+@[0-9a-f]{40}", found.group(1).strip("\"'")):
                findings.append((f"{path}:{number}", f"`uses: {found.group(1)}` does not name a commit by its forty characters"))
    return findings


def read_workflow(text):
    """Reads who may do what in a workflow, as far as it can be read with certainty.

    Returns three things. The permissions at the top of the file: None where there are
    none. The jobs, each with its own permissions: None where it has none of its own. And
    what the reader refuses, as (line, what): Python's standard library reads no YAML, so
    this reader knows plain block structure only, and refuses whatever could give a
    permission in a way that it does not see.
    """
    refused = []
    structure = []  # (line, indentation, text) of every line that is structure
    block = None  # Inside a text block: the column of what holds it.
    for number, raw in numbered(text):
        line = raw.rstrip("\r")
        bare = line.strip()
        if not bare:
            continue
        lead = line[: len(line) - len(line.lstrip())]
        if "\t" in lead:
            refused.append((number, "a tab stands in the indentation"))
            continue
        indentation = len(lead)
        if block is not None and indentation > block:
            continue
        block = None
        if bare.startswith("#"):
            continue
        token, offset, dash = bare, 0, None
        while token.startswith("- ") or token == "-":
            dash = indentation + offset
            rest = token[1:].lstrip()
            offset += len(token) - len(rest)
            token = rest
        pair = re.match(r"[^\s:#\"'\[{&*!|>?][^:]*?\s*:(?:\s+(.*))?$", token)
        scalar = (pair.group(1) or "") if pair else token
        if bare in ("---", "...") or bare.startswith(("--- ", "... ")):
            refused.append((number, "the file holds more than one document"))
        elif token == "?" or token.startswith("? "):
            refused.append((number, "a key is written in its long form"))
        elif re.match(QUOTED + r"\s*:", token):
            refused.append((number, "a key stands in quotes"))
        elif re.match(r"<<\s*:", token) or any(
            re.match(r"[&*][A-Za-z0-9_]", part) or (part.startswith("[") and re.search(r"[\[,]\s*[&*][A-Za-z0-9_]", part))
            for part in (token, scalar)
        ):
            refused.append((number, "an anchor, or a reference to one"))
        elif not re.fullmatch(r"permissions\s*:\s*\{\s*\}\s*(?:#.*)?", token) and any(
            part.startswith("{") or (part.startswith("[") and "{" in part.replace("${{", ""))
            for part in (token, scalar)
        ):
            refused.append((number, "a mapping is written in braces"))
        elif scalar[:1] in ('"', "'") and not re.fullmatch(QUOTED + r"\s*(?:#.*)?", scalar):
            refused.append((number, "a text in quotes does not end on its line"))
        elif re.fullmatch(r"[|>][-+0-9]*\s*(?:#.*)?", scalar):
            block = indentation + offset if pair else (indentation if dash is None else dash)
        structure.append((number, indentation, bare))

    top, jobs, read = None, {}, set()
    index = 0
    while index < len(structure):
        number, indentation, bare = structure[index]
        key = PLAIN_KEY.match(bare) if indentation == 0 else None
        if key and key.group(1) == "permissions":
            if top is not None:
                refused.append((number, "`permissions:` stands twice at the top"))
            read.add(number)
            top, index = read_permissions(structure, index, refused)
        elif key and key.group(1) == "jobs":
            if (key.group(2) or "").split("#")[0].strip():
                refused.append((number, "the jobs are not written as a block"))
            index = read_jobs(structure, index + 1, jobs, read, refused)
        else:
            index += 1
    for number, _, bare in structure:
        if number not in read and re.search("permissions", bare, re.IGNORECASE):
            refused.append((number, "`permissions` stands where the gate does not read it"))
    return top, jobs, sorted(set(refused))


def read_permissions(structure, index, refused):
    """Reads one `permissions:` and what stands below it: what it gives, and where the reading goes on."""
    number, indentation, bare = structure[index]
    value = re.sub(r"\s*#.*$", "", bare.split(":", 1)[1]).strip()
    after = index + 1
    while after < len(structure) and structure[after][1] > indentation:
        after += 1
    below = structure[index + 1 : after]
    given = {}
    if re.fullmatch(r"\{\s*\}", value):
        if below:
            refused.append((below[0][0], FORM))
    elif value or not below:
        refused.append((number, FORM))
    else:
        for line, deep, text in below:
            found = re.fullmatch(r"([a-z][a-z-]*)\s*:\s+(none|read|write)\s*(?:#.*)?", text)
            if deep != below[0][1] or not found or found.group(1) in given:
                refused.append((line, FORM))
            else:
                given[found.group(1)] = found.group(2)
    return given, after


def read_jobs(structure, index, jobs, read, refused):
    """Reads the jobs of a workflow, each with its own `permissions:` where it has one."""
    names = structure[index][1] if index < len(structure) else 0
    while index < len(structure) and structure[index][1] > 0:
        number, indentation, bare = structure[index]
        name = re.fullmatch(r"([A-Za-z_][A-Za-z0-9_-]*)\s*:\s*(?:#.*)?", bare)
        index += 1
        if indentation != names or not name or name.group(1) in jobs:
            refused.append((number, "a job that the gate cannot read"))
            continue
        job = name.group(1)
        jobs[job] = None
        keys = structure[index][1] if index < len(structure) else 0
        while index < len(structure) and structure[index][1] > names:
            line, deep, text = structure[index]
            key = PLAIN_KEY.match(text) if deep == keys else None
            if deep < keys:
                refused.append((line, "the indentation of a job cannot be read"))
                index += 1
            elif key and key.group(1) == "permissions":
                if jobs[job] is not None:
                    refused.append((line, "`permissions:` stands twice in a job"))
                read.add(line)
                jobs[job], index = read_permissions(structure, index, refused)
            else:
                index += 1
    return index


def rule_workflows(tree, allowed=None):
    """A workflow may do what the list gives it, and nothing more."""
    allowed = WORKFLOWS if allowed is None else allowed
    findings = []
    for path, name, text in workflows(tree):
        for number, line in numbered(text):
            if SECRET.search(line):
                findings.append((f"{path}:{number}", "a secret is used, or the token of the run: no workflow of regn uses one"))
        if name not in allowed:
            findings.append((path, "the list of what a workflow may do does not name this file"))
            continue
        top, jobs, refused = read_workflow(text)
        findings += [(f"{path}:{number}", what) for number, what in refused]
        if refused:
            continue  # What cannot be read is not judged.
        if top is None:
            findings.append((path, "the workflow has no `permissions:` at its top"))
        if not jobs:
            findings.append((path, "the gate finds no job in this workflow"))
        for job, own in jobs.items():
            may = allowed[name].get(job, allowed[name].get("*"))
            if may is None:
                findings.append((path, f"the list of what a workflow may do does not name the job `{job}`"))
                continue
            for permission, level in (top or {}).items():
                if LEVELS[level] > LEVELS[may.get(permission, "none")]:
                    findings.append((path, f"the top of the file gives `{permission}: {level}`, which is more than the job `{job}` may have"))
            for permission, level in (own or {}).items():
                if LEVELS[level] > LEVELS[may.get(permission, "none")]:
                    findings.append((path, f"the job `{job}` has `{permission}: {level}`, which the list does not give it"))
    return findings


# --- the gate `repo` --------------------------------------------------------------------


def rule_tags(tags):
    """A tag is a bare version."""
    return [
        (f"the tag `{tag}`", "it is not a bare version: three numbers with dots between them")
        for tag in sorted(tags)
        if not re.fullmatch(r"\d+\.\d+\.\d+", tag)
    ]


def tags_of(root):
    """The tags of a repository."""
    done = subprocess.run(
        ["git", "-C", str(root), "tag", "--list"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        encoding="utf-8",
        errors="replace",
    )
    if done.returncode != 0:
        raise Failed("Git cannot list the tags of this directory")
    return done.stdout.split()


# Each rule of RFC 001, section 7.7, is one function that returns what it found. The rule
# for tags reads no file, and is called by the gate itself.
RULES = [
    rule_private,
    rule_mod_rs,
    rule_tests_in_test_files,
    rule_lints_inherited,
    rule_one_attribute,
    rule_panic_caught,
    rule_one_process_function,
    rule_actions_pinned,
    rule_workflows,
    rule_declared_once,
]


def gate_repo(run):
    """the rules of the repository hold"""
    tree = Tree.of(run.root)
    for rule in RULES:
        for where, what in rule(tree):
            run.finding(where, what)
    for where, what in rule_tags(tags_of(run.root)):
        run.finding(where, what)
    run.say(f"repo: {len(tree.files)} files read, {len(RULES) + 1} rules")
    return True


# --- the gate `book` --------------------------------------------------------------------


class Page(html.parser.HTMLParser):
    """What a built page holds for the check: its ids, its references, and its base address."""

    def __init__(self, text):
        super().__init__(convert_charrefs=True)
        self.ids, self.references, self.base = set(), [], None
        self.feed(text)
        self.close()

    def handle_starttag(self, tag, attrs):
        named = dict(attrs)
        if named.get("id"):
            self.ids.add(named["id"])
        if tag == "a" and named.get("name"):
            self.ids.add(named["name"])
        if tag == "base":
            self.base = named.get("href")
            return
        for key in ("href", "src"):
            if named.get(key) is not None:
                self.references.append(named[key])
        if tag == "meta" and (named.get("http-equiv") or "").lower() == "refresh":
            found = re.search(r"url\s*=\s*(.+)", named.get("content") or "", re.IGNORECASE)
            if found:
                self.references.append(found.group(1).strip().strip("'\""))


def site_of(root, book):
    """Puts the site together as the workflow does: every address of the site, and its file.

    The page of docs/landing/ is at the root, the book is under docs/, and the book's page
    for "not found" is the site's.
    """
    site = {}
    landing = root / "docs" / "landing"
    for folder, prefix in ((landing, "/"), (book, "/docs/")):
        if folder.is_dir():
            for path in sorted(folder.rglob("*")):
                if path.is_file():
                    site[prefix + path.relative_to(folder).as_posix()] = path
    if (book / "404.html").is_file():
        site["/404.html"] = book / "404.html"
    return site


def aim_of(address, page, reference, files):
    """Where a reference of a page leads in the site: the address of a file, and the place in it."""
    joined = urllib.parse.urlsplit(urllib.parse.urljoin("http://site" + (page.base or address), reference))
    aim = urllib.parse.unquote(joined.path)
    if aim.endswith("/"):
        aim += "index.html"
    elif aim not in files and aim + "/index.html" in files:
        aim += "/index.html"
    return aim, urllib.parse.unquote(joined.fragment)


def check_site(pages, files):
    """Reads every reference of every built page. Returns what it found, and how many references it read.

    `pages` gives each address of a page what the page holds, and `files` is every address
    of the site.
    """
    findings, read, into_the_book = [], 0, False
    for address in sorted(pages):
        page = pages[address]
        made_by_mdbook = PurePosixPath(address).name in ("404.html", "print.html")
        for reference in page.references:
            if re.match(r"[A-Za-z][A-Za-z0-9+.-]*:", reference) or reference.startswith("//"):
                continue
            read += 1
            if reference.startswith("/"):
                findings.append((address, f"`{reference}` starts at the root of the host, and the site does not live there"))
                continue
            aim, place = aim_of(address, page, reference, files)
            if address.startswith("/docs/") and not aim.startswith("/docs/"):
                findings.append((address, f"`{reference}` leads out of the book"))
            elif aim not in files:
                findings.append((address, f"`{reference}` leads nowhere"))
            elif place and not made_by_mdbook and aim in pages and place not in pages[aim].ids:
                findings.append((address, f"`{reference}` names a place that the page does not hold"))
            elif address == "/index.html" and aim.startswith("/docs/"):
                into_the_book = True
    if "/index.html" not in pages:
        findings.append(("/index.html", "the site has no page at its root"))
    elif not into_the_book:
        findings.append(("/index.html", "the page at the root of the site does not lead into the book"))
    return findings, read


def check_pages(tree, files):
    """Every Markdown file of the book's folder is a page of the book."""
    findings = []
    for path in tree.paths(".md"):
        if not path.startswith("docs/src/") or path == "docs/src/SUMMARY.md":
            continue
        page = PurePosixPath(path[len("docs/src/") :])
        built = page.with_name("index.html") if page.name == "README.md" else page.with_suffix(".html")
        if "/docs/" + built.as_posix() not in files:
            findings.append((path, "`SUMMARY.md` does not name this page: nobody can read it in the book"))
    return findings


INLINE_LINK = re.compile(r"\[[^\]]*\]\(\s*<?([^)\s>]+)>?[^)]*\)")
LINK_DEFINITION = re.compile(r" {0,3}\[(?!\^)[^\]]+\]:\s*<?([^\s>]+)>?")


def links_of(text):
    """The links of a Markdown text: line, and where the link leads. Code is not read."""
    fenced = False
    for number, line in numbered(text):
        if line.lstrip().startswith(("```", "~~~")):
            fenced = not fenced
            continue
        if fenced:
            continue
        line = re.sub(r"`[^`]*`", "", line)
        for found in INLINE_LINK.finditer(line):
            yield number, found.group(1)
        found = LINK_DEFINITION.match(line)
        if found:
            yield number, found.group(1)


def check_markdown(tree):
    """Reads the links of every Markdown file outside the book: a relative link leads to a file.

    Returns what it found, and how many links it read.
    """
    findings, read = [], 0
    for path in tree.paths(".md"):
        if path.startswith("docs/src/"):
            continue
        folder = PurePosixPath(path).parent
        for number, target in links_of(tree.text(path) or ""):
            if re.match(r"[A-Za-z][A-Za-z0-9+.-]*:", target) or target.startswith("#"):
                continue
            read += 1
            aim = posixpath.normpath((folder / urllib.parse.unquote(re.split(r"[#?]", target)[0])).as_posix())
            if aim == ".." or aim.startswith(("../", "/")):
                findings.append((f"{path}:{number}", f"`{target}` leads out of the repository"))
            elif aim != "." and not tree.holds(aim):
                findings.append((f"{path}:{number}", f"`{target}` leads to no file of the repository"))
    return findings, read


def gate_book(run):
    """the book builds without a warning, and no link of the site or of a page beside it leads nowhere"""
    need_tool(run, "mdbook")
    book = run.root / "target" / "book"
    argv = ["mdbook", "build", "docs", "--dest-dir", str(book)]
    run.say("$ " + shlex.join(argv))
    # mdBook writes this address into its page for "not found", as the base of that page's
    # links. The site of the check has the book at docs/ below its root.
    code, text = run.output(argv, env=dict(os.environ, MDBOOK_OUTPUT__HTML__SITE_URL="/docs/"))
    run.say(text.rstrip())
    if code != 0:
        raise Failed("mdBook did not build the book")
    for line in text.splitlines():
        if re.search(r"\b(?:WARN|ERROR)\b", line):
            run.finding("mdBook", f"it printed a warning or an error: {line.strip()}")

    site = site_of(run.root, book)
    pages = {
        address: Page(path.read_text(encoding="utf-8", errors="replace"))
        for address, path in site.items()
        if address.endswith(".html")
    }
    findings, references = check_site(pages, set(site))
    tree = Tree.of(run.root)
    beside, links = check_markdown(tree)
    for where, what in [*findings, *check_pages(tree, set(site)), *beside]:
        run.finding(where, what)
    run.say(f"book: {len(pages)} pages with {references} references; {links} links in the Markdown files outside the book")
    return True


# --- the gate `rfcs` --------------------------------------------------------------------

# The folders of the RFC lifecycle policy, and how the status of an RFC in each begins.
STATES = {
    "proposed": ("Proposed",),
    "accepted": ("Accepted",),
    "done": ("Implemented",),
    "archive": ("Withdrawn", "Superseded"),
}


def check_rfcs(tree):
    """What the RFC lifecycle policy names as invariants: RFC 001, section 7.8."""
    findings, numbers, stems, present = [], {}, set(), set()
    for path in tree.paths():
        parts = PurePosixPath(path).parts
        if len(parts) < 3 or parts[0] != "rfcs" or parts[1] not in STATES or parts[2:] == (".gitkeep",):
            continue
        name = "/".join(parts[2:])
        found = re.fullmatch(r"(\d{3})-[a-z0-9]+(?:-[a-z0-9]+)*\.md", name)
        if not found:
            findings.append((path, "the name is not of the form `NNN-slug.md`"))
            continue
        present.add(path)
        stems.add(name[: -len(".md")])
        numbers.setdefault(found.group(1), []).append(path)
        status = re.search(r"^\*\*Status\.\*\*[ \t]*(.*)$", tree.text(path) or "", re.MULTILINE)
        words = STATES[parts[1]]
        if not status:
            findings.append((path, "the file has no line `**Status.**`"))
        elif not status.group(1).startswith(words):
            findings.append((path, f"the status `{status.group(1).strip()}` does not match the folder `{parts[1]}/`: there it begins with {' or '.join(words)}"))
    for number, paths in sorted(numbers.items()):
        for path in paths[1:]:
            findings.append((path, f"the number {number} appears twice: {paths[0]} has it as well"))

    listed = set()
    for _, target in links_of(tree.text("rfcs/README.md") or ""):
        found = re.fullmatch(r"(?:\./)?((?:" + "|".join(STATES) + r")/[^#?]+\.md)(?:[#?].*)?", target)
        if found:
            listed.add("rfcs/" + found.group(1))
    for path in sorted(present - listed):
        findings.append((path, "`rfcs/README.md` does not list this RFC at its path"))
    for path in sorted(listed - present):
        findings.append(("rfcs/README.md", f"it names `{path[len('rfcs/'):]}`, which does not exist"))

    seen = set()
    for path in tree.paths():
        parts = PurePosixPath(path).parts
        if len(parts) < 4 or parts[:2] != ("rfcs", "handoffs"):
            continue
        folder = f"rfcs/handoffs/{parts[2]}/"
        if parts[2] not in stems and folder not in seen:
            findings.append((folder, "this folder of a handoff belongs to no RFC"))
        if len(parts) > 4 and parts[3] in STATES and folder + parts[3] not in seen:
            findings.append((f"{folder}{parts[3]}/", "a handoff holds no folder of a state: its state is its RFC's"))
        seen |= {folder, folder + parts[3]}
    return findings


def gate_rfcs(run):
    """the RFC folder follows its policy"""
    tree = Tree.of(run.root)
    for where, what in check_rfcs(tree):
        run.finding(where, what)
    run.say(f"rfcs: {sum(1 for path in tree.paths('.md') if path.startswith('rfcs/'))} Markdown files read")
    return True


# --- the proof --------------------------------------------------------------------------


def gate_proof(run):
    """every gate fails on each of its planted faults and names it"""
    started = time.monotonic()
    passed = run.command([sys.executable, "-B", "-m", "unittest", "discover", "-s", "tools/tests"]) == 0

    fixtures = run.root / "tools" / "fixtures"
    wanted = expected_cases(run.root)
    found = {}
    if fixtures.is_dir():
        for gate in sorted(entry for entry in fixtures.iterdir() if entry.is_dir()):
            found[gate.name] = {case.name for case in gate.iterdir() if case.is_dir()}
    for gate in sorted(set(wanted) | set(found)):
        for case in sorted(wanted.get(gate, set()) - found.get(gate, set())):
            run.finding(f"{gate}/{case}", "this planted fault must exist, and does not")
        for case in sorted(found.get(gate, set()) - wanted.get(gate, set())):
            if gate == "lint":
                run.finding(f"{gate}/{case}", "the workspace's manifest holds no lint of this name")
            else:
                run.finding(f"{gate}/{case}", "the script does not know this planted fault")

    for gate in sorted(found):
        if gate not in wanted:
            continue
        for case in sorted(found[gate] & wanted[gate]):
            began = time.monotonic()
            reason = prove(run.root, gate, fixtures / gate / case)
            seconds = time.monotonic() - began
            if reason is None:
                run.say(f"proof: {gate}/{case}: proven ({seconds:.1f} s)")
            else:
                run.finding(f"{gate}/{case}", f"NOT PROVEN: {reason}")
    run.say(f"proof: {time.monotonic() - started:.0f} s in all")
    return passed


def expected_cases(root):
    """The planted faults that must exist: those of CASES, and one for each lint."""
    wanted = {gate: set(cases) for gate, cases in CASES.items()}
    lints = workspace_manifest(root).get("workspace", {}).get("lints", {})
    wanted["lint"] = {name.replace("_", "-") for group in lints.values() for name in group}
    return wanted


def prove(root, gate, case):
    """Runs a gate on a copy of the repository with one planted fault.

    Returns None when the gate failed and named the fault, and otherwise the reason why the
    fault proves nothing. A copy that proved its case is removed; another one stays.
    """
    try:
        expect = (case / "expect").read_text(encoding="utf-8").strip()
    except OSError:
        return "the case has no file `expect`"
    if not expect:
        return "the file `expect` is empty"

    copy = root / "target" / "proof" / gate / case.name
    remove_copy(root, copy)
    try:
        copy_repository(root, copy)
        plant(case, copy)
    except subprocess.CalledProcessError as error:
        said = (error.stdout or b"").decode("utf-8", errors="replace").strip()
        return f"the case could not be planted: `{shlex.join(error.cmd)}` failed. {said}"
    except OSError as error:
        return f"the case could not be planted: {error}"

    env = dict(os.environ, CARGO_TERM_COLOR="never", NO_COLOR="1", CARGO_TARGET_DIR=str(copy / "target"))
    done = subprocess.run(
        [sys.executable, "-B", str(SCRIPT), gate, "--root", str(copy)],
        env=env,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        encoding="utf-8",
        errors="replace",
    )
    lines = [line for line in done.stdout.splitlines() if line.strip()]
    last = lines[-1] if lines else ""
    kept = f"The copy stays at {copy.relative_to(root).as_posix()}"
    if done.returncode == 0 or last.startswith(f"gate {gate}: PASSED"):
        return f"the gate passed. {kept}"
    if done.returncode != 1 or not last.startswith(f"gate {gate}: FAILED"):
        return f"the gate ended with exit code {done.returncode} and the last line `{last}`. {kept}"
    if expect not in done.stdout:
        tail = "\n".join("    " + line for line in lines[-12:])
        return f"the gate failed without the words `{expect}`. {kept}. Its last lines:\n{tail}"
    remove_copy(root, copy)
    return None


def copy_repository(root, copy):
    """Copies what Git tracks, and what it neither tracks nor ignores, and makes it a repository."""
    listed = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        check=True,
        stdout=subprocess.PIPE,
    ).stdout
    copy.mkdir(parents=True)
    for raw in listed.split(b"\0"):
        if not raw:
            continue
        relative = raw.decode("utf-8")
        source = root / relative
        if not source.is_file():
            continue
        target = copy / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
    git(copy, "-c", "init.defaultBranch=main", "init", "-q")


def plant(case, copy):
    """Plants one case in a copy of the repository."""
    add = case / "add"
    if add.is_dir():
        for source in sorted(path for path in add.rglob("*") if path.is_file()):
            target = copy / source.relative_to(add)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)
    append = case / "append"
    if append.is_dir():
        for source in sorted(path for path in append.rglob("*") if path.is_file()):
            target = copy / source.relative_to(append)
            before = target.read_text(encoding="utf-8")
            if before and not before.endswith("\n"):
                before += "\n"
            target.write_text(before + source.read_text(encoding="utf-8"), encoding="utf-8")
    if (case / "relock").is_file():
        subprocess.run(
            ["cargo", "generate-lockfile", "--offline"],
            cwd=copy,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
    git(copy, "add", "-A")
    tags = case / "tags"
    if tags.is_file():
        made = subprocess.run(
            ["git", "-C", str(copy), "hash-object", "-w", "--stdin"],
            input=b"planted\n",
            check=True,
            stdout=subprocess.PIPE,
        )
        for name in tags.read_text(encoding="utf-8").split():
            # The name is written as Git keeps it, so that no setting of the person who runs
            # the proof, such as one that signs every tag, has a say in a copy.
            git(copy, "update-ref", f"refs/tags/{name}", made.stdout.decode("ascii").strip())


def git(directory, *arguments):
    """Runs Git in a directory, quietly, and fails loudly."""
    subprocess.run(
        ["git", "-C", str(directory), *arguments],
        check=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )


def remove_copy(root, copy):
    """Removes a copy of the repository, and nothing that is not one."""
    proofs = (root / "target" / "proof").resolve()
    resolved = copy.resolve()
    if proofs not in resolved.parents:
        raise Failed(f"{copy} is not a copy that the proof made")
    if not resolved.exists():
        return

    def writable(function, path, _):
        # Git writes its objects read-only, and Windows does not remove such a file.
        os.chmod(path, stat.S_IWRITE)
        function(path)

    if sys.version_info >= (3, 12):
        shutil.rmtree(resolved, onexc=writable)
    else:
        shutil.rmtree(resolved, onerror=writable)


# --- the gates that run others ----------------------------------------------------------

# The gates of `all`, in their order: every gate that checks something of its own.
SEQUENCE = ["fmt", "lint", "test", "msrv", "doc", "deps", "layers", "repo", "book", "rfcs", "proof"]



def gate_all(run):
    """every gate from fmt to proof; it goes on after a failure"""
    results = [(name, run_gate(name, run.root)) for name in SEQUENCE]
    return summary(run, results)


def summary(run, results):
    """Prints one line for each gate that was run, and says whether all of them passed."""
    run.say(f"== gate {run.name}: what was run")
    for name, passed in results:
        run.say(f"{run.name}: {name}: {'PASSED' if passed else 'FAILED'}")
    return all(passed for _, passed in results)


def touches_everything(path):
    """Says whether a change of this file can change the result for every crate."""
    return (
        PurePosixPath(path).name == "Cargo.toml"
        or path in ("Cargo.lock", "rust-toolchain.toml", "clippy.toml", "deny.toml")
        or path.startswith(("tools/", ".github/", ".cargo/"))
    )


def touched_crates(changed, packages):
    """The crates that a change touches: those that hold a changed file, and those that depend on them.

    `packages` gives each crate of the workspace its name, its folder, and the names of
    what it depends on.
    """
    touched = set()
    for path in changed:
        owners = [(len(folder), name) for name, folder, _ in packages if folder in ("", ".") or path.startswith(folder + "/")]
        if owners:
            touched.add(max(owners)[1])
    grown = True
    while grown:
        grown = False
        for name, _, needs in packages:
            if name not in touched and touched & set(needs):
                touched.add(name)
                grown = True
    return touched


def plan_prepush(changed, packages):
    """Decides what `prepush` runs, from the files that differ from the remote `main`.

    `changed` is None where the difference cannot be found. Returns three things: the
    crates to lint and to test, which is None for the whole workspace; whether the book is
    checked; and the lines that say what was decided, and why.
    """
    if changed is None:
        return None, True, ["the difference to the remote `main` cannot be found: everything is checked"]
    why = [f"{len(changed)} files differ from the remote `main`"]
    cause = next((path for path in changed if touches_everything(path)), None)
    if cause is not None:
        crates = None
        why.append(f"lint, test, proof: the whole workspace, because `{cause}` changed")
    else:
        crates = touched_crates(changed, packages)
        why.append("lint, test: " + (", ".join(sorted(crates)) if crates else "not run, because the change touches no crate"))
        why.append("proof: not run, because the whole workspace is not checked")
    page = next((path for path in changed if path.endswith(".md") or path.startswith("docs/")), None)
    why.append(f"book: because `{page}` changed" if page else "book: not run, because no Markdown file and nothing under `docs/` changed")
    return crates, page is not None, why


def guard_wanted(environment):
    """Says whether `prepush` runs its heavy steps through the guard: RFC 001, section 7.10.

    Not inside a guarded run, which would wait for its own lock; and not in CI, where the
    rules for a developer's machine do not apply.
    """
    return not environment.get(heavy.MARK) and not environment.get("CI")


def changed_files(root):
    """The files that differ between the remote `main` and the commit that is checked out.

    None where that cannot be found.
    """
    done = subprocess.run(
        ["git", "-C", str(root), "diff", "--name-only", "-z", "origin/main", "HEAD"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    if done.returncode != 0:
        return None
    return [raw.decode("utf-8", errors="replace") for raw in done.stdout.split(b"\0") if raw]


def packages_of(run):
    """The crates of the workspace: name, folder, and the names of what each depends on."""
    code, text = run.output(["cargo", "metadata", "--no-deps", "--format-version", "1"])
    if code != 0:
        run.say(text)
        raise Failed("`cargo metadata` failed")
    metadata = json.loads(text)
    root = Path(metadata["workspace_root"])
    return [
        (
            package["name"],
            Path(package["manifest_path"]).parent.relative_to(root).as_posix(),
            [dependency["name"] for dependency in package["dependencies"]],
        )
        for package in metadata["packages"]
    ]


def gate_prepush(run):
    """what a developer runs before a push: the gates that the change touches"""
    changes = subprocess.run(
        ["git", "-C", str(run.root), "status", "--porcelain"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        encoding="utf-8",
        errors="replace",
    )
    if changes.returncode != 0:
        raise Failed("Git cannot say what has changed in this directory")
    if changes.stdout.strip():
        lines = changes.stdout.rstrip().splitlines()
        for line in lines[:10]:
            run.say(f"    {line}")
        if len(lines) > 10:
            run.say(f"    and {len(lines) - 10} more")
        raise Failed("the working tree holds changes that are not committed: what would be pushed is not what was checked")

    changed = changed_files(run.root)
    everything = changed is None or any(touches_everything(path) for path in changed)
    crates, book, why = plan_prepush(changed, [] if everything else packages_of(run))
    session = None
    if guard_wanted(os.environ):
        try:
            session = heavy.Session(lambda sentence: run.say(f"heavy: {sentence}"))
        except heavy.Refused as refusal:
            raise Failed(f"the guard for heavy runs does not start: {refusal}") from None
    why.append("the steps that build run through the guard" if session else "the steps that build run without the guard")
    for line in why:
        run.say(f"prepush: {line}")

    # One session for the whole of it: one lock, one wait for the machine, and one cost.
    with session or nullcontext():
        results = [("fmt", run_gate("fmt", run.root))]
        if crates is None or crates:
            results.append(("lint", run_gate("lint", run.root, session=session, crates=crates)))
            results.append(("test", run_gate("test", run.root, session=session, crates=crates)))
        results.append(("repo", run_gate("repo", run.root)))
        results.append(("rfcs", run_gate("rfcs", run.root)))
        if book:
            results.append(("book", run_gate("book", run.root)))
        if crates is None and session:
            # The proof is one guarded run. Its many small runs find the mark of the guard,
            # and are not guarded a second time.
            proof = [sys.executable, "-B", str(SCRIPT), "proof", "--root", str(run.root)]
            results.append(("proof", run.command(proof, heavy_step=True) == 0))
        elif crates is None:
            results.append(("proof", run_gate("proof", run.root)))
        if session:
            run.say(f"heavy: {session.cost()}")
    return summary(run, results)


# --- running a gate ---------------------------------------------------------------------

GATES = {
    "fmt": gate_fmt,
    "lint": gate_lint,
    "test": gate_test,
    "msrv": gate_msrv,
    "doc": gate_doc,
    "deps": gate_deps,
    "layers": gate_layers,
    "repo": gate_repo,
    "book": gate_book,
    "rfcs": gate_rfcs,
    "proof": gate_proof,
    "prepush": gate_prepush,
    "all": gate_all,
}


def state_of(root):
    """Says which commit a root is at, and whether its working tree is clean."""
    try:
        commit = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "--verify", "--quiet", "HEAD"],
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            encoding="ascii",
        )
        if commit.returncode != 0 or not commit.stdout.strip():
            return "no commit"
        changes = subprocess.run(
            ["git", "-C", str(root), "status", "--porcelain"],
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        )
    except OSError:
        return "no commit"
    tree = "clean tree" if changes.returncode == 0 and not changes.stdout.strip() else "tree with changes"
    return f"commit {commit.stdout.strip()[:12]}, {tree}"


def last_line(name, passed, state):
    """The last line of every run of a gate."""
    return f"gate {name}: {'PASSED' if passed else 'FAILED'} ({state})"


def run_gate(name, root, session=None, **options):
    """Runs one gate, prints its last line, and says whether it passed."""
    run = Run(name, root, session)
    run.say(f"== gate {name}")
    try:
        passed = bool(GATES[name](run, **options)) and run.findings == 0
    except Failed as failure:
        run.say(f"{name}: {failure}")
        passed = False
    except Exception:  # A gate never ends without its last line.
        run.say(f"{name}: the script itself failed:")
        run.say(traceback.format_exc().rstrip())
        passed = False
    run.say(last_line(name, passed, state_of(root)))
    return passed


def usage():
    print("usage: python3 -B tools/gate.py NAME [--root DIRECTORY]")
    print()
    print("The gates:")
    for name, gate in GATES.items():
        print(f"  {name:<8} {gate.__doc__}")
    return 2


def main(arguments):
    root = REPOSITORY
    names = []
    rest = list(arguments)
    while rest:
        argument = rest.pop(0)
        if argument == "--root":
            if not rest:
                return usage()
            root = Path(rest.pop(0)).resolve()
        else:
            names.append(argument)
    if len(names) != 1 or names[0] not in GATES or not root.is_dir():
        return usage()
    return 0 if run_gate(names[0], root) else 1


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="backslashreplace")  # No character ends a gate for want of an encoding.
    try:
        code = main(sys.argv[1:])
    except (KeyboardInterrupt, Interrupted) as interrupt:
        # No last line: an interrupted gate has neither passed nor failed. The script ends
        # as an interrupted program does, so that what started it stops as well.
        print("gate: interrupted. Nothing is said about the gate.", flush=True)
        heavy.end_by(getattr(interrupt, "number", signal.SIGINT))
    sys.exit(code)
