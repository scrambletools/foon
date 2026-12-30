#!/usr/bin/env python3
"""Puts an app's released PKGBUILD into a checkout of omarchy-pkgs, the
recipes of Omarchy's package repository, and writes the link that opens
the filled-in form of the pull request with it.

    omarchy-recipe.py add --package NAME --recipe DIR --pkgs CHECKOUT
                          [--previous DIR] [--rebuild-on LIBRARY...]
                          [--optional "PACKAGE: REASON"...]
    omarchy-recipe.py current --package NAME --pkgs CHECKOUT
    omarchy-recipe.py link --package NAME --recipe DIR --about FILE
                          --head OWNER:REPO:BRANCH --kind KIND [--tested TEXT]

add copies the PKGBUILD in DIR, and the install script it names, to
pkgbuilds/NAME, for the architectures Omarchy has. The first time it also
writes .omarchy/package.json, which has Omarchy's bot follow the app's
GitHub releases by itself, and names each --rebuild-on, whose new versions
have Omarchy build the same version of the app again. After that Omarchy's
own package.json stays, and add is only for what the bot cannot do: a
changed recipe. Each
--optional is only suggested by Omarchy's recipe, for that reason, where
the released one may require it. It stops when Omarchy has a later version,
or this one with the same recipe, and warns when its maintainers changed
the recipe since --previous, the released recipe of the version they have,
as add would undo that. It prints "new", "update", or "recipe" where only
the recipe changed.

current prints the version Omarchy has, or nothing.

link only prints the link: nothing here opens a pull request. The text is
FILE's for a new package, KIND being what add printed, then what --tested says.
"""

import argparse
import difflib
import json
import re
import shutil
import sys
import urllib.parse
from pathlib import Path

UPSTREAM = "omacom/omarchy-pkgs"
BRANCH = "master"
ARCHES = ("x86_64", "aarch64")
TAGS = r"v(?P<version>[0-9]+(?:\.[0-9]+)*)"


def field(recipe, name):
    """A plain scalar of a PKGBUILD, or None."""
    found = re.search(rf"^{name}=(.*)$", recipe, re.M)
    return found.group(1).strip("'\"") if found else None


def number(version):
    if not re.fullmatch(r"\d+(\.\d+)*", version or ""):
        sys.exit(f"not a released version: {version}")
    return tuple(int(part) for part in version.split("."))


def suggest(recipe, optional):
    for text in reversed(optional):
        name = re.escape(text.split(":")[0])
        recipe = re.sub(
            rf"^(depends=\([^)]*?)\s*'{name}(?:[<>=][^']*)?'", r"\1", recipe, flags=re.M)
        if re.search(rf"^optdepends=\([^)]*'{name}[:<>=']", recipe, re.M):
            continue
        recipe, added = re.subn(
            r"^optdepends=\(", lambda _: f"optdepends=('{text}'\n            ", recipe, count=1, flags=re.M)
        if not added:
            sys.exit("the PKGBUILD has no optdepends=()")
    return recipe


def for_omarchy(recipe):
    """The released recipe, for the architectures Omarchy builds."""
    found = re.search(r"^arch=\(([^)]*)\)", recipe, re.M)
    if not found:
        sys.exit("the PKGBUILD has no arch=()")
    has = re.findall(r"[\w-]+", found.group(1))
    if has != ["any"]:
        has = [arch for arch in ARCHES if arch in has]
        if not has:
            sys.exit("the PKGBUILD is for none of Omarchy's architectures")
    line = "arch=(" + " ".join(f"'{arch}'" for arch in has) + ")"
    return recipe[: found.start()] + line + recipe[found.end() :]


def files(directory, optional=()):
    """What Omarchy gets of the recipe in directory: name to text."""
    recipe = (directory / "PKGBUILD").read_text()
    if re.search(r"^\s*(\w+sums(_\w+)?=\()?\s*'SKIP'", recipe, re.M):
        sys.exit("the PKGBUILD leaves a checksum out: use the one of a release")
    result = {"PKGBUILD": suggest(for_omarchy(recipe), optional)}
    install = field(recipe, "install")
    if install:
        result[install] = (directory / install).read_text()
    return result


def current(package, pkgs):
    path = pkgs / "pkgbuilds" / package / "PKGBUILD"
    return field(path.read_text(), "pkgver") if path.exists() else None


def warn_changes(previous, target, optional):
    """Says what Omarchy changed in the recipe we sent them last."""
    for name, text in files(previous, optional).items():
        path = target / name
        theirs = path.read_text() if path.exists() else ""
        diff = list(difflib.unified_diff(
            without_release(text).splitlines(), without_release(theirs).splitlines(), f"released/{name}", f"omarchy/{name}", lineterm=""))
        if diff:
            print(f"::warning::Omarchy changed {name} since the version they have was "
                  "released. The new recipe undoes that: carry it over first where it matters.",
                  file=sys.stderr)
            print("\n".join(diff), file=sys.stderr)


def without_release(recipe):
    return re.sub(r"^pkgrel=.*$", "", recipe, flags=re.M)


def follow(recipe):
    """The watch by which Omarchy's bot follows the app's releases."""
    found = re.fullmatch(r"https://github\.com/([\w.-]+/[\w.-]+)", field(recipe, "url") or "")
    if not found:
        sys.exit("the PKGBUILD's url is no GitHub repository to follow")
    return {"watch": {"github": found.group(1), "pattern": TAGS}}


def add(args):
    target = args.pkgs / "pkgbuilds" / args.package
    new = files(args.recipe, args.optional)
    if field(new["PKGBUILD"], "pkgname") != args.package:
        sys.exit(f"the PKGBUILD is not {args.package}'s")
    version = field(new["PKGBUILD"], "pkgver")
    has = current(args.package, args.pkgs)
    kind = "update" if has else "new"
    if has and number(has) > number(version):
        sys.exit(f"Omarchy has {args.package} {has}, which is later than {version}")
    if has and number(has) == number(version):
        kind = "recipe"
        theirs = (target / "PKGBUILD").read_text()
        others = all((target / name).exists() and (target / name).read_text() == text
                     for name, text in new.items() if name != "PKGBUILD")
        if others and without_release(theirs) == without_release(new["PKGBUILD"]):
            sys.exit(f"Omarchy has {args.package} {has} with this recipe")
        release = int(field(theirs, "pkgrel").split(".")[0]) + 1
        new["PKGBUILD"] = re.sub(r"^pkgrel=.*$", f"pkgrel={release}", new["PKGBUILD"], flags=re.M)
    if has and args.previous:
        warn_changes(args.previous, target, args.optional)
    (target / ".omarchy").mkdir(parents=True, exist_ok=True)
    for name, text in new.items():
        (target / name).write_text(text)
    metadata = target / ".omarchy" / "package.json"
    if not metadata.exists():
        about = {"source": "local", "upstream": follow(new["PKGBUILD"])}
        if args.rebuild_on:
            about["rebuild_on"] = args.rebuild_on
        metadata.write_text(json.dumps(about, indent=2) + "\n")
    elif json.loads(metadata.read_text()).get("sync") is False:
        print("::warning::Omarchy's package.json keeps its bot from following releases",
              file=sys.stderr)
    print(kind)


def link(args):
    recipe = (args.recipe / "PKGBUILD").read_text()
    version = field(recipe, "pkgver")
    release = f"[{version}]({field(recipe, 'url')}/releases/tag/v{version})"
    title, text = {
        "new": (f"Add {args.package} {version}", args.about.read_text().strip()),
        "update": (f"{args.package}: update to {version}",
                   f"Updates {args.package} to {release}, whose recipe changed."),
        "recipe": (f"{args.package}: update the recipe of {version}",
                   f"Brings the recipe to the one released with {release}."),
    }[args.kind]
    parts = [text]
    if args.tested:
        parts.append(args.tested)
    query = urllib.parse.urlencode(
        {"expand": "1", "title": title, "body": "\n\n".join(parts)}, quote_via=urllib.parse.quote)
    print(f"https://github.com/{UPSTREAM}/compare/{BRANCH}...{args.head}?{query}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name, run in (("add", add), ("current", None), ("link", link)):
        command = commands.add_parser(name)
        command.set_defaults(run=run)
        command.add_argument("--package", required=True)
        if name != "link":
            command.add_argument("--pkgs", type=Path, required=True)
        if name != "current":
            command.add_argument("--recipe", type=Path, required=True)
        if name == "add":
            command.add_argument("--previous", type=Path)
            command.add_argument("--rebuild-on", nargs="+", metavar="LIBRARY")
            command.add_argument("--optional", nargs="+", default=[], metavar="PACKAGE: REASON")
        if name == "link":
            command.add_argument("--about", type=Path, required=True)
            command.add_argument("--head", required=True)
            command.add_argument("--kind", choices=("new", "update", "recipe"), required=True)
            command.add_argument("--tested")
    args = parser.parse_args()
    if args.run:
        args.run(args)
    else:
        print(current(args.package, args.pkgs) or "")


if __name__ == "__main__":
    main()
