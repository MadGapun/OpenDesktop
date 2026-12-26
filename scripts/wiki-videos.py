"""Puts the videos about a topic on its wiki page, as soon as they are public.

Usage: python scripts/wiki-videos.py docs/videos.json <folder with the wiki pages>
"""

import html
import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path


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


def block(videos):
    pictures = "\n".join(
        '<a href="https://youtu.be/{0}"><img src="https://i.ytimg.com/vi/{0}/mqdefault.jpg" '
        'width="240" alt="Video: {1}" title="{1}"></a>'.format(
            video["id"], html.escape(video["title"], quote=True)
        )
        for video in videos
    )
    return f"**Als Video ansehen:**\n\n{pictures}\n"


def main():
    videos = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    folder = Path(sys.argv[2])
    public = [video for video in videos if is_public(video["id"])]
    print(f"{len(public)} of {len(videos)} videos are public")
    for page in dict.fromkeys(page for video in videos for page in video["pages"]):
        path = folder / f"{page}.md"
        heading, rest = path.read_text(encoding="utf-8").split("\n", 1)
        if not heading.startswith("# "):
            raise SystemExit(f"{path} does not begin with a heading")
        shown = [video for video in public if page in video["pages"]]
        if shown:
            path.write_text(f"{heading}\n\n{block(shown)}{rest}", encoding="utf-8", newline="\n")
            print(f"  {page}: {len(shown)}")


if __name__ == "__main__":
    main()
