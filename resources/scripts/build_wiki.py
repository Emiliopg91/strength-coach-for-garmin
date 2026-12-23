#!/usr/bin/env python3
"""Builds the pages of the GitHub wiki from the README and the wiki/ folder.

The wiki is a repository of its own, with a flat list of pages that take their title from the name of
the file and Home.md as the front one, so the pages are adapted:

- Each one is named after its title, which is left out of the page as GitHub already shows it.
- The README becomes the front page, and its documentation section the sidebar.
- The links to other pages point to the wiki, and those to images and other files to the repository.

Fails if a link leads nowhere or a page is missing from the documentation section of the README.

Usage: build_wiki.py OUTPUT_DIR [--repo OWNER/NAME] [--branch NAME]
"""
import argparse
import re
from pathlib import Path

from commons import PROJ_DIR

README = PROJ_DIR / "README.md"
WIKI_DIR = PROJ_DIR / "wiki"
IMAGES = {".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp"}
TITLE = re.compile(r"\A# (.+)\n+")
LINK = re.compile(r"\]\(([^)\s]+)\)")


def page_name(path: Path) -> str:
    """Name of the wiki page of the Markdown file at `path`."""
    if path == README:
        return "Home"
    title = TITLE.match(path.read_text(encoding="utf-8"))
    if not title:
        raise SystemExit(f"{path.name}: the first line is not a title")
    return re.sub(r"[^\w-]+", "-", title[1]).strip("-")


def adapt(text: str, source: Path, names: dict[Path, str], repo: str, branch: str) -> str:
    """The Markdown `text`, from the file `source`, with its links as the wiki needs them."""

    def link(match: re.Match) -> str:
        target, hash_, anchor = match[1].partition("#")
        if not target or re.match(r"[a-z]+:", target):
            return match[0]
        path = (source.parent / target).resolve()
        if not path.exists() or not path.is_relative_to(PROJ_DIR):
            raise SystemExit(f"{source.name}: broken link to {match[1]}")
        if path in names:
            url = f"https://github.com/{repo}/wiki/{names[path]}"
        else:
            relative = path.relative_to(PROJ_DIR).as_posix()
            if path.suffix.lower() in IMAGES:
                url = f"https://raw.githubusercontent.com/{repo}/{branch}/{relative}"
            else:
                url = f"https://github.com/{repo}/blob/{branch}/{relative}"
        return f"]({url}{hash_}{anchor})"

    return LINK.sub(link, text)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("output", type=Path)
    parser.add_argument("--repo", default="Emiliopg91/strength-coach-for-garmin")
    parser.add_argument("--branch", default="main")
    args = parser.parse_args()

    sources = [README, *sorted(WIKI_DIR.glob("*.md"))]
    names = {path: page_name(path) for path in sources}
    # Case aside, as Home.md and home.md would be the same page
    if len({name.lower() for name in names.values()}) != len(names):
        raise SystemExit("Two pages have the same title")

    readme = README.read_text(encoding="utf-8")
    index = re.search(r"^## Documentation\n+(.*?)(?=^## )", readme, re.M | re.S)
    if not index:
        raise SystemExit("README.md: no documentation section")
    for path in sources[1:]:
        if f"](wiki/{path.name})" not in index[1]:
            raise SystemExit(f"README.md: {path.name} is not in the documentation section")

    args.output.mkdir(parents=True, exist_ok=True)
    # The pages renamed or deleted since the last time
    for old in args.output.glob("*.md"):
        old.unlink()
    for path, name in names.items():
        text = TITLE.sub("", path.read_text(encoding="utf-8"))
        page = adapt(text, path, names, args.repo, args.branch)
        (args.output / f"{name}.md").write_text(page, encoding="utf-8")

    sidebar = f"**[Home](https://github.com/{args.repo}/wiki)**\n\n" + adapt(
        index[1], README, names, args.repo, args.branch
    )
    (args.output / "_Sidebar.md").write_text(sidebar.rstrip() + "\n", encoding="utf-8")
    footer = (
        f"Generated from the [repository](https://github.com/{args.repo}/tree/{args.branch}/wiki): "
        "changes made here are overwritten.\n"
    )
    (args.output / "_Footer.md").write_text(footer, encoding="utf-8")
    print(f"Built {len(names)} pages in {args.output}")


if __name__ == "__main__":
    main()
