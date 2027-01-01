"""Puts the videos about a topic on its wiki page, as soon as they are public.

Usage: python scripts/wiki-videos.py docs/videos.json <folder with the wiki pages>

A video is German, unless it has "language": "en". English videos belong on the
English pages and German videos on the German pages.
"""

import html
import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

HEADINGS = {"de": "Als Video ansehen:", "en": "Watch the video:"}
# Below its heading, every page links to the other language.
LINKS = {"[[English version|": "de", "[[Deutsche Fassung|": "en"}


def is_public(video, attempts=4):
    """YouTube describes only videos that everybody may see."""
    address = "https://www.youtube.com/oembed?format=json&url=" + urllib.parse.quote(
        f"https://www.youtube.com/watch?v={video}", safe=""
    )
    for attempt in range(1, attempts + 1):
        try:
            with urllib.request.urlopen(address, timeout=30) as answer:
                return answer.status == 200
        except urllib.error.HTTPError as error:
            # Private, planned or unknown.
            if error.code in (400, 401, 403, 404):
                return False
            problem = error
        except OSError as error:
            problem = error
        time.sleep(5 * attempt)
    # Without an answer the pages stay as they are. Otherwise links would vanish.
    raise SystemExit(f"YouTube does not answer for {video}: {problem}")


def block(videos, language):
    pictures = "\n".join(
        '<a href="https://youtu.be/{0}"><img src="https://i.ytimg.com/vi/{0}/mqdefault.jpg" '
        'width="240" alt="Video: {1}" title="{1}"></a>'.format(
            video["id"], html.escape(video["title"], quote=True)
        )
        for video in videos
    )
    return f"**{HEADINGS[language]}**\n\n{pictures}\n"


def read(path):
    """The language of a page, its heading with the link below, and the rest."""
    lines = path.read_text(encoding="utf-8").split("\n", 3)
    if len(lines) < 4 or not lines[0].startswith("# ") or lines[1]:
        raise SystemExit(f"{path} does not begin with a heading and an empty line")
    for link, language in LINKS.items():
        if lines[2].startswith(link):
            return language, "\n".join(lines[:3]), lines[3]
    raise SystemExit(f"{path} does not link to its other language below the heading")


def main():
    videos = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    folder = Path(sys.argv[2])
    pages = {}
    for video in videos:
        for page in video["pages"]:
            pages.setdefault(page, read(folder / f"{page}.md"))
            if video.get("language", "de") != pages[page][0]:
                raise SystemExit(f"{page} has another language than the video {video['id']}")
    public = [video for video in videos if is_public(video["id"])]
    print(f"{len(public)} of {len(videos)} videos are public")
    for page, (language, top, rest) in pages.items():
        shown = [video for video in public if page in video["pages"]]
        if shown:
            text = f"{top}\n\n{block(shown, language)}{rest}"
            (folder / f"{page}.md").write_text(text, encoding="utf-8", newline="\n")
            print(f"  {page}: {len(shown)}")


if __name__ == "__main__":
    main()
