#!/usr/bin/env python3
"""The gates of regn.

    python3 -B tools/gate.py NAME [--root DIRECTORY]

A gate holds one rule of the project. Its last line says PASSED or FAILED, and its exit code
is 0 or 1. A gate that lacks a tool, or finds it in another version than tools/versions
names, fails and says which tool: it never skips. A run that is interrupted says neither,
and ends as an interrupted program.

With --root a gate reads that directory in place of the repository. The gate `proof` uses
it to run a gate on a copy of the repository with one planted fault.

The design is RFC 001 (rfcs/done/001-the-ground.md), sections 6.2 and 7.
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

# What each workflow may do. Source: RFC 001, section 7.9. A workflow file that this list
# does not name fails the gate, and so does whatever a file does beyond its entry.
#   on        the events that start it: these, and no other
#   actions   the actions that it may use, each at the commit that ACTIONS names
#   jobs      what each job may do with the token of the run; `*` stands for every job
WORKFLOWS = {
    "ci.yml": {
        "on": {"push", "pull_request"},
        "actions": {"actions/checkout"},
        "jobs": {"*": {"contents": "read"}},
    },
    "docs.yml": {
        "on": {"push", "workflow_dispatch"},
        "actions": {"actions/checkout", "actions/configure-pages", "actions/upload-pages-artifact", "actions/deploy-pages"},
        "jobs": {
            "build": {"contents": "read", "pages": "read"},
            "deploy": {"pages": "write", "id-token": "write"},
        },
    },
}

# The commit of each action: one for the whole repository. Moving an action is one change of
# this list and of every workflow that uses the action. Whoever reviews it compares the commit
# with the release in the action's own repository: the host also finds a commit of a fork
# under the action's name, and no gate can tell the two apart.
ACTIONS = {
    "actions/checkout": "3d3c42e5aac5ba805825da76410c181273ba90b1",  # v7.0.1
    "actions/configure-pages": "45bfe0192ca1faeb007ade9deae92b16b8254a0d",  # v6.0.0
    "actions/upload-pages-artifact": "184611a949513b20f61dfa428290541c8711cfdf",  # v5.0.1
    "actions/deploy-pages": "368f82528645a54fb793d4d04e342629a3f51346",  # v5.0.1
}

# What an expression of a workflow may read: RFC 001, section 7.9. Neither list holds a
# secret, the token of the run, or anything that somebody outside the project writes. A
# script reads the matrix alone: what stands in a script is run as it is, and the matrix
# holds plain texts of the file.
READABLE = {
    "anywhere": [r"matrix\.[a-z][a-z0-9_]*"],
    "outside scripts": [r"github\.ref", r"github\.ref_type", r"runner\.temp", r"steps\.[a-z][a-z0-9_-]*\.outputs\.[a-z][a-z0-9_]*"],
}

# What `deny.toml` holds: RFC 001, section 7.11. The list of licences is the one part that
# grows, by decision, and is not written here. Anything else in the file is an exception
# to the policy, and fails the gate `deps`.
DENY = {
    "graph": {"all-features": True},
    "advisories": {"ignore": [], "yanked": "deny"},
    "licenses": {"unused-allowed-license": "allow"},
    "bans": {"multiple-versions": "deny", "wildcards": "deny", "allow-wildcard-paths": True},
    "sources": {"unknown-registry": "deny", "unknown-git": "deny"},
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

# The attributes that a source file may hold beside those two: RFC 001, section 7.3. Each is
# compared as the two above are, and a text in quotes is compared as `""`. An attribute can
# set the level of a lint, leave code out of a build, or stand for a macro that writes code,
# so the gate holds a list of them, and not a list of the ones that it fears.
DERIVED = "(?:Clone|Copy|Debug|Default|PartialEq|Eq|PartialOrd|Ord|Hash)"
ATTRIBUTES = re.compile(
    r'cfg\(test\)|test|must_use(?:="")?|doc=""|non_exhaustive|default'
    rf"|derive\({DERIVED}(?:,{DERIVED})*,?\)"
)
# A test file may also leave a test out of a build: a test of what one system does runs there alone.
ATTRIBUTES_OF_TESTS = re.compile(r'cfg\(.*\)|should_panic(?:\(expected=""\))?')
LINT_LEVELS = ("allow", "expect", "warn", "deny", "forbid")
# The attributes of the standard library that are macros. Under another name, which a `use`
# can give one of them, such an attribute would stand in a file as one of the list.
ATTRIBUTE_MACROS = ("test", "derive", "global_allocator")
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
    # A second place where a lint must fire: a public item of a library (RFC 002, section 12).
    "lint": {"missing-docs-in-a-library"},
    "fmt": {"a-line-that-is-not-formatted"},
    "test": {"a-test-that-fails"},
    "msrv": {"a-call-newer-than-the-lowest-version"},
    "doc": {"a-link-that-leads-nowhere"},
    "deps": {"a-licence-that-is-not-allowed", "a-tool-in-another-version", "an-exception-in-the-policy-file", "a-file-of-exceptions"},
    "layers": {"a-dependency-that-its-row-forbids", "a-crate-that-the-table-does-not-name", "a-crate-that-lies-elsewhere"},
    "repo": {
        "a-lint-that-is-made-a-warning",
        "an-attribute-that-the-list-does-not-name",
        "an-attribute-under-another-name",
        "a-tag-that-is-not-the-version-of-its-commit",
        "a-first-page-that-names-no-version",
        "a-list-in-a-list",
        "a-home-directory-path",
        "a-private-thing-in-a-file-name",
        "the-name-of-the-private-folder",
        "an-e-mail-address",
        "an-ipv4-address",
        "an-ipv6-address",
        "a-hardware-address",
        "the-first-line-of-a-key",
        "a-file-that-is-not-text",
        "a-file-named-mod-rs",
        "a-test-outside-a-test-file",
        "a-test-file-that-is-shipped",
        "a-crate-that-the-workspace-does-not-name",
        "a-crate-that-does-not-inherit-the-lints",
        "a-test-file-without-the-attribute",
        "the-attribute-in-another-file",
        "another-allow",
        "an-allow-behind-a-comment",
        "an-expect",
        "a-cfg-in-shipped-code",
        "an-include",
        "a-second-key-in-clippy-toml",
        "a-second-configuration-of-clippy",
        "a-profile-that-aborts",
        "a-folder-of-cargo",
        "an-allow-outside-the-one-crate",
        "a-second-allow-inside-the-one-crate",
        "the-attribute-not-on-a-function",
        "an-action-that-is-not-pinned",
        "an-action-that-the-list-does-not-name",
        "an-event-that-the-list-does-not-name",
        "an-expression-that-reads-more",
        "an-expression-in-a-script",
        "a-step-that-may-fail",
        "a-line-that-ends-in-another-way",
        "a-workflow-that-the-list-does-not-name",
        "a-workflow-without-permissions-at-its-top",
        "a-permission-that-the-list-does-not-give",
        "a-job-that-the-list-does-not-name",
        "permissions-that-the-gate-cannot-read",
        "a-secret",
        "the-token-of-the-run",
        "a-tag-with-a-prefix",
        "a-dependency-that-is-not-declared-once",
        "a-byte-order-mark",
        "a-macro-in-shipped-code",
        "an-include-under-another-name",
        "a-variable-in-place-of-an-attribute",
        "a-program-named-tests",
        "a-manifest-under-the-old-name-of-its-table",
        "a-build-script",
        "a-manifest-outside-the-crates",
        "a-path-that-is-no-crate",
        "a-file-of-exceptions",
        "an-anchor",
        "a-script-that-goes-on-in-the-next-line",
        "a-condition-in-quotes",
        "an-escape-in-double-quotes",
        "an-action-at-another-commit",
        "an-expression-in-the-matrix",
        "an-expression-in-the-shell",
        "a-key-in-another-case",
        "a-space-of-another-kind",
    },
    "book": {
        "a-link-to-a-page-that-does-not-exist",
        "a-link-to-a-page-named-readme",
        "a-tag-that-is-never-closed",
        "a-link-out-of-the-book",
        "a-root-page-that-leads-nowhere",
        "a-page-that-the-summary-does-not-name",
        "a-link-outside-the-book-that-leads-nowhere",
        "a-block-of-code-that-the-gate-cannot-read",
    },
    "rfcs": {
        "a-form-of-markdown-that-the-gate-does-not-read",
        "a-name-of-another-form",
        "a-status-that-does-not-match-its-folder",
        "a-number-twice",
        "an-rfc-that-the-index-does-not-list",
        "a-path-in-the-index-that-does-not-exist",
        "a-handoff-without-its-rfc",
        "a-handoff-with-a-folder-of-a-state",
        "a-file-outside-the-places",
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


# What a gate ends as when nobody reads it any more: as a program whose reader went away.
LOST = getattr(signal, "SIGPIPE", 13)


class Run:
    """One run of one gate on one root.

    With a session of the guard, the heavy steps run through it.
    """

    def __init__(self, name, root, session=None):
        self.name = name
        self.root = root
        self.session = session
        self.findings = 0

    def write(self, text=""):
        """Prints one line, and fails as the system fails where nobody reads it."""
        print(text, flush=True)

    def say(self, text=""):
        """Says one line. A gate that nobody reads any more says nothing about itself, and ends."""
        try:
            self.write(text)
        except OSError:
            raise Interrupted(LOST) from None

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
        found = re.fullmatch(r"([a-z][a-z0-9-]*) = ([0-9]+\.[0-9]+\.[0-9]+)", line)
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
    found = re.search(r"[0-9]+\.[0-9]+\.[0-9]+", text)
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
    for file, what in second_files(run.root, os.environ):
        run.finding(file, what)
    # The policy file is named, so that the tool reads the file that the gate reads.
    passed = run.command(["cargo", "deny", "--config", "deny.toml", "--locked", "check"]) == 0
    passed = run.command(["cargo", "audit", "--deny", "warnings"]) == 0 and passed
    argv = ["cargo", "metadata", "--format-version", "1", "--locked"]
    run.say("$ " + shlex.join(argv))
    code, text = run.output(argv)
    if code != 0:
        run.say(text)
        raise Failed("`cargo metadata` failed")
    for name, where in paths_outside(json.loads(text)):
        run.finding(name, f"it comes from the path {where}, which leads out of the workspace")
    try:
        policy = (run.root / "deny.toml").read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise Failed(f"deny.toml cannot be read: {error}") from None
    for what in check_deny(policy):
        run.finding("deny.toml", what)
    return passed


# Where cargo-deny looks for exceptions beside its policy file: under these names, in the folder
# of the manifest and in every folder above it (cargo-deny 0.20.2, src/cargo-deny/common.rs).
# No option switches that off.
EXCEPTIONS = ("deny.exceptions.toml", ".deny.exceptions.toml", ".cargo/deny.exceptions.toml")


def second_files(root, environment):
    """The files beside the policy from which a tool of the gate `deps` would read: each that exists, and what it is.

    They are looked for and never read. Most of the places are outside the repository, on
    the machine that runs the gate: no rule for tracked files can hold them.
    """
    place = Path(os.path.realpath(root))
    found = []
    for folder in (place, *place.parents):
        for name in EXCEPTIONS:
            if (folder / name).exists():
                found.append((folder / name, "cargo-deny reads exceptions for licences from this file, beside the policy"))
    # cargo-audit reads its configuration from the folder that it runs in, or else from the
    # home of Cargo. Such a file can name advisories to pass over.
    home = environment.get("CARGO_HOME")
    try:
        home = place / home if home else Path.home() / ".cargo"
    except RuntimeError:
        home = None  # This user has no home, so that Cargo has none either.
    for file in (place / ".cargo" / "audit.toml", home and home / "audit.toml"):
        if file is not None and file.exists():
            found.append((file, "cargo-audit reads its configuration from this file, which can name advisories to pass over"))
    said = []
    for file, what in found:
        shown = file.relative_to(place).as_posix() if place == file or place in file.parents else str(file)
        said.append((shown, f"{what}: the gate could not say what the policy alone allows. The policy has no second file, and the gate does not run beside one"))
    return said


def check_deny(text):
    """Compares `deny.toml` with the policy: each thing that differs, as a sentence."""
    try:
        held = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        return [f"the file cannot be read: {error}"]
    findings = []
    for table in sorted({*held, *DENY}):
        wanted, found = DENY.get(table), held.get(table)
        if wanted is None:
            findings.append(f"the table `{table}` is not part of the policy: the file holds the policy, and no exception to it")
            continue
        if not isinstance(found, dict):
            findings.append(f"the table `{table}` of the policy is missing")
            continue
        if table == "licenses":
            licences = found.get("allow")
            if not (isinstance(licences, list) and licences and all(isinstance(name, str) for name in licences)):
                findings.append("`licenses.allow` is not a list of licences")
            found = {key: value for key, value in found.items() if key != "allow"}
        for key in sorted({*found, *wanted}):
            if key not in wanted:
                findings.append(f"`{table}.{key}` is not part of the policy: the file holds the policy, and no exception to it")
            elif key not in found:
                findings.append(f"`{table}.{key}` is missing: the policy says {json.dumps(wanted[key])}")
            elif found[key] != wanted[key] or type(found[key]) is not type(wanted[key]):
                findings.append(f"`{table}.{key}` is {json.dumps(found[key])}, and the policy says {json.dumps(wanted[key])}")
    return findings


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
    metadata = json.loads(text)
    for crate, what in [*check_places(metadata), *check_layers(metadata["packages"], LAYERS)]:
        run.finding(crate, what)
    return True


def check_places(metadata):
    """Where Cargo finds each crate: every crate of the workspace, and every crate that one of them takes from a path, in its own folder under `crates/`."""
    root = Path(metadata["workspace_root"])

    def shown(path):
        return path.relative_to(root).as_posix() if root in path.parents else str(path)

    findings = []
    for package in sorted(metadata["packages"], key=lambda package: package["name"]):
        crate = package["name"]
        manifest = Path(package["manifest_path"])
        if manifest != root / "crates" / crate / "Cargo.toml":
            findings.append((crate, f"its manifest is `{shown(manifest)}`, and not `crates/{crate}/Cargo.toml`: every crate stands in a folder of its own under `crates/`"))
        for dependency in sorted(package["dependencies"], key=lambda entry: entry["name"]):
            name, path = dependency["name"], dependency.get("path")
            if path is not None and Path(path) != root / "crates" / name:
                findings.append((crate, f"it takes `{name}` from the path `{shown(Path(path))}`, and not from `crates/{name}`: every crate stands in a folder of its own under `crates/`"))
    return findings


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


def not_text(data):
    """Why some bytes are no text that a gate can read; None for a text."""
    if b"\0" in data:
        return "it holds a NUL byte"
    try:
        data.decode("utf-8")
    except UnicodeDecodeError:
        return "it is not UTF-8"
    return None


class Tree:
    """The files that Git tracks in a root, as far as a gate reads them.

    The planted faults under tools/fixtures/ are tracked and are kept apart: they must look
    like what the gates forbid.
    """

    SKIPPED = "tools/fixtures/"

    def __init__(self, files, tracked=None, planted=None, odd=None):
        self.files = {path: data.encode("utf-8") if isinstance(data, str) else data for path, data in files.items()}
        self.planted = {path: data.encode("utf-8") if isinstance(data, str) else data for path, data in (planted or {}).items()}
        self.tracked = {*self.files, *self.planted} if tracked is None else set(tracked)
        self.odd = dict(odd or {})  # A tracked path that is no plain file with a readable name: what it is.
        self.texts = {}
        self.sources = {}
        self.unread = {}  # A source file that cannot be read as Rust: the line, and why.

    @classmethod
    def of(cls, root):
        """Reads the files that Git tracks in a root."""
        try:
            listed = subprocess.run(
                ["git", "-C", str(root), "ls-files", "-s", "-v", "-z"],
                check=False,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
            )
        except FileNotFoundError:
            raise Failed("`git` is not installed, or is not on the path") from None
        if listed.returncode != 0:
            raise Failed("Git cannot list the files of this directory")
        files, planted, tracked, odd = {}, {}, [], {}
        for raw in listed.stdout.split(b"\0"):
            if not raw:
                continue
            # Before the tab: how Git holds the entry, its kind, its object and its stage. Behind it: the name.
            head, _, name = raw.partition(b"\t")
            path = name.decode("utf-8", errors="replace")
            tracked.append(path)
            how, kind = head.split()[:2]
            if not_text(name):
                odd[path] = "its name is not UTF-8"
            elif how == b"M":
                odd[path] = "it is in a merge conflict: a gate reads a tree whose merge is finished"
            elif how != b"H":
                # `skip-worktree`, a sparse checkout, `assume-unchanged`: Git then calls the tree clean whatever the file holds.
                odd[path] = "Git is told not to look at this file in the working tree (`git update-index`, or a sparse checkout): a gate would then read another file than the one that is pushed, or none"
            elif kind == b"120000":
                odd[path] = "it is a link"
            elif kind == b"160000":
                odd[path] = "it is a repository inside the repository"
            else:
                try:
                    file = root / path
                    if stat.S_ISREG(file.lstat().st_mode):
                        (planted if path.startswith(cls.SKIPPED) else files)[path] = file.read_bytes()
                    else:
                        odd[path] = "it is no plain file"
                except OSError:
                    continue  # Tracked, and not in the working tree: the last line says that the tree has changes.
        return cls(files, tracked, planted, odd)

    def paths(self, suffix=""):
        """The files that are read, in order; with a suffix, those whose name ends with it."""
        return sorted(path for path in self.files if path.endswith(suffix))

    def text(self, path):
        """The text of a file; None for a file that is not there, and for one that is not text."""
        if path not in self.texts:
            data = self.files.get(path)
            self.texts[path] = None if data is None or not_text(data) else data.decode("utf-8")
        return self.texts[path]

    def rust(self, path):
        """A source file as Rust: its tokens and its attributes. None where it cannot be read."""
        if path not in self.sources:
            self.sources[path] = None
            text = self.text(path)
            if text is not None:
                try:
                    tokens = rust_tokens(text)
                    self.sources[path] = (tokens, attributes_of(tokens))
                except Unread as unread:
                    self.unread[path] = unread.args
        return self.sources[path]

    def holds(self, path):
        """Says whether Git tracks this file, or a file below this folder."""
        return path in self.tracked or any(other.startswith(path + "/") for other in self.tracked)


def numbered(text):
    """The lines of a text, counted from 1."""
    return enumerate(text.split("\n"), 1)


def is_test_file(path):
    """Says whether a file is a test file: RFC 001, section 7.3.

    It is a `.rs` file of a crate in one of two places. Below the crate's folder `tests/`,
    which Cargo builds for tests only. Or below `src/`, named `tests.rs` or below a folder
    named `tests`: the rule for `mod tests` holds that such a file is built for tests only.
    """
    parts = PurePosixPath(path).parts
    if not path.endswith(".rs") or len(parts) < 4 or parts[0] != "crates":
        return False
    place, below = parts[2], parts[3:]
    if place == "src" and below[0] == "bin":
        below = below[2:]  # `src/bin/NAME.rs` and `src/bin/NAME/` are a program, whatever its name is.
    return place == "tests" or (place == "src" and bool(below) and (below[-1] == "tests.rs" or "tests" in below[:-1]))


BYTE_ORDER_MARK = b"\xef\xbb\xbf"


def rule_plain_text(tree):
    """Every tracked file is a plain file of text: the gates can read nothing else."""
    found = dict(tree.odd)
    for path, data in {**tree.files, **tree.planted}.items():
        why = not_text(data)
        # One reader drops a byte order mark and another keeps it: the two read different
        # files. A planted fault may begin with one: it must look like what the gate forbids.
        if not why and path in tree.files and data.startswith(BYTE_ORDER_MARK):
            why = "it begins with a byte order mark, which one reader drops and another keeps"
        if why:
            found[path] = why
    return [(path, f"{what}: the gates read plain files of text, and nothing else") for path, what in sorted(found.items())]


# --- the gate `repo`: nothing private ---------------------------------------------------

# The patterns are broad on purpose. Each is written so that it does not find itself in this
# file, and this file holds no example of what they find.
HOME = re.compile(r"/(?:home|Users|root)/[^\s\"'`)>\]]*|(?:[A-Za-z]:)?\\+Users\\[^\s\"'`)>\]]*")
FOLDER = re.compile(r"\.git-e[x]clude")
EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")
# An address may end a sentence: a full stop behind it does not hide it, a further number does.
IPV4 = re.compile(r"(?<![\w.])(?:\d{1,3}\.){3}\d{1,3}(?!\w|\.\d)")
IPV6 = re.compile(r"(?<![\w:.])(?:[0-9A-Fa-f]{0,4}:){2,7}[0-9A-Fa-f]{0,4}(?![\w:]|\.\d)")
# Six pairs with colons or hyphens between them, or three groups of four with full stops.
HARDWARE = re.compile(
    r"(?<![\w:-])(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}(?![\w:-])"
    r"|(?<![\w.])(?:[0-9A-Fa-f]{4}\.){2}[0-9A-Fa-f]{4}(?![\w.])"
)
# The first line of a key in the form that most programs write, and the two other forms.
KEY = re.compile(r"-{5}BEGIN [A-Z0-9 ]*PRIVATE KEY[A-Z0-9 ]*-{5}|PuTTY-User-Key-File-\d|AGE-SECRET-KEY-[1]")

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


def tokens_in(line):
    """The hosts whose tokens a line holds a text in the shape of."""
    return [host for host, pattern in TOKENS if pattern.search(line)]


def private_in(line, path=""):
    """Finds what looks private in one line: what it is, the text, and whether to show the text."""
    for found in HOME.finditer(line):
        yield "a home directory path", found.group(0), True
    if path != ".gitignore":
        for found in FOLDER.finditer(line):
            yield "the name of the folder that Git never sees", found.group(0), True
    for found in EMAIL.finditer(line):
        yield "an e-mail address", found.group(0), True
    for pattern, what in ((IPV4, "an IPv4 address"), (IPV6, "an IPv6 address")):
        for found in pattern.finditer(line):
            if address_of(found.group(0)) is not None:
                yield what, found.group(0), True
    for found in HARDWARE.finditer(line):
        yield "a hardware address", found.group(0), True
    if KEY.search(line):
        yield "a line of a private key", "", False
    for host in tokens_in(line):
        yield f"a text with the shape of a token of {host}", "", False


def rule_private(tree, allowed=None):
    """Nothing private is committed: neither in the text of a file, nor in its name."""
    allowed = ALLOWED if allowed is None else allowed
    findings = [(path, "the list of allowed texts holds an entry without a text: it would allow nothing that can be named") for path, text, _ in allowed if not text]
    listed = {(path, text) for path, text, _ in allowed if text}
    own = {text for _, text in listed}
    used = set()
    for path in tree.paths():
        lines = [(0, path), *numbered(tree.text(path) or "")]
        for number, line in lines:
            for what, text, shown in private_in(line, path):
                # No entry allows a key or a token: such a finding shows no text that an entry could name.
                if shown and (path, text) in listed:
                    used.add((path, text))
                elif not (shown and path == OWN and text in own):  # The list itself holds each text that it allows.
                    where = f"{path}:{number}" if number else f"{path}: its name"
                    findings.append((where, f"{what}: {text}" if shown else what))
    # The planted faults must look private, so they are not read as the rest is. What has
    # the shape of a token is still never written there: a test puts it together when it runs.
    for path in sorted(tree.planted):
        for number, line in numbered(tree.planted[path].decode("utf-8", errors="replace")):
            for host in tokens_in(line):
                findings.append((f"{path}:{number}", f"a text with the shape of a token of {host}: none is written into a file, a planted fault included"))
    for path, text in sorted(listed - used):
        findings.append((path, f"the list of allowed texts names `{text}` here, and the gate no longer finds it"))
    return findings


# --- reading Rust source ----------------------------------------------------------------

# What Rust takes for white space between two tokens.
RUST_SPACE = "\t\n\x0b\x0c\r \x85\u200e\u200f\u2028\u2029"


class Unread(Exception):
    """A source file cannot be read as Rust: the line, and why."""


def in_a_word(char):
    """Says whether a character can stand inside a word of Rust."""
    return ("a" + char).isidentifier()


def rust_tokens(text):
    """Reads a Rust source text as the compiler's first step does: a list of (kind, text, line).

    The kinds are "word", "number", "text" for whatever stands in quotes, "life" for a
    lifetime, and "mark" for any other character. Comments are dropped, and what a text
    holds is not kept: neither can hide an attribute, and neither can look like one. A raw
    identifier is the word that it names.

    Macros are not expanded and no `cfg` is decided: the rules that read these tokens say
    what follows from that.
    """
    tokens, index, line, end = [], 0, 1, len(text)
    if text.startswith("\ufeff"):
        # The compiler drops the mark and then looks for a line for a shell: with both, a
        # file could hide its first lines from a reader that keeps the mark.
        raise Unread(1, "the file begins with a byte order mark")
    if text.startswith("#!") and text[2:].lstrip(RUST_SPACE)[:1] != "[":
        raise Unread(1, "the file begins with a line for a shell")
    while index < end:
        char = text[index]
        if char in RUST_SPACE:
            line += char == "\n"
            index += 1
        elif text.startswith("//", index):
            stop = text.find("\n", index)
            index = end if stop < 0 else stop
        elif text.startswith("/*", index):
            depth, start = 1, line
            index += 2
            while depth:
                if index >= end:
                    raise Unread(start, "a comment does not end")
                if text.startswith("/*", index):
                    depth, index = depth + 1, index + 2
                elif text.startswith("*/", index):
                    depth, index = depth - 1, index + 2
                else:
                    line += text[index] == "\n"
                    index += 1
        elif char == '"':
            start = line
            index += 1
            while text[index : index + 1] != '"':
                if index >= end:
                    raise Unread(start, "a text does not end")
                if text[index] == "\\":
                    line += text[index + 1 : index + 2] == "\n"
                    index += 2
                else:
                    line += text[index] == "\n"
                    index += 1
            index += 1
            tokens.append(("text", "", start))
        elif char == "'":
            if text.startswith("\\", index + 1):
                stop = text.find("'", index + 3)
                if stop < 0 or "\n" in text[index:stop]:
                    raise Unread(line, "a character in quotes does not end")
                tokens.append(("text", "", line))
                index = stop + 1
            elif text[index + 2 : index + 3] == "'" and text[index + 1] != "'":
                tokens.append(("text", "", line))
                index += 3
            else:
                stop = index + 1
                while stop < end and in_a_word(text[stop]):
                    stop += 1
                tokens.append(("life", text[index + 1 : stop], line))
                index = stop
        elif char.isidentifier():
            stop = index + 1
            while stop < end and in_a_word(text[stop]):
                stop += 1
            word = text[index:stop]
            hashes = 0
            while text[stop + hashes : stop + hashes + 1] == "#":
                hashes += 1
            if word in ("r", "br", "cr") and text[stop + hashes : stop + hashes + 1] == '"':
                close = text.find('"' + "#" * hashes, stop + hashes + 1)
                if close < 0:
                    raise Unread(line, "a raw text does not end")
                tokens.append(("text", "", line))
                line += text.count("\n", index, close)
                index = close + 1 + hashes
            elif word == "r" and hashes == 1 and text[stop + 1 : stop + 2].isidentifier():
                index = stop + 1  # A raw identifier: the word behind the mark is read next.
            elif word in ("b", "c") and text[stop : stop + 1] in ('"', "'"):
                index = stop  # What stands in the quotes is read next.
            else:
                tokens.append(("word", word, line))
                index = stop
        elif "0" <= char <= "9":
            stop = index + 1
            while stop < end and (text[stop].isascii() and (text[stop].isalnum() or text[stop] == "_")):
                stop += 1
            tokens.append(("number", text[index:stop], line))
            index = stop
        else:
            tokens.append(("mark", char, line))
            index += 1
    return tokens


def attributes_of(tokens):
    """The attributes among the tokens of a source text: where each begins, where it ends, whether it is an inner one.

    The first place is that of `#`, and the last that of the closing bracket.
    """
    found, index, end = [], 0, len(tokens)
    while index < end:
        first = index
        index += 1
        if tokens[first][:2] != ("mark", "#"):
            continue
        inner = tokens[index][:2] == ("mark", "!") if index < end else False
        index += inner
        if index >= end or tokens[index][:2] != ("mark", "["):
            continue
        depth = 1
        index += 1
        while depth and index < end:
            depth += (tokens[index][:2] == ("mark", "[")) - (tokens[index][:2] == ("mark", "]"))
            index += 1
        if depth:
            raise Unread(tokens[first][2], "an attribute does not end")
        found.append((first, index - 1, inner))
    return found


def sources(tree):
    """Every Rust source file that can be read: its path, whether it is a test file, its tokens without their lines, its tokens, its attributes."""
    for path in tree.paths(".rs"):
        read = tree.rust(path)
        if read is not None:
            tokens, attributes = read
            yield path, is_test_file(path), [token[:2] for token in tokens], tokens, attributes


def word(text):
    """A word, as the tokens hold it."""
    return ("word", text)


def marks(text):
    """Some marks, as the tokens hold them."""
    return [("mark", char) for char in text]


CFG_TEST = [*marks("#["), word("cfg"), *marks("("), word("test"), *marks(")]")]
MOD_TESTS = [word("mod"), word("tests"), *marks(";")]


# --- the gate `repo`: the code ----------------------------------------------------------


def rule_mod_rs(tree):
    """No file is named `mod.rs`."""
    return [(path, "a file is named `mod.rs`") for path in tree.paths() if PurePosixPath(path).name == "mod.rs"]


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


# What a manifest holds: RFC 001, section 7.1. Cargo reads more from a manifest than a
# search can name, so the gate holds each manifest to these lists, and to nothing beyond them.
ROOT_TABLES = {"workspace", "profile"}
WORKSPACE_KEYS = {"resolver", "members", "package", "lints", "dependencies"}
CRATE_TABLES = {"package", "lints", "dependencies", "dev-dependencies"}
CRATE_PLACE = re.compile(r"crates/([a-z0-9]+(?:-[a-z0-9]+)*)/Cargo\.toml")
INHERITED = {"workspace": True}
# What the shared package data says, where a gate rests on it: the reader of source files
# reads the tokens of this edition, and nothing is published until the owner decides.
SHARED = {"edition": "2024", "publish": False}
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+")
NOT_LISTED = "the list of what a manifest holds does not name it (RFC 001, section 7.1): Cargo would read it, and no gate does"


def inherited(value):
    """Says whether a value is `workspace = true`, and nothing else. In Python 1 equals True; in TOML it does not."""
    return isinstance(value, dict) and list(value) == ["workspace"] and value["workspace"] is True


def rule_manifests(tree):
    """A manifest holds what the list names, and nothing else."""
    findings = []
    held = dict(manifests(tree))
    root = held.get("Cargo.toml", {})
    workspace = root.get("workspace") if isinstance(root.get("workspace"), dict) else {}
    shared = workspace.get("package") if isinstance(workspace.get("package"), dict) else {}
    declared = workspace.get("dependencies") if isinstance(workspace.get("dependencies"), dict) else {}
    findings += [("Cargo.toml", f"`{key}`: {NOT_LISTED}") for key in sorted(set(root) - ROOT_TABLES)]
    findings += [("Cargo.toml", f"`workspace.{key}`: {NOT_LISTED}") for key in sorted(set(workspace) - WORKSPACE_KEYS)]
    for key, wanted in SHARED.items() if "Cargo.toml" in held else ():
        if key not in shared or type(shared[key]) is not type(wanted) or shared[key] != wanted:
            written = f'"{wanted}"' if isinstance(wanted, str) else str(wanted).lower()
            findings.append(("Cargo.toml", f"`workspace.package.{key}` is not `{written}`: every crate takes it from here, and the gates rest on it (RFC 001, section 7.1)"))
    if "Cargo.toml" in held and not (isinstance(shared.get("version"), str) and VERSION.fullmatch(shared["version"])):
        findings.append(("Cargo.toml", "`workspace.package.version` is not three numbers with dots between them: every crate takes its version from here, and a tag and the first page of the book name it (RFC 001, section 7.1)"))
    for name, value in sorted(declared.items()):
        where = value.get("path") if isinstance(value, dict) else None
        if where is not None and not (isinstance(where, str) and CRATE_PLACE.fullmatch(f"{where}/Cargo.toml") and f"{where}/Cargo.toml" in tree.files):
            findings.append(("Cargo.toml", f"the dependency `{name}` comes from the path `{where}`, which is not the folder of a crate under `crates/`"))
    for path, manifest in sorted(held.items()):
        if path == "Cargo.toml":
            continue
        place = CRATE_PLACE.fullmatch(path)
        if not place:
            findings.append((path, "a manifest stands here: the workspace has one at the root, and each crate one in its own folder under `crates/`"))
            continue
        findings += [(path, f"`{key}`: {NOT_LISTED}") for key in sorted(set(manifest) - CRATE_TABLES)]
        package = manifest.get("package")
        if not isinstance(package, dict):
            findings.append((path, "the manifest holds no `[package]`"))
            continue
        if package.get("name") != place.group(1):
            findings.append((path, f"the name of the crate is not the name of its folder, `{place.group(1)}`"))
        if not (isinstance(package.get("description"), str) and package["description"].strip()):
            findings.append((path, "the crate has no `description`"))
        for key in sorted(shared):
            if not inherited(package.get(key)):
                findings.append((path, f"`package.{key}` is not inherited from the workspace: it is written as `{key}.workspace = true`"))
        findings += [(path, f"`package.{key}`: {NOT_LISTED}") for key in sorted(set(package) - set(shared) - {"name", "description"})]
    for path in tree.paths():
        parts = PurePosixPath(path).parts
        if len(parts) == 3 and parts[0] == "crates" and parts[2].lower() == "build.rs":
            findings.append((path, "a build script: Cargo finds it beside the manifest, and runs it on the machine that builds"))
    return findings


def rule_tests_in_test_files(tree):
    """A test stands in a test file, and a test file is built for tests only."""
    findings = []
    for path, test_file, plain, tokens, attributes in sources(tree):
        if test_file:
            continue
        for first, last, _ in attributes:
            if word("test") in plain[first:last] and plain[first : last + 1] != CFG_TEST:
                findings.append((f"{path}:{tokens[first][2]}", "a test stands in a file that is not a test file"))
        for index, token in enumerate(plain):
            if token != word("mod") or plain[index + 1 : index + 2] != [word("tests")]:
                continue
            if plain[max(0, index - len(CFG_TEST)) : index] != CFG_TEST or plain[index + 2 : index + 3] != marks(";"):
                findings.append((f"{path}:{tokens[index][2]}", "`mod tests` is not written as `#[cfg(test)] mod tests;`: a test file is built for tests only"))
    return findings


def rule_lints_inherited(tree):
    """Every crate inherits the lints of the workspace."""
    findings = []
    for path, manifest in manifests(tree, findings):
        if path != "Cargo.toml" and not inherited(manifest.get("lints")):
            findings.append((path, "the crate does not inherit the lints of the workspace: its `[lints]` holds `workspace = true`, and nothing else"))
    return findings


def rule_one_workspace(tree):
    """One workspace holds every crate, and names each."""
    held = dict(manifests(tree))
    root = held.get("Cargo.toml")
    if root is None:
        return [("Cargo.toml", "the manifest of the workspace is missing, or cannot be read")]
    findings = []
    workspace = root.get("workspace") if isinstance(root.get("workspace"), dict) else {}
    members = workspace.get("members") if isinstance(workspace.get("members"), list) else []
    for member in members:
        if not isinstance(member, str) or not re.fullmatch(r"crates/[a-z0-9]+(?:-[a-z0-9]+)*", member):
            findings.append(("Cargo.toml", f"the member `{member}` is not the folder of one crate under `crates/`: the workspace names each crate, and holds no pattern"))
        elif f"{member}/Cargo.toml" not in tree.files:
            findings.append(("Cargo.toml", f"the workspace names `{member}`, and no manifest is there"))
    for path, manifest in sorted(held.items()):
        if path == "Cargo.toml":
            continue
        if "workspace" in manifest:
            findings.append((path, "a second manifest holds a workspace: one workspace holds every crate"))
        if path[: -len("/Cargo.toml")] not in members:
            findings.append((path, "the workspace does not name this crate: no gate that builds would read it"))
    return findings


def rule_declared_once(tree):
    """Every dependency is declared once, in the workspace, and a crate inherits it."""
    findings = []
    for path, manifest in manifests(tree):
        if path == "Cargo.toml":
            continue
        for table in ("dependencies", "dev-dependencies"):
            entries = manifest.get(table)
            for name, value in sorted(entries.items()) if isinstance(entries, dict) else []:
                if not inherited(value):
                    findings.append((path, f"the dependency `{name}` of `{table}` is not written as `{name}.workspace = true`: a dependency is declared once, in the workspace"))
    return findings


def rule_panic_caught(tree):
    """A panic can be caught: no profile sets `panic` to anything but `unwind`."""
    findings = []
    for path, manifest in manifests(tree):
        profiles = manifest.get("profile")
        profiles = list(profiles.values()) if isinstance(profiles, dict) else []
        if any(isinstance(profile, dict) and profile.get("panic", "unwind") != "unwind" for profile in profiles):
            findings.append((path, "`panic` is set to something other than `unwind`: a defect of regn could then end without its sentence"))
    return findings


def rule_no_cargo_folder(tree):
    """No folder `.cargo` is tracked, and no file of exceptions: what stands in one changes every build or every check, and no gate reads it.

    The names are read without regard to case: there are file systems that do not tell
    `.Cargo` from `.cargo`, and Cargo reads the folder there.
    """
    findings = []
    for path in tree.paths():
        parts = [part.lower() for part in PurePosixPath(path).parts]
        if ".cargo" in parts[:-1]:
            findings.append((path, "a file in a folder `.cargo`: such a file can change what every build and every check of the dependencies does, and the repository holds none"))
        elif parts[-1] in EXCEPTIONS:
            findings.append((path, "a file of exceptions: cargo-deny reads it beside the policy file, and the policy has no exception"))
    return findings


def shown(held):
    """The beginning of an attribute, for a sentence."""
    said = " ".join('"…"' if kind == "text" else text for kind, text in held[:8])
    return said + (" …" if len(held) > 8 else "")


def rule_one_attribute(tree):
    """A source file holds the attributes of the list, and no lint is switched off in passing."""
    findings = []
    for path, test_file, plain, tokens, attributes in sources(tree):
        carried = 0
        for first, last, inner in attributes:
            where = f"{path}:{tokens[first][2]}"
            held = plain[first + 2 + inner : last]
            # As it is written, without its spaces; but two words stay two words.
            said = "".join(
                (" " if index and kind != "mark" and held[index - 1][0] != "mark" else "") + ('""' if kind == "text" else text)
                for index, (kind, text) in enumerate(held)
            )
            if ("mark", "$") in held:
                findings.append((where, "the attribute holds a variable of a macro: an attribute is written out, so that it can be read"))
                continue
            level = next((name for name in LINT_LEVELS if word(name) in held), None)
            if inner and said == TEST_ATTRIBUTE:
                carried += 1
                if not test_file:
                    findings.append((where, "the attribute of test files stands in a file that is not a test file"))
                elif carried > 1:
                    findings.append((where, "the attribute of test files stands twice"))
            elif not inner and said == PROCESS_ATTRIBUTE and not test_file:
                continue  # The rule for the one function that starts a process judges it.
            elif level:
                findings.append((where, f"an `{level}` of a lint stands here: no source file sets the level of a lint in passing. To lower one is to switch it off: Clippy then prints a warning and passes"))
            elif inner or not (ATTRIBUTES.fullmatch(said) or (test_file and ATTRIBUTES_OF_TESTS.fullmatch(said))):
                kind = "an attribute of the whole file" if inner else "the attribute"
                findings.append((where, f"{kind} `{shown(held)}` is not on the list of attributes (RFC 001, section 7.3): an attribute can change what is built and what a lint reads, so a source file holds those that the list names. An RFC adds one to the list"))
        for index, token in enumerate(plain):
            after = index + 1 + (plain[index + 1 : index + 2] == marks("!"))
            if token == ("mark", "#") and plain[after : after + 1] == marks("$"):
                findings.append((f"{path}:{tokens[index][2]}", "a variable of a macro follows `#`: an attribute is written out, so that it can be read"))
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


def rule_shipped_code(tree):
    """Shipped code is the same on every system and in every build, and the gate reads all of it."""
    findings = []
    for path in tree.paths(".rs"):
        if tree.rust(path) is None and path in tree.unread:
            line, why = tree.unread[path]
            findings.append((f"{path}:{line}", f"{why}: the gate cannot read this file as Rust source"))
    for path, test_file, plain, tokens, attributes in sources(tree):
        if test_file:
            continue
        used = None  # Inside a `use`: where it ends.
        for index, token in enumerate(plain):
            where = f"{path}:{tokens[index][2]}"
            follows = plain[index + 1 : index + 2]
            if used is not None and index > used:
                used = None
            if token == word("use") and follows != marks("<"):
                used = next((place for place in range(index, len(plain)) if plain[place] == ("mark", ";")), len(plain))
            if token == word("macro_rules") and follows == marks("!"):
                findings.append((where, "`macro_rules!` defines a macro in shipped code: what a macro writes is not in the file, and neither the gate nor most of the lints read it"))
            elif token == word("cfg_attr"):
                findings.append((where, "`cfg_attr` stands in shipped code: an attribute there is the same in every build"))
            elif token == word("cfg_select"):
                findings.append((where, "`cfg_select!` stands in shipped code: the lints read one system and one build, so shipped code is the same in all of them"))
            elif token == word("cfg") and not (index >= 2 and plain[index - 2 : index + 5] == CFG_TEST and plain[index + 5 : index + 8] == MOD_TESTS):
                findings.append((where, "a `cfg` stands in shipped code: the lints read one system and one build, so shipped code is the same in all of them. The one `cfg` is `#[cfg(test)]` before `mod tests;`"))
            elif token == word("include") and follows == marks("!"):
                findings.append((where, "`include!` brings in code from a file that the gate does not read"))
            elif token == word("include") and used is not None:
                findings.append((where, "a `use` names `include`: under another name it brings in code from a file that the gate does not read"))
            elif token[0] == "word" and token[1] in ATTRIBUTE_MACROS and used is not None:
                findings.append((where, f"a `use` names `{token[1]}`: under another name it would stand as an attribute that the gate takes for another. An attribute is written under its own name"))
        for first, last, _ in attributes:
            for index in range(first, last):
                if plain[index] == word("path") and plain[index + 1 : index + 2] == marks("="):
                    findings.append((f"{path}:{tokens[index][2]}", "an attribute `path` names the file of a module: the gate knows a file by its place"))
    return findings


def on_a_function(plain, attributes, after):
    """Says whether a function follows the place `after`: further attributes are passed over."""
    ends = {first: last for first, last, _ in attributes}
    index = after
    while index in ends:
        index = ends[index] + 1
    if plain[index : index + 1] == [word("pub")]:
        index += 1
        if plain[index : index + 1] == marks("("):
            while plain[index : index + 1] not in ([], marks(")")):
                index += 1
            index += 1
    while plain[index : index + 1] in ([word("const")], [word("async")]):
        index += 1
    return plain[index : index + 1] == [word("fn")]


def rule_one_process_function(tree):
    """One function starts a process: the lint for it is switched off once, in one crate, on a function."""
    findings, seen = [], 0
    for path, test_file, plain, tokens, attributes in sources(tree):
        if test_file:
            continue
        for first, last, inner in attributes:
            if inner or "".join(text for _, text in plain[first + 2 : last]) != PROCESS_ATTRIBUTE:
                continue
            where = f"{path}:{tokens[first][2]}"
            if not path.startswith(PROCESS_CRATE):
                findings.append((where, "only the one function of `regn-prikk` that starts `prikk` may switch this lint off"))
            elif not on_a_function(plain, attributes, last + 1):
                findings.append((where, "the attribute does not stand on a function"))
            else:
                seen += 1
                if seen > 1:
                    findings.append((where, "a second function switches the lint off: one function starts a process"))
    return findings


# --- the gate `repo`: the workflows -----------------------------------------------------

LEVELS = {"none": 0, "read": 1, "write": 2}
# A key is a plain name that a colon follows directly, and then nothing or a space.
KEYED = re.compile(r"([A-Za-z_][A-Za-z0-9_-]*):(?: +(.*))?$")
# What may stand behind a key or a dash, beside a plain text.
BLOCK = re.compile(r"[|>]([-+0-9]*)(?: +#.*| *)$")
BRACES = re.compile(r"\{ *\}(?: +#.*| *)$")
QUOTED = re.compile(r"""(?:"([^"\\]*)"|'([^']*)')(?: +#.*| *)$""")
PLAIN = re.compile(r"[A-Za-z0-9_./$]")
# The keys that the gate reads by their name, and of them the two whose text is run.
NAMED = {"on", "jobs", "permissions", "uses", "run", "shell", "if", "strategy", "matrix", "secrets", "continue-on-error"}
SCRIPTS = ("run", "shell")
FORM = "the gate reads `permissions:` only as a block of lines `name: level`, or as `{}` for none"
EVENTS = "the gate reads `on:` only as a block of lines, one for each event"
BRACKETS = "a list or a mapping is written in brackets or braces: the gate reads blocks only. A text or a script that begins so stands in quotes, or in a block that `|` begins"
TEXTS = (
    "a text is in no form that the gate reads: it begins with a letter, a digit or one of `_ . / $`, "
    "or it stands in quotes on its line, or it is a block that `|` or `>` begins"
)
MATRIX = "an expression stands in or below `strategy:`: the matrix holds plain texts, so that a script may read it"
EXPRESSION = re.compile(r"\$\{\{(.*?)\}\}")
NAME = re.compile(r"[A-Za-z_][A-Za-z0-9_-]*(?:\.[A-Za-z_*][A-Za-z0-9_-]*)*")
SECRET = re.compile(r"(?<![\w.-])secrets(?![\w-])|(?<![\w.-])github\s*(?:\.\s*token(?![\w-])|\[)", re.IGNORECASE)


class Workflow:
    """What the gate reads of one workflow file."""

    def __init__(self):
        self.top = None  # The permissions at the top of the file: None where there are none.
        self.jobs = {}  # Each job with its own permissions: None where it has none of its own.
        self.events = None  # The events that start the workflow: None where the file names none.
        self.keys = []  # (line, key) of every line that is a key.
        self.uses = []  # (line, what a `uses:` names)
        self.expressions = []  # (line, the text of an expression, whether it stands in a script)
        self.refused = []  # (line, what the reader refuses)


def workflows(tree):
    """The workflow files: path, name, text."""
    folder = ".github/workflows/"
    for path in tree.paths():
        if path.startswith(folder):
            yield path, path[len(folder) :], tree.text(path) or ""


def text_behind(rest):
    """Reads what stands behind a key or a dash: its kind, and its text.

    The kinds are "none" for nothing but a comment, "block" for the beginning of a block
    of text, "braces" for `{}`, and "text". Where it stands in no form that the gate
    reads, the kind is None, and the text says why.
    """
    if not rest or rest.startswith("#"):
        return "none", ""
    block = BLOCK.match(rest)
    if block:
        if re.search("[0-9]", block.group(1)):
            return None, "a block of text states its own indentation"
        return ("block", "") if len(block.group(1)) < 2 else (None, TEXTS)
    if BRACES.match(rest):
        return "braces", ""
    quoted = QUOTED.match(rest)
    if quoted:
        return "text", quoted.group(2) if quoted.group(1) is None else quoted.group(1)
    if rest[0] == '"':
        ends = re.match(r'"(?:[^"\\]|\\.)*"', rest)
        if ends and "\\" in ends.group(0):
            # An escape could spell what the gate looks for, such as the beginning of an expression.
            return None, "a text in double quotes holds an escape: the gate reads a text as it stands"
        return None, "something follows a text in quotes" if ends else "a text in quotes does not end on its line"
    if rest[0] == "'":
        ends = re.match(r"'(?:[^']|'')*'(?!')", rest)
        if ends and "''" in ends.group(0)[1:-1]:
            return None, "a text in single quotes holds a doubled quote: the gate reads a text as it stands"
        return None, "something follows a text in quotes" if ends else "a text in quotes does not end on its line"
    cut = rest.find(" #")
    value = (rest if cut < 0 else rest[:cut]).rstrip(" ")
    if PLAIN.match(value):
        if ": " in value or value.endswith(":"):
            return None, "a text holds a colon that a space follows, or ends in one: another reader takes what stands before it for a key. Write the text in quotes"
        return "text", value
    if rest[0] in "&*":
        return None, "an anchor, or a reference to one"
    if rest[0] == "!":
        return None, "a tag"
    if rest[0] in "[{":
        return None, BRACKETS
    return None, TEXTS


def read_workflow(text):
    """Reads what a workflow may do, as far as it can be read with certainty.

    Python's standard library reads no YAML. So this reader knows one plain form of a
    workflow, accepts that form, and refuses every other. A line is a key, a key with its
    text, or an entry of a list. A key is a plain name. A text stands on the line of its
    key or of its dash, plain or in quotes, and nothing goes on below it; or it is a block.
    The lines form one tree: a line stands beside the lines of its block, or below a key or
    a dash that holds no text. What the reader refuses is a list of reasons and not the
    rule: the rule is the form.
    """
    read = Workflow()
    refused, first = read.refused, set()

    def refuse(number, why):
        """Keeps the first thing that the reader refuses on a line."""
        if number not in first:
            first.add(number)
            refused.append((number, why))

    structure = []  # (line, indentation, text) of every line that is structure
    block, depth, script = None, None, False  # A block of text: the column of what holds it, the depth of its first line, whether it is run.
    tree = []  # The blocks that are open: the depth of each, and whether it is a list.
    opener = None  # Where the line above allows a block below it: its column, and whether it is a key. None where it holds a text.
    above = None  # The column of the line above, where that line holds a text.
    matrix = None  # The column of a `strategy:` whose lines are being read.
    scripts = None  # The column of a `run:` or `shell:` without a text: what stands below it is read as a script.
    for number, line in numbered(text):
        # A line ends with a line feed alone. No checkout adds a carriage return: `.gitattributes`.
        odd = sorted({f"U+{ord(char):04X}" for char in line if char != " " and (char.isspace() or ord(char) < 32 or 127 <= ord(char) < 160 or char in "\u2028\u2029\ufeff")})
        if odd:
            refuse(number, f"the line holds {', '.join(odd)}: a workflow holds no control character and no space other than U+0020, so that every reader sees the same lines")
        bare = line.strip()
        if not bare:
            continue
        indentation = len(line) - len(line.lstrip())
        inside = block is not None and indentation > block
        if not inside and bare.startswith("#"):
            block = None  # A comment to the left of a block of text ends it.
            continue
        # The host puts the value of an expression into the text before anything reads it,
        # also inside a script and inside a comment of a script. So every line is looked at.
        found = EXPRESSION.findall(line)
        if "${{" in EXPRESSION.sub("", line):
            refuse(number, "an expression does not end on its line")
        if inside:
            if depth is None:
                depth = indentation
            elif indentation < depth:
                refuse(number, "a line of a block of text stands to the left of the block's first line")
            if matrix is not None and "${{" in line:
                refuse(number, MATRIX)
            read.expressions += [(number, expression.strip(), script) for expression in found]
            continue
        block = None

        token, column, dash = bare, indentation, None
        if token == "-" or token.startswith("- "):
            dash = indentation
            token = token[1:].lstrip(" ")
            column = indentation + len(bare) - len(token)
            if token.startswith("#"):
                token = ""  # A dash with a comment behind it holds no text.
        if matrix is not None and (indentation < matrix or (indentation == matrix and dash is None)):
            matrix = None
        if scripts is not None and (indentation < scripts or (indentation == scripts and dash is None)):
            scripts = None
        # The place of the line in the tree: beside the lines of an open block, or the first line of a new one.
        while tree and tree[-1][0] > indentation:
            tree.pop()
        if dash is None and tree[-2:] == [(indentation, False), (indentation, True)]:
            tree.pop()  # A list at the depth of its key ends where the next key of that depth stands.
        listed = dash is not None
        if not tree:
            fits = not listed and indentation == 0
        elif tree[-1] == (indentation, listed):
            fits = True
        else:
            fits = opener is not None and (indentation > opener[0] or (indentation == opener[0] and opener[1] and listed))
        nested = listed and opener is not None and not opener[1]  # A dash below a dash that holds no text.
        if not tree or tree[-1] != (indentation, listed):
            tree.append((indentation, listed))
        keyed = KEYED.match(token)
        key = keyed.group(1) if keyed else None
        rest = (keyed.group(2) or "") if keyed else token
        kind, value = text_behind(rest)
        holder = column if keyed or dash is None else dash  # The column that a text of this line belongs to.

        if bare in ("---", "...") or bare.startswith(("--- ", "... ")):
            refuse(number, "the file holds more than one document")
        elif token == "-" or token.startswith("- ") or (nested and fits and tree[-1] != (opener[0], True)):
            refuse(number, "a list stands in a list: the gate reads a list of texts, or of keys with their texts")
        elif token == "?" or token.startswith("? "):
            refuse(number, "a key is written in its long form")
        elif re.match(r"""(?:"[^"]*"|'[^']*') *:""", token):
            refuse(number, "a key stands in quotes")
        elif token.startswith("<<"):
            refuse(number, "an anchor, or a reference to one")
        elif kind is None:
            refuse(number, value)
        elif keyed is None and dash is None:
            refuse(number, "a text stands on a line of its own: the gate reads a text on the line of its key, or as a block")
        elif not fits and above is not None and indentation > above:
            refuse(number, "a line stands deeper than the text above it: a text stands on the line of its key, and nothing goes on below it")
        elif not fits:
            refuse(number, "the depth of the line fits no line above it: a line stands beside the lines of its block, or below a key or a dash that holds no text")
        elif kind == "braces" and key != "permissions":
            refuse(number, BRACKETS)
        elif key is not None and key != key.lower() and key.lower() in NAMED:
            refuse(number, f"the key `{key}` is `{key.lower()}` in another case: the gate cannot say how the host reads it")

        if key is not None:
            read.keys.append((number, key))
        if listed and keyed:
            tree.append((column, False))  # The keys of an entry of a list are a block of their own.
        above = None if kind == "none" else holder
        opener = (column, True) if keyed and kind == "none" else (dash, False) if listed and not token else None
        run = key in SCRIPTS or scripts is not None  # Whether a text of this line is run.
        if kind == "block":
            block, depth, script = holder, None, run
        if key in ("strategy", "matrix") and matrix is None:
            matrix = column
        if key in SCRIPTS and kind == "none" and scripts is None:
            scripts = column
        if matrix is not None and "${{" in line:
            refuse(number, MATRIX)
        structure.append((number, indentation, bare))
        read.expressions += [(number, expression.strip(), run) for expression in found]
        if key == "if":
            # A condition is an expression, with or without the braces, and with or without quotes.
            if kind != "text":
                refuse(number, "a condition stands on the line of its `if:`, as one text")
            elif "{{" not in value:
                read.expressions.append((number, value, False))
            else:
                whole = EXPRESSION.fullmatch(value)
                if not whole or "{{" in whole.group(1) or "}}" in whole.group(1):
                    refuse(number, "a condition that holds braces holds nothing beside them: the gate cannot say what the host makes of the rest")
        if key == "uses":
            read.uses.append((number, value if kind == "text" else rest))

    seen, index, jobs = set(), 0, False  # The lines on which a `permissions:` was read. Whether `jobs:` was read.
    while index < len(structure):
        number, indentation, bare = structure[index]
        key = KEYED.match(bare) if indentation == 0 else None
        if key and key.group(1) == "permissions":
            if read.top is not None:
                refused.append((number, "`permissions:` stands twice at the top"))
            seen.add(number)
            read.top, index = read_permissions(structure, index, refused)
        elif key and key.group(1) == "on":
            if read.events is not None:
                refused.append((number, "`on:` stands twice"))
            read.events, index = read_events(structure, index, refused)
        elif key and key.group(1) == "jobs":
            if jobs:
                refused.append((number, "`jobs:` stands twice"))
            if (key.group(2) or "").split("#")[0].strip():
                refused.append((number, "the jobs are not written as a block"))
            jobs, index = True, read_jobs(structure, index + 1, read.jobs, seen, refused)
        else:
            index += 1
    for number, _, bare in structure:
        if number not in seen and re.match(r"(?:- +)?permissions\s*:", bare, re.IGNORECASE):
            refused.append((number, "the key `permissions` stands where the gate does not read it: it stands at the top of a workflow and in a job"))
    read.refused = sorted(set(refused))
    return read


def below(structure, index):
    """The lines that stand below a line of the structure, and the place of the line that follows them."""
    after = index + 1
    while after < len(structure) and structure[after][1] > structure[index][1]:
        after += 1
    return structure[index + 1 : after], after


def read_permissions(structure, index, refused):
    """Reads one `permissions:` and what stands below it: what it gives, and where the reading goes on."""
    number, _, bare = structure[index]
    value = re.sub(r"\s*#.*$", "", bare.split(":", 1)[1]).strip()
    held, after = below(structure, index)
    given = {}
    if re.fullmatch(r"\{ *\}", value):
        if held:
            refused.append((held[0][0], FORM))
    elif value or not held:
        refused.append((number, FORM))
    else:
        for line, deep, text in held:
            found = re.fullmatch(r"([a-z][a-z-]*): +(none|read|write)(?: +#.*)?", text)
            if deep != held[0][1] or not found or found.group(1) in given:
                refused.append((line, FORM))
            else:
                given[found.group(1)] = found.group(2)
    return given, after


def read_events(structure, index, refused):
    """Reads `on:` and what stands below it: the events that start the workflow, and where the reading goes on."""
    number, _, bare = structure[index]
    held, after = below(structure, index)
    events = set()
    if re.sub(r"\s*#.*$", "", bare.split(":", 1)[1]).strip() or not held:
        refused.append((number, EVENTS))
    for line, deep, text in held:
        if deep > held[0][1]:
            continue  # What narrows an event stands below it.
        found = re.fullmatch(r"([a-z][a-z_]*):.*", text)
        if deep < held[0][1] or not found or found.group(1) in events:
            refused.append((line, EVENTS))
        else:
            events.add(found.group(1))
    return events, after


def read_jobs(structure, index, jobs, seen, refused):
    """Reads the jobs of a workflow, each with its own `permissions:` where it has one."""
    names = structure[index][1] if index < len(structure) else 0
    while index < len(structure) and structure[index][1] > 0:
        number, indentation, bare = structure[index]
        name = re.fullmatch(r"([A-Za-z_][A-Za-z0-9_-]*):(?: +#.*)?", bare)
        index += 1
        if indentation != names or not name or name.group(1) in jobs:
            refused.append((number, "a job that the gate cannot read"))
            continue
        job = name.group(1)
        jobs[job] = None
        keys = structure[index][1] if index < len(structure) else 0
        while index < len(structure) and structure[index][1] > names:
            line, deep, text = structure[index]
            key = KEYED.match(text) if deep == keys else None
            if deep < keys:
                refused.append((line, "the indentation of a job cannot be read"))
                index += 1
            elif key and key.group(1) == "permissions":
                if jobs[job] is not None:
                    refused.append((line, "`permissions:` stands twice in a job"))
                seen.add(line)
                jobs[job], index = read_permissions(structure, index, refused)
            else:
                index += 1
    return index


def names_read(expression):
    """The names that an expression of a workflow reads.

    None where it holds more than names, texts in quotes and comparisons: a call, an index,
    a number, or one of the words `true`, `false` and `null`. What such an expression reads
    cannot be said with certainty.
    """
    rest = re.sub(r"'(?:[^']|'')*'", " ", expression)
    names = NAME.findall(rest)
    if re.sub(r"==|!=|&&|\|\||!|\s", "", NAME.sub(" ", rest)) or any(name.lower() in ("true", "false", "null") for name in names):
        return None
    return names


def rule_actions_pinned(tree):
    """Every action of a workflow is named by a commit."""
    findings = []
    for path, _, text in workflows(tree):
        for number, named in read_workflow(text).uses:
            if not re.fullmatch(r"[^@\s]+@[0-9a-f]{40}", named):
                findings.append((f"{path}:{number}", f"`uses: {named}` does not name a commit by its forty characters"))
    return findings


def rule_workflows(tree, allowed=None, readable=None, commits=None):
    """A workflow may do what the list gives it, and nothing more."""
    allowed = WORKFLOWS if allowed is None else allowed
    readable = READABLE if readable is None else readable
    commits = ACTIONS if commits is None else commits
    findings = []
    for path, name, text in workflows(tree):
        read = read_workflow(text)
        for number, key in read.keys:
            if key == "secrets":
                findings.append((f"{path}:{number}", "a secret is used, or the token of the run: no workflow of regn names one"))
            elif key == "continue-on-error":
                findings.append((f"{path}:{number}", "`continue-on-error`: a step or a job that fails must fail the run"))
        for number, expression, script in read.expressions:
            where = f"{path}:{number}"
            names = names_read(expression)
            if SECRET.search(expression):
                findings.append((where, "a secret is used, or the token of the run: no workflow of regn names one"))
            elif names is None:
                findings.append((where, f"the expression `{expression}` holds more than names, texts in quotes and comparisons: the gate cannot say what it reads"))
            else:
                for read_name in names:
                    if not any(re.fullmatch(pattern, read_name) for pattern in (readable["anywhere"] if script else readable["anywhere"] + readable["outside scripts"])):
                        place = " in a script" if script else ""
                        findings.append((where, f"an expression reads `{read_name}`{place}, which the list of what a workflow may read does not hold"))
        if name not in allowed:
            findings.append((path, "the list of what a workflow may do does not name this file"))
            continue
        findings += [(f"{path}:{number}", what) for number, what in read.refused]
        if read.refused:
            continue  # What cannot be read is not judged.
        may = allowed[name]
        if read.events is None:
            findings.append((path, "the gate finds no `on:` in this workflow"))
        elif read.events != may["on"]:
            findings.append((path, f"the workflow starts on {', '.join(sorted(read.events))}, and the list names {', '.join(sorted(may['on']))}"))
        for number, named in read.uses:
            action, _, commit = named.partition("@")
            if action not in may["actions"]:
                findings.append((f"{path}:{number}", f"the action `{action}` is not on the list of what this workflow may use"))
            elif commit != commits.get(action):
                findings.append((f"{path}:{number}", f"the action `{action}` is named at another commit than the list of actions holds for it: an action moves in one change, of the list and of every workflow"))
        if read.top is None:
            findings.append((path, "the workflow has no `permissions:` at its top"))
        if not read.jobs:
            findings.append((path, "the gate finds no job in this workflow"))
        for job, own in read.jobs.items():
            given = may["jobs"].get(job, may["jobs"].get("*"))
            if given is None:
                findings.append((path, f"the list of what a workflow may do does not name the job `{job}`"))
                continue
            for permission, level in (read.top or {}).items():
                if LEVELS[level] > LEVELS[given.get(permission, "none")]:
                    findings.append((path, f"the top of the file gives `{permission}: {level}`, which is more than the job `{job}` may have"))
            for permission, level in (own or {}).items():
                if LEVELS[level] > LEVELS[given.get(permission, "none")]:
                    findings.append((path, f"the job `{job}` has `{permission}: {level}`, which the list does not give it"))
    return findings


# --- the gate `repo` --------------------------------------------------------------------


FIRST_PAGE = "docs/src/introduction.md"


def rule_first_page(tree):
    """The first page of the book names the version of the workspace.

    From the first release on the site is built from a release tag, and not again before the
    next one. So its first page says which release its pages belong to.
    """
    page = tree.text(FIRST_PAGE)
    try:
        version = dict(manifests(tree))["Cargo.toml"]["workspace"]["package"]["version"]
    except (KeyError, TypeError):
        return []  # The rule for the workspace says what is wrong with the manifest.
    if page is None:
        return [(FIRST_PAGE, "the first page of the book is missing, or is not text")]
    named = set()
    for _, line, spans in read_markdown(page)[0]:
        # Outside code and comments: where a reader of the page sees it.
        for first, last in spans:
            line = line[:first] + " " * (last - first) + line[last:]
        named.update(re.findall(r"\bregn ([0-9]+\.[0-9]+\.[0-9]+)", line))
    findings = [(FIRST_PAGE, f"the page names `regn {other}`, and the version of the workspace is `{version}`") for other in sorted(named - {version})]
    if version not in named:
        findings.append((FIRST_PAGE, f"the page does not name `regn {version}`, the version of the workspace: the site is built from a release, and its first page says which one its pages belong to"))
    return findings


def rule_tags(tags, version_at=None):
    """A tag is a bare version, and it is the version of the commit that it stands on.

    `version_at` says which version the workspace has at a tag; None where that cannot be read.
    """
    findings = []
    for tag in sorted(tags):
        if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", tag):
            findings.append((f"the tag `{tag}`", "it is not a bare version: three numbers with dots between them"))
        elif version_at is not None and version_at(tag) != tag:
            found = version_at(tag)
            stands = f"on a commit whose workspace has the version `{found}`" if found else "on nothing whose `Cargo.toml` names a version"
            findings.append((f"the tag `{tag}`", f"it stands {stands}: a tag names the version of its commit, so that a release is what its tag says"))
    return findings


def version_at(root, tag):
    """The version that the workspace has at a tag; None where that cannot be read."""
    done = subprocess.run(
        ["git", "-C", str(root), "show", f"refs/tags/{tag}^{{commit}}:Cargo.toml"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    try:
        version = tomllib.loads(done.stdout.decode("utf-8"))["workspace"]["package"]["version"]
    except (ValueError, KeyError, TypeError):
        return None
    return version if done.returncode == 0 and isinstance(version, str) else None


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
    rule_plain_text,
    rule_private,
    rule_mod_rs,
    rule_tests_in_test_files,
    rule_lints_inherited,
    rule_one_workspace,
    rule_manifests,
    rule_first_page,
    rule_one_attribute,
    rule_shipped_code,
    rule_panic_caught,
    rule_no_cargo_folder,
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
    for where, what in rule_tags(tags_of(run.root), lambda tag: version_at(run.root, tag)):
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
        named = {}
        for key, value in attrs:
            named.setdefault(key, value)  # Of two attributes of one name a browser takes the first.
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
        # A set of pictures: each entry is an address, and then how large the picture is.
        for entry in (named.get("srcset") or "").split(","):
            if entry.strip():
                self.references.append(entry.split()[0])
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


# The aim of a link, read from the end of its words: so the words may hold brackets and a
# picture, and may begin on the line before. An aim may hold one pair of parentheses.
INLINE_LINK = re.compile(r"\]\(\s*<?((?:[^()\s<>]|\([^()\s]*\))+)>?[^)]*\)")
LINK_DEFINITION = re.compile(r" {0,3}\[(?!\^)[^\]]+\]:\s*<?([^\s>]+)>?")
# A fence, wherever it stands in its line: what stands before it, its run, and what follows.
FENCE = re.compile(r"([ \t]*)(`{3,}|~{3,})(.*)$")
# The beginning of a block of HTML that may hold empty lines, other than a comment.
RAW_HTML = re.compile(r" {0,3}<(?:(?:pre|script|style|textarea)(?:[ \t>]|$)|\?|![A-Za-z]|!\[CDATA\[)", re.IGNORECASE)


def spans_of(line):
    """The spans of code of a line: where each begins and ends. With them, why the line cannot be read, or None.

    A span stands between two runs of backticks of one length, on one line.
    """
    spans, index = [], 0
    while True:
        start = line.find("`", index)
        if start < 0:
            return spans, None
        if start and line[start - 1] == "\\":
            return spans, "a backtick follows a backslash: the gate cannot say whether a span of code begins there"
        if re.search(r"<[A-Za-z/!?][^>]*$|\]\([^)]*$", line[index:start]):
            return spans, "a backtick stands inside a tag of HTML, an address in angle brackets or the aim of a link: the gate cannot say whether a span of code begins there"
        length = len(line) - start - len(line[start:].lstrip("`"))
        search = start + length
        while True:
            close = line.find("`", search)
            if close < 0:
                return spans, "a run of backticks has no partner of its length on its line: the gate reads a span of code on one line"
            run = len(line) - close - len(line[close:].lstrip("`"))
            if run == length:
                break
            search = close + run
        spans.append((start, close + length))
        index = close + length


def read_markdown(text):
    """Reads a Markdown text in the house form: RFC 001, section 6.2.

    Returns the lines outside code and comments, each as (number, line, spans of code), and
    what the reader refuses, each as (number, why). The reader is no renderer. It knows one
    form of a block of code, of a span of code and of a comment, and refuses the forms of
    which it cannot say what a reader of the page would see.
    """
    lines, refused = [], []
    block = None  # A block of code: the character of its fence, its length, its depth, its line, whether it is in the house form.
    comment = None  # A comment: the line where it began.
    empty = True  # Whether the line above is empty. The beginning of the text is.
    for number, line in numbered(text):
        fence = FENCE.match(line)
        before = len(fence.group(1)) if fence and set(fence.group(1)) <= {" "} else None  # The depth of a fence that only spaces precede.
        if block is not None:
            char, length, depth, _, plain = block
            closes = bool(fence) and fence.group(2)[0] == char and len(fence.group(2)) >= length and not fence.group(3).strip()
            if not plain:
                block = None if closes else block  # The block was refused where it began: nothing more is said of it.
            elif depth and line.strip() and len(line) - len(line.lstrip(" ")) < depth:
                refused.append((number, "a line of a block of code stands to the left of the block's fence: the gate cannot say whether the block ends there"))
            elif closes and before is not None and before <= 3:
                block = None
            elif closes and depth:
                refused.append((number, "a fence stands deeper than three spaces, in a block whose own fence is indented: the gate cannot say whether the block ends there"))
            empty = False
            continue
        if comment is not None:
            comment = None if "-->" in line else comment
            empty = False
            continue
        if re.match(r" {0,3}<!--", line):
            if not empty:
                refused.append((number, "a comment follows a line of text: it begins after an empty line, so that every reader takes it for a comment"))
            comment = None if "-->" in line else number
        elif fence and not (fence.group(2)[0] == "`" and "`" in fence.group(3)):
            if before is None or before > 3:
                refused.append((number, "a fence stands deeper than three spaces: the gate reads a block of code between two fences that stand no deeper"))
            elif not empty:
                refused.append((number, "a fence follows a line of text: a block of code begins after an empty line, so that every reader takes it for one"))
            house = before is not None and before <= 3 and empty
            block = (fence.group(2)[0], len(fence.group(2)), before or 0, number, house)
        else:
            if RAW_HTML.match(line):
                refused.append((number, "a block of HTML begins that may hold empty lines: the gate cannot say where it ends"))
            spans, why = spans_of(line)
            if not why and line.lstrip().startswith("|") and any(re.search(r"(?<!\\)\|", line[first:last]) for first, last in spans):
                why = "a span of code in a row of a table holds a pipe that no backslash precedes: one renderer ends the cell there, and another does not"
            if why:
                refused.append((number, why))
            lines.append((number, line, spans))
        empty = not line.strip()
    if block is not None and block[4]:
        refused.append((block[3], "a block of code does not end"))
    if comment is not None:
        refused.append((comment, "a comment does not end"))
    return lines, refused


def outside_code(text):
    """The lines of a Markdown text that stand outside its blocks of code and its comments: number, and line."""
    for number, line, _ in read_markdown(text)[0]:
        yield number, line


def links_of(text):
    """The links of a Markdown text: line, and where the link leads. Code is not read.

    A link is read in its plain forms: `[words](aim)`, with the aim on one line, and `[name]: aim`.
    """
    for number, line, spans in read_markdown(text)[0]:
        for first, last in spans:
            line = line[:first] + " " * (last - first) + line[last:]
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
        findings += [(f"{path}:{number}", why) for number, why in read_markdown(tree.text(path) or "")[1]]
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
    code, text = run.output(argv, env=dict(os.environ, MDBOOK_OUTPUT__HTML__SITE_URL="/docs/", NO_COLOR="1"))
    text = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", text)  # The words are read, whatever colours a terminal would give them.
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
        if parts[0] != "rfcs" or parts[1:] == ("README.md",) or parts[2:] == (".gitkeep",) and parts[1] in (*STATES, "handoffs"):
            continue
        if len(parts) < 3 or parts[1] not in STATES:
            if not (len(parts) > 3 and parts[1] == "handoffs") and not (len(parts) == 3 and parts[1] == "templates"):
                findings.append((path, "the RFC folder has no place for this file: an RFC stands in the folder of its state, a handoff in a folder of its own under `handoffs/`, and a template in `templates/`"))
            continue
        name = "/".join(parts[2:])
        found = re.fullmatch(r"([0-9]{3})-[a-z0-9]+(?:-[a-z0-9]+)*\.md", name)
        if not found:
            findings.append((path, "the name is not of the form `NNN-slug.md`"))
            continue
        present.add(path)
        stems.add(name[: -len(".md")])
        numbers.setdefault(found.group(1), []).append(path)
        findings += [(f"{path}:{number}", why) for number, why in read_markdown(tree.text(path) or "")[1]]
        lines = (re.match(r"\*\*Status\.\*\*[ \t]*(.*)$", line) for _, line in outside_code(tree.text(path) or ""))
        status = next((found.group(1).strip() for found in lines if found), None)
        words = STATES[parts[1]]
        if status is None:
            findings.append((path, "the file has no line `**Status.**`"))
        elif not re.match(r"(?:" + "|".join(words) + r")(?![A-Za-z0-9])", status):
            findings.append((path, f"the status `{status}` does not match the folder `{parts[1]}/`: there it begins with {' or '.join(words)}"))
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
    (run.root / "target").mkdir(exist_ok=True)
    held, why = heavy.try_lock(run.root / "target" / "proof.lock")
    if why == "held":
        raise Failed("another proof runs in this folder: the two would remove each other's copies")
    try:
        return prove_all(run, started)
    finally:
        if held is not None:
            os.close(held)


def prove_all(run, started):
    """Runs the tests of the scripts, and every gate on each of its planted faults."""
    passed = run.command([sys.executable, "-B", "-m", "unittest", "discover", "-s", "tools/tests"]) == 0

    fixtures = run.root / "tools" / "fixtures"
    for path in strays(fixtures):
        run.finding(f"tools/fixtures/{path}", "this file is no part of a planted fault: nothing reads it")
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


def strays(fixtures):
    """The files under the folder of planted faults that are no part of one: nothing would read them."""
    found = []
    for file in sorted(path for path in fixtures.rglob("*") if path.is_file()) if fixtures.is_dir() else []:
        parts = file.relative_to(fixtures).parts
        whole = len(parts) == 3 and parts[2] in ("expect", "tags", "relock", "not-text")
        if not whole and not (len(parts) > 3 and parts[2] in ("add", "append")):
            found.append("/".join(parts))
    return found


def expected_cases(root):
    """The planted faults that must exist: those of CASES, and one for each lint."""
    wanted = {gate: set(cases) for gate, cases in CASES.items()}
    lints = workspace_manifest(root).get("workspace", {}).get("lints", {})
    wanted["lint"] = wanted.get("lint", set()) | {name.replace("_", "-") for group in lints.values() for name in group}
    return wanted


def prove(root, gate, case):
    """Runs a gate on a copy of the repository with one planted fault.

    Returns None when the gate failed and named the fault, and otherwise the reason why the
    fault proves nothing. The file `expect` holds the words that name the fault, and the
    gate must say every line of it. A copy that proved its case is removed; another one stays.
    """
    try:
        expect = [line.strip() for line in (case / "expect").read_text(encoding="utf-8").splitlines() if line.strip()]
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
    missing = next((words for words in expect if words not in done.stdout), None)
    if missing is not None:
        tail = "\n".join("    " + line for line in lines[-12:])
        return f"the gate failed without the words `{missing}`. {kept}. Its last lines:\n{tail}"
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
            # Byte for byte: a planted fault may be a character that reading as text would change.
            target = copy / source.relative_to(append)
            before = target.read_bytes()
            if before and not before.endswith(b"\n"):
                before += b"\n"
            target.write_bytes(before + source.read_bytes())
    if (case / "not-text").is_file():
        # A file that is not text cannot be kept among the planted faults: the gate `repo`
        # would find it there. So the case names the files, and a NUL byte is put at the end of each.
        for name in (case / "not-text").read_text(encoding="utf-8").split():
            with open(copy / name, "ab") as file:
                file.write(b"\0")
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


def plan_prepush(changed, packages, gone=()):
    """Decides what `prepush` runs, from the files that differ from the remote `main`.

    `changed` is None where the difference cannot be found, and `gone` holds the files
    among them that are no longer at their place. Returns three things: the crates to lint
    and to test, which is None for the whole workspace; whether the book is checked; and
    the lines that say what was decided, and why.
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
    removed = min(gone, default=None)
    if page:
        why.append(f"book: because `{page}` changed")
    elif removed:
        why.append(f"book: because `{removed}` is gone from its place, and a page may lead there")
    else:
        why.append("book: not run, because no Markdown file and nothing under `docs/` changed, and no file is gone from its place")
    return crates, page is not None or removed is not None, why


def guard_wanted(environment, lock=None):
    """Says whether `prepush` runs its heavy steps through the guard: RFC 001, section 7.10.

    Not inside a guarded run, which would wait for its own lock; and not in CI, where the
    rules for a developer's machine do not apply. CI is where the variable `CI` holds
    `true`: any other text there is no reason to leave a machine unguarded.
    """
    return not heavy.inside_a_guarded_run(environment, lock) and environment.get("CI") != "true"


def changed_files(root):
    """The files that differ between the remote `main` and the commit that is checked out, and those of them that are gone.

    A file that was moved is gone from one place and new in another: both places are named.
    None where the difference cannot be found.
    """
    done = subprocess.run(
        ["git", "-C", str(root), "diff", "--name-status", "--no-renames", "-z", "origin/main", "HEAD"],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    if done.returncode != 0:
        return None
    # What Git prints: for each file what happened to it, and then its name.
    fields = iter(raw.decode("utf-8", errors="replace") for raw in done.stdout.split(b"\0") if raw)
    changed, gone = [], set()
    for kind, path in zip(fields, fields):
        changed.append(path)
        if kind == "D":
            gone.add(path)
    return changed, gone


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

    changed, gone = changed_files(run.root) or (None, set())
    everything = changed is None or any(touches_everything(path) for path in changed)
    crates, book, why = plan_prepush(changed, [] if everything else packages_of(run), gone)
    session = None
    if guard_wanted(os.environ):
        try:
            # The guard says its sentences as lines of this run. Where nobody reads them any
            # more, the guard goes on guarding: the gate notices at its own next line.
            session = heavy.Session(lambda sentence: run.write(f"heavy: {sentence}"))
        except heavy.Refused as refusal:
            raise Failed(f"the guard for heavy runs does not start: {refusal}") from None
    why.append("the heavy steps run through the guard" if session else "the heavy steps run without the guard: this is CI, or it is inside a guarded run")
    for line in why:
        run.say(f"prepush: {line}")

    # One session for the whole of it: one lock, one wait for the machine, and one cost.
    # This run holds it as well, so that its own heavy step, the proof, goes through it.
    run.session = session
    with session or nullcontext():
        try:
            results = prepush_steps(run, session, crates, book)
        finally:
            if session:
                try:
                    run.say(f"heavy: {session.cost()}")  # Also after an interrupt: the cost was paid.
                except Interrupted:
                    pass  # Nobody reads it any more. What ended the run stays what it was.
    return summary(run, results)


def prepush_steps(run, session, crates, book):
    """Runs the gates that `prepush` decided on, and returns what each said."""
    results = [("fmt", run_gate("fmt", run.root))]
    if crates is None or crates:
        results.append(("lint", run_gate("lint", run.root, session=session, crates=crates)))
        results.append(("test", run_gate("test", run.root, session=session, crates=crates)))
    results.append(("repo", run_gate("repo", run.root)))
    results.append(("rfcs", run_gate("rfcs", run.root)))
    if book:
        results.append(("book", run_gate("book", run.root)))
    if crates is None and session:
        # The proof is one guarded run. Its many small runs find the mark of the guard and
        # the lock that this session holds, and are not guarded a second time.
        proof = [sys.executable, "-B", str(SCRIPT), "proof", "--root", str(run.root)]
        results.append(("proof", run.command(proof, heavy_step=True) == 0))
    elif crates is None:
        results.append(("proof", run_gate("proof", run.root)))
    return results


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


def asked_to_end(number, _frame):
    """A request to end is answered as an interrupt is: no gate says anything."""
    raise Interrupted(number)


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="backslashreplace")  # No character ends a gate for want of an encoding.
    if hasattr(signal, "SIGTERM") and signal.getsignal(signal.SIGTERM) == signal.SIG_DFL:
        signal.signal(signal.SIGTERM, asked_to_end)
    try:
        code = main(sys.argv[1:])
    except (KeyboardInterrupt, Interrupted) as interrupt:
        # No last line: an interrupted gate has neither passed nor failed. The script ends
        # as an interrupted program does, so that what started it stops as well.
        try:
            print("gate: interrupted. Nothing is said about the gate.", flush=True)
        except OSError:
            # Nobody reads the gate any more. Python would try once more at its end, and complain.
            os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
        heavy.end_by(getattr(interrupt, "number", signal.SIGINT))
    sys.exit(code)
