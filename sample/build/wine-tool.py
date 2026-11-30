"""Pass CMake's host paths to a Windows SDK or MSVC tool under Wine."""

import os
import re
import subprocess
import sys


PATH_OPTION = re.compile(r"^((?:[/\-](?:i|fo|fd|fe|fp)|/(?:out|def|pdb|implib|libpath|manifestfile):)|@)(.+)$", re.I)


def windows_path(path):
    prefix = "Z:" if path.startswith("/") else ""
    return prefix + path.replace("/", "\\")


def windows_argument(arg):
    option = PATH_OPTION.fullmatch(arg)
    if option:
        prefix, path = option.groups()
        return prefix + windows_path(path)
    if arg.startswith("/") and "/" in arg[1:]:
        return windows_path(arg)
    return arg


def run_compiler(command):
    # Ninja needs host paths to track the headers reported by /showIncludes.
    os.environ.setdefault("VSLANG", "1033")
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as compiler:
        for line in compiler.stdout:
            if line.startswith(b"Note: including file:"):
                prefix, drive, path = line.partition(b"Z:\\")
                if drive:
                    line = prefix + b"/" + path.replace(b"\\", b"/")
            sys.stdout.buffer.write(line)
        return compiler.wait()


if __name__ == "__main__":
    wine, tool, *args = sys.argv[1:]
    os.environ.setdefault("WINEDEBUG", "-all")
    command = [wine, tool, *(windows_argument(arg) for arg in args)]
    if any(arg.lower() in ("/showincludes", "-showincludes") for arg in args):
        sys.exit(run_compiler(command))
    os.execv(wine, command)
