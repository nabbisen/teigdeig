"""Reading a Rust source as the words that the compiler reads.

A check that reads lines of text is fooled by a comment between two words,
by a line that is broken, and by a word that stands inside a string. So the
checks that forbid something in Rust look at this instead: every word, mark
and number of a source, without its comments, with every string as `\"\"`,
and with `r#word` as `word`.

It reads words and knows no grammar. It does not expand macros: what a
macro puts together out of pieces is not seen.
"""

from __future__ import annotations

import bisect
import re

TOKEN = re.compile(
    r"""
    (?P<space> \s+ | //[^\n]* )
  | (?P<comment> /\* )
  | (?P<text> (?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes) | [bc]?"(?:\\.|[^"\\])*" )
  | (?P<character> b?'(?:\\(?:u\{[^}]*\}|x[0-9A-Fa-f]{2}|.)|[^'\\\n])' )
  | (?:r\#)? (?P<word> [^\W\d]\w* )
  | (?P<mark> '\w+ | \d\w*(?:\.\d\w*)? | :: | \.\.\.|\.\.=|\.\. | == | => | != | -> | <<= | >>= | <= | >=
             | [-+*/%^&|]= | . )
    """,
    re.DOTALL | re.VERBOSE,
)
# Comments of this kind hold one another.
COMMENT_MARK = re.compile(r"/\*|\*/")


def after_comment(source: str, start: int) -> int | None:
    """Where the comment that begins at `start` ends, if it ends."""
    depth = 0
    for mark in COMMENT_MARK.finditer(source, start):
        depth += 1 if mark.group() == "/*" else -1
        if depth == 0:
            return mark.end()
    return None


class Code:
    """A source as one line: its words with one space around each."""

    def __init__(self, source: str) -> None:
        self.words: list[str] = []
        self.lines: list[int] = []
        position, line = 0, 1
        while position < len(source):
            match = TOKEN.match(source, position)
            assert match is not None, "the last alternative takes any character"
            end = match.end()
            if match["space"] is None:
                ended = after_comment(source, position) if match["comment"] else None
                if ended is None:
                    kind = str(match.lastgroup)
                    self.words.append('""' if kind == "text" else match[kind])
                    self.lines.append(line)
                else:
                    end = ended
            line += source.count("\n", position, end)
            position = end
        self.text = " " + " ".join(self.words) + " "
        self.starts: list[int] = []
        start = 1
        for word in self.words:
            self.starts.append(start)
            start += len(word) + 1

    def line(self, position: int) -> int:
        """The line of the source of what stands at a position of `text`."""
        return self.lines[bisect.bisect_right(self.starts, position) - 1]

    def found(self, pattern: str) -> list[int]:
        """The lines where a pattern of `text` stands. A pattern begins with
        the space before its first word, and is reported where that word is."""
        return [self.line(match.start() + 1) for match in re.finditer(pattern, self.text)]
