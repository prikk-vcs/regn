#!/usr/bin/env python3
"""The gates of regn.

    python3 -B tools/gate.py NAME [--root DIRECTORY]

A gate holds one rule of the project. Its last line says PASSED or FAILED, and its exit code
is 0 or 1. A gate that lacks a tool, or finds it in another version than tools/versions
names, fails and says which tool: it never skips.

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

import json
import os
import re
import shlex
import shutil
import stat
import subprocess
import time
import tomllib
import traceback
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parent.parent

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

# The planted faults that must exist, by gate. The gate `lint` has one more for each lint
# of the workspace: its folder is the lint's name with hyphens.
CASES = {
    "fmt": {"a-line-that-is-not-formatted"},
    "test": {"a-test-that-fails"},
    "msrv": {"a-call-newer-than-the-lowest-version"},
    "doc": {"a-link-that-leads-nowhere"},
    "deps": {"a-licence-that-is-not-allowed", "a-tool-in-another-version"},
    "layers": {"a-dependency-that-its-row-forbids", "a-crate-that-the-table-does-not-name"},
}


class Failed(Exception):
    """A gate cannot pass, for the reason that the message gives."""


class Run:
    """One run of one gate on one root."""

    def __init__(self, name, root):
        self.name = name
        self.root = root
        self.findings = 0

    def say(self, text=""):
        print(text, flush=True)

    def finding(self, where, what):
        """Reports one thing that the gate found, and fails the gate."""
        self.findings += 1
        self.say(f"{self.name}: {where}: {what}")

    def command(self, argv, env=None):
        """Runs a command in the root, with its output going where ours goes."""
        self.say("$ " + shlex.join(argv))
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
    return run.command(argv) == 0


def gate_test(run, crates=None):
    """the tests pass"""
    need_compiler(run)
    return run.command(["cargo", "test", *scope(crates), "--locked"]) == 0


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
    copy_repository(root, copy)
    plant(case, copy)

    env = dict(os.environ, CARGO_TERM_COLOR="never", NO_COLOR="1", CARGO_TARGET_DIR=str(copy / "target"))
    done = subprocess.run(
        [sys.executable, "-B", str(Path(__file__).resolve()), gate, "--root", str(copy)],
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
            git(copy, "tag", name, made.stdout.decode("ascii").strip())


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


# --- running a gate ---------------------------------------------------------------------

GATES = {
    "fmt": gate_fmt,
    "lint": gate_lint,
    "test": gate_test,
    "msrv": gate_msrv,
    "doc": gate_doc,
    "deps": gate_deps,
    "layers": gate_layers,
    "proof": gate_proof,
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


def run_gate(name, root, **options):
    """Runs one gate, prints its last line, and says whether it passed."""
    run = Run(name, root)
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
    sys.exit(main(sys.argv[1:]))
