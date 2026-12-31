#!/usr/bin/env python3
"""An Objective-C class name belongs to the whole process: of two plug-ins with the same one, the host gets no panel from the second.

  scripts/own_names.py set FILE KEY      gives the view classes in this program names made from KEY. Before it is signed
  scripts/own_names.py check BUNDLE...   fails if two of these bundles define a class of the same name

clap-wrapper ends the names of its two classes in the time it was compiled (vendor/clap-wrapper/build.rs), which is once for all the plug-ins here.
bundles.sh puts as many other digits there, from the plug-in, the format and the version: a host may load any two of those at once.
"""
import collections
import hashlib
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cores import AT_ONCE

NAME = re.compile(rb"(wrapAsAUV2_cocoaUI_(?:nsview_)?)(\d+)")
DIGITS = 19
# each class's own name; the factory's as the host is told it; and the view's in the text of an assertion
PLACES = 4


def own(path, key):
    program = path.read_bytes()
    slices = len(subprocess.run(["lipo", "-archs", path], capture_output=True, text=True, check=True).stdout.split())
    found = NAME.findall(program)
    if len(found) != PLACES * slices or any(len(digits) != DIGITS for _, digits in found):
        sys.exit(f"FAIL {path}: {len(found)} names of view classes where {PLACES * slices} were expected; has clap-wrapper changed?")
    new = str(int(hashlib.sha256(key.encode()).hexdigest(), 16))[:DIGITS].encode()
    path.write_bytes(NAME.sub(lambda m: m[1] + new, program))


def classes(bundle):
    """Of a program for two kinds of processor, those of both."""
    program = bundle / "Contents/MacOS" / bundle.stem
    names = set()
    for arch in subprocess.run(["lipo", "-archs", program], capture_output=True, text=True, check=True).stdout.split():
        text = subprocess.run(["otool", "-arch", arch, "-oV", program], capture_output=True, text=True, check=True).stdout
        here = set()
        for part in text.split("Contents of (")[1:]:
            if "__objc_classlist" in part.split(")")[0]:
                # a class's name, not those of its methods and variables, stands beside its `flags`
                here |= set(re.findall(r"^\s+flags\s+0x\w+.*?^\s+name\s+0x\w+ (\S+)", part, re.M | re.S))
        # none at all would mean that this has not understood what otool says
        if len([n for n in here if NAME.fullmatch(n.encode())]) != 2:
            sys.exit(f"FAIL {bundle.name}, {arch}: its two view classes were not found among {sorted(here)}")
        names |= here
    return names


def check(bundles):
    where = collections.defaultdict(list)
    with ThreadPoolExecutor(AT_ONCE) as pool:
        for bundle, names in zip(bundles, pool.map(classes, bundles)):
            for n in names:
                where[n].append(bundle.name)
    shared = {n: b for n, b in where.items() if len(b) > 1}
    for n, b in shared.items():
        print(f"FAIL {len(b)} bundles define the class {n}: {', '.join(b[:4])}")
    if shared:
        sys.exit(1)
    print(f"ok   {len(bundles)} bundles, and no two share a class")


if __name__ == "__main__":
    if sys.argv[1] == "set":
        own(Path(sys.argv[2]), sys.argv[3])
    else:
        check([Path(p) for p in sys.argv[2:]])
