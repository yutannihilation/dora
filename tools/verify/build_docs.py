"""Builds the theory pages from docs/theory.tpl.html and docs/ja/theory.tpl.html.

    python3 tools/verify/build_docs.py            # docs/theory.html & docs/ja/theory.html
    python3 tools/verify/build_docs.py FILE       # one self-contained English file with everything embedded

Placeholders: {{IMG:file}}, {{AUDIO:name}}, {{N:key.path:format}} (from tools/verify/numbers.json).
"""
import base64
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DOCS = os.path.join(ROOT, "docs")
embed = len(sys.argv) > 1
numbers = json.load(open(os.path.join(ROOT, "tools", "verify", "numbers.json")))


def data_uri(kind, path):
    return f"data:{kind};base64," + base64.b64encode(open(path, "rb").read()).decode()


def number(match):
    value, rest = numbers, match.group(1)
    while rest:
        # Keys may contain dots ("0.2"), so take the longest key that matches.
        key = max((k for k in value if rest == k or rest.startswith(k + ".")), key=len)
        value, rest = value[key], rest[len(key) + 1:]
    return format(value, match.group(2)).replace("-", "−")


def build_page(template_path, target_path, asset_prefix=""):
    def image(match):
        path = os.path.join(DOCS, "figures", match.group(1))
        assert os.path.exists(path), path
        return data_uri("image/png", path) if embed else asset_prefix + "figures/" + match.group(1)

    def audio(match):
        path = os.path.join(DOCS, "audio", match.group(1) + ".m4a")
        assert os.path.exists(path), path
        source = data_uri("audio/mp4", path) if embed else f"{asset_prefix}audio/{match.group(1)}.m4a"
        return f'<audio controls preload="none" src="{source}"></audio>'

    page = open(template_path, encoding="utf-8").read()
    page = re.sub(r"\{\{IMG:([^}]+)\}\}", image, page)
    page = re.sub(r"\{\{AUDIO:([^}]+)\}\}", audio, page)
    page = re.sub(r"\{\{N:([^:}]+):([^}]+)\}\}", number, page)
    assert "{{" not in page, page[page.index("{{"):][:60]
    with open(target_path, "w", encoding="utf-8") as handle:
        handle.write(page)
    print(target_path, len(page) // 1024, "KB")


if embed:
    build_page(os.path.join(DOCS, "theory.tpl.html"), sys.argv[1])
else:
    build_page(os.path.join(DOCS, "theory.tpl.html"), os.path.join(DOCS, "theory.html"))
    ja_tpl = os.path.join(DOCS, "ja", "theory.tpl.html")
    if os.path.exists(ja_tpl):
        build_page(ja_tpl, os.path.join(DOCS, "ja", "theory.html"), asset_prefix="../")
