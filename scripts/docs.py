"""Check project-relative Markdown links using the Python standard library."""
import re
from pathlib import Path

missing = []
for doc in [*Path(".").glob("*.md"), *Path("docs").rglob("*.md")]:
    for link in re.findall(r"\]\(([^)\s]+)\)", doc.read_text()):
        if "://" not in link and not (doc.parent / link.split("#")[0]).exists():
            missing.append(f"{doc} -> {link}")
if missing:
    raise SystemExit("\n".join(missing))
