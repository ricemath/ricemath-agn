"""Build and replay the Java jar using only local tools and native build outputs."""

import os
import platform
import runpy
import shutil
import subprocess
import tempfile
from contextlib import chdir
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
check = runpy.run_path(str(ROOT / "tools/check_java_maven.py"))["check"]


def run(*args: str, cwd: Path = ROOT, env: dict[str, str] | None = None) -> None:
    """Run a focused build or Java check, preserving its exit status."""
    if not args or args[0] not in {"nice", "javac", "jar", "java"}:
        message = "Java jar gate requires a known build or Java tool"
        raise ValueError(message)
    executable = shutil.which(args[0])
    if executable is None:
        message = f"Java jar gate tool is missing: {args[0]}"
        raise FileNotFoundError(message)
    # This gate runs on POSIX hosts. Spawn the resolved tool directly without a shell.
    with chdir(cwd):
        pid = os.posix_spawn(
            executable, [executable, *args[1:]], os.environ if env is None else env
        )
    _, status = os.waitpid(pid, 0)
    returncode = os.waitstatus_to_exitcode(status)
    if returncode:
        raise subprocess.CalledProcessError(returncode, args)


def main() -> None:
    """Package this platform and verify replay, overrides, and shutdown cleanup."""
    check(ROOT)
    os_name = {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}[platform.system()]
    arch = {"AMD64": "x86_64", "x86_64": "x86_64", "arm64": "aarch64", "aarch64": "aarch64"}[
        platform.machine()
    ]
    filename = {
        "linux": "libricemath_agn_capi.so",
        "macos": "libricemath_agn_capi.dylib",
        "windows": "ricemath_agn_capi.dll",
    }[os_name]
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    if not target.is_absolute():
        target = ROOT / target
    library = target / "debug" / filename
    if not library.is_file():
        run(
            "nice",
            "-n",
            "10",
            "cargo",
            "build",
            "-j",
            "2",
            "--offline",
            "--locked",
            "-p",
            "ricemath-agn-capi",
        )
    with tempfile.TemporaryDirectory(prefix="agn-java-jar-") as temporary:
        work = Path(temporary)
        classes, tests, resources, scratch = (
            work / name for name in ("classes", "tests", "resources", "scratch")
        )
        for directory in (classes, tests, resources, scratch):
            directory.mkdir()
        sources = sorted((ROOT / "java/src").rglob("*.java")) + sorted(
            (ROOT / "java/generated").rglob("*.java")
        )
        run(
            "javac",
            "--release",
            "22",
            "-Xlint:all",
            "-Werror",
            "-d",
            str(classes),
            *map(str, sources),
        )
        native = resources / "native" / f"{os_name}-{arch}"
        native.mkdir(parents=True)
        shutil.copyfile(library, native / filename)
        metadata = resources / "META-INF"
        metadata.mkdir()
        for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
            shutil.copyfile(ROOT / name, metadata / name)
        jar = work / "ricemath-agn.jar"
        run(
            "jar",
            "--create",
            "--file",
            str(jar),
            "-C",
            str(classes),
            ".",
            "-C",
            str(resources),
            ".",
        )
        run(
            "javac",
            "--release",
            "22",
            "-Xlint:all,-processing",
            "-Werror",
            "-cp",
            str(jar),
            "-d",
            str(tests),
            *map(str, sorted((ROOT / "java/test").rglob("*.java"))),
        )
        env = {
            key: value
            for key, value in os.environ.items()
            if key
            not in {
                "RMJ_LIBRARY",
                "LD_LIBRARY_PATH",
                "DYLD_LIBRARY_PATH",
                "JAVA_TOOL_OPTIONS",
                "JDK_JAVA_OPTIONS",
                "_JAVA_OPTIONS",
            }
            and not key.startswith("RICEMATH_")
        }
        command = (
            "java",
            "--enable-native-access=ALL-UNNAMED",
            f"-Djava.io.tmpdir={scratch}",
            f"-Dricemath.root={ROOT}",
            "-cp",
            str(jar) + os.pathsep + str(tests),
        )
        for name in (
            "ReplayTest",
            "CoverageTest",
            "ErrorsTest",
            "ThreadsTest",
            "ConfigTest",
            "ReadmeTest",
            "LoaderTest",
        ):
            run(*command, "com.ricemath.agn." + name, cwd=work, env=env)
        run(
            *command[:2],
            "-Dos.name=Linux",
            "-Dos.arch=unsupported",
            *command[2:],
            "com.ricemath.agn.LoaderTest",
            "missing",
            cwd=work,
            env=env,
        )
        run(
            *command[:2],
            f"-Dricemath.agn.library={library}",
            *command[2:],
            "com.ricemath.agn.LoaderTest",
            cwd=work,
            env=env | {"RMJ_LIBRARY": str(work / "absent")},
        )
        run(
            *command,
            "com.ricemath.agn.LoaderTest",
            cwd=work,
            env=env | {"RMJ_LIBRARY": str(library)},
        )
        run(
            *command[:2],
            f"-Dricemath.agn.library={work / 'absent'}",
            *command[2:],
            "com.ricemath.agn.LoaderTest",
            "invalid",
            cwd=work,
            env=env | {"RMJ_LIBRARY": str(library)},
        )
        if any(scratch.iterdir()):
            message = "native extraction was not cleaned up at JVM shutdown"
            raise AssertionError(message)
    print("Java jar gate: PASS (jar replay, version, overrides, unsupported platform, cleanup)")


if __name__ == "__main__":
    main()
